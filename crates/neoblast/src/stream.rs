//! Streaming seal, open and heal: one segment in memory at a time.
//!
//! Peak memory depends on the segment size and k/n, not on the file size,
//! apart from the manifest's shard hashes (`n × 32` bytes per segment, about
//! 0.16% of the file at the defaults, 20-of-50 and 1 MiB segments).
//! [`open_manifest`] and [`heal_manifest`] hold that manifest once:
//! [`Manifest`] keeps its encoding, which [`Manifest::decode_owned`] takes
//! over from the caller. [`open_stream`] and [`heal_stream`] take the
//! manifest's bytes and decode a copy. The in-memory [`seal`](crate::seal),
//! [`open`](crate::open) and [`heal`](crate::heal) are thin wrappers over
//! these functions, so both paths produce identical bytes.
//!
//! [`open_stream`] writes each segment as soon as it is verified, checked as
//! one codeword (review S-002) and decrypted.
//! Every segment is authenticated on its own (AEAD with the header as associated
//! data and the index and last-segment flag in the nonce), so nothing unverified
//! is ever written. If a later segment cannot be recovered, though, the output so
//! far is incomplete: callers writing to a file should write to a temporary name
//! and rename only on success, as the CLI does.

use std::io::{self, Read, Write};

use neoblast_crypto::{CryptoError, SegmentCipher};
use neoblast_erasure::{ErasureError, ReedSolomonSimd};
use neoblast_format::header::LENGTH_PREFIX;
use neoblast_format::{FileReadCap, FileVerifyCap, Header};
use zeroize::Zeroizing;

use crate::file::{Error, Params};
use crate::manifest::Manifest;
use crate::tree;

/// Somewhere shards can be written: a directory now, peers in Phase 2.
pub trait ShardSink {
    /// Stores one shard. Calls arrive in segment order.
    fn put(&mut self, segment: u32, index: u16, bytes: &[u8]) -> io::Result<()>;

    /// Makes every shard stored so far durable. [`seal_stream`] calls it once
    /// at the end of every run past its parameter check, and [`heal_manifest`]
    /// at the end of every run past its root check, also one that fails
    /// (reviews W-017 and W-025). A caller using `put` directly calls it too.
    /// The default does nothing.
    fn finish(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Seals `payload_len` bytes read from `input` under a fresh random read key,
/// handing every shard to `sink` as soon as its segment is coded.
///
/// Returns the read capability and the verify manifest; store the manifest
/// after all shards. Fails with [`Error::InputLength`] if `input` yields more or
/// fewer than `payload_len` bytes, and refuses parameters whose manifest a
/// store could not read back ([`Params::header`]) before handing `sink` any
/// shard.
///
/// Before reading any input it reserves the manifest's whole encoding, which
/// `payload_len` and `params` size: at most [`MAX_MANIFEST_LEN`] bytes, 256
/// MiB (review W-072). A caller passing a length it has not checked should
/// bound it first, as the CLI's memory budget does (decision 0011).
///
/// [`MAX_MANIFEST_LEN`]: crate::store::MAX_MANIFEST_LEN
pub fn seal_stream(
    input: impl Read,
    payload_len: u64,
    params: Params,
    sink: &mut impl ShardSink,
) -> Result<(FileReadCap, Manifest), Error> {
    let key = neoblast_crypto::random_read_key()?;
    seal_stream_with_key(input, payload_len, params, &key, sink)
}

/// [`seal_stream`] under a caller-chosen read key. Never reuse a read key for
/// two different payloads.
pub fn seal_stream_with_key(
    input: impl Read,
    payload_len: u64,
    params: Params,
    read_key: &[u8; 32],
    sink: &mut impl ShardSink,
) -> Result<(FileReadCap, Manifest), Error> {
    let header = params.header(payload_len)?;
    let run = seal_segments(input, payload_len, &header, read_key, sink);
    // Even after a failure, what was written is made durable, so a sink used
    // again holds nothing left over from this run (review W-025).
    let finished = sink.finish();
    let manifest = Manifest::from_encoding(run?)?;
    finished?;
    let cap = FileReadCap {
        root: manifest.root(),
        read_key: *read_key,
    };
    Ok((cap, manifest))
}

/// The segments of [`seal_stream_with_key`]: hands every shard to `sink` and
/// returns the manifest's encoding.
fn seal_segments(
    mut input: impl Read,
    payload_len: u64,
    header: &Header,
    read_key: &[u8; 32],
    sink: &mut impl ShardSink,
) -> Result<Vec<u8>, Error> {
    let cipher = SegmentCipher::new(read_key, header);
    let k = usize::from(header.k());
    let n = usize::from(header.n());
    let mut remaining = payload_len;
    // The manifest's encoding, sized once from the header before any input
    // is read. The header follows the caller's `payload_len`, and
    // `Params::header` holds the manifest to `MAX_MANIFEST_LEN` (reviews
    // S-039 and W-072). Grown by doubling instead, it held its old and new
    // buffers at once each time it grew, which the CLI's estimate does not
    // count.
    let mut manifest = Vec::new();
    manifest.reserve_exact(
        crate::store::manifest_len(header)
            .and_then(|len| usize::try_from(len).ok())
            .unwrap_or(0),
    );
    manifest.extend_from_slice(&header.encode());
    // One buffer holds a segment's plaintext, then its ciphertext, then its k
    // zero-padded data shards. It starts as plaintext, so it is wiped on drop.
    let mut buf = Zeroizing::new(Vec::new());

    for segment in 0..header.segment_count() {
        let plain_len = segment_len(header.segment_plain_len(segment))?;
        let shard_len = shard_len(header, segment)?;
        buf.clear();
        buf.reserve(k.saturating_mul(shard_len).max(plain_len));
        if segment == 0 {
            buf.extend_from_slice(&payload_len.to_be_bytes());
        }
        let room = plain_len.saturating_sub(buf.len()) as u64;
        let take = remaining.min(room);
        let got = (&mut input).take(take).read_to_end(&mut buf)? as u64;
        if got != take {
            return Err(Error::InputLength {
                expected: payload_len,
            });
        }
        remaining -= take;
        buf.resize(plain_len, 0);

        cipher.seal_in_place(segment, &mut buf)?;
        buf.resize(k.saturating_mul(shard_len), 0);
        let parity = neoblast_erasure::encode_parity(&ReedSolomonSimd, &buf, k, n, shard_len)?;

        let shards = buf
            .chunks_exact(shard_len)
            .chain(parity.iter().map(Vec::as_slice));
        for (shard, index) in shards.zip(0u16..) {
            manifest.extend_from_slice(&tree::shard_hash(shard));
            sink.put(segment, index, shard)?;
        }
    }

    // The input must end exactly at `payload_len`.
    let mut probe = [0u8; 1];
    if remaining != 0 || read_some(&mut input, &mut probe)? != 0 {
        return Err(Error::InputLength {
            expected: payload_len,
        });
    }
    Ok(manifest)
}

/// Opens a file segment by segment, writing the payload to `out`. Returns the
/// payload length. Decodes a copy of `manifest_bytes`; [`open_manifest`] with
/// [`Manifest::decode_owned`] holds the manifest once.
///
/// Fetches shards in index order and stops at the first k that match the
/// manifest, so an intact file is read from its data shards alone. Each
/// segment's other shards are rebuilt from those k and must be the ones the
/// manifest lists, or the file is refused with [`Error::RebuildMismatch`]:
/// so any k shards that match the manifest open the same content, or none
/// do (review S-002). On error, `out` may already hold the verified start of
/// the file (see the module docs).
pub fn open_stream(
    cap: &FileReadCap,
    manifest_bytes: &[u8],
    source: &impl crate::ShardSource,
    out: impl Write,
) -> Result<u64, Error> {
    open_manifest(
        cap,
        &Manifest::decode(manifest_bytes, &cap.root)?,
        source,
        out,
    )
}

/// [`open_stream`] with a manifest already decoded, for example by
/// [`Manifest::decode_owned`] so that it is held only once. Fails with
/// [`Error::RootMismatch`] if it is not the manifest of `cap`'s file.
pub fn open_manifest(
    cap: &FileReadCap,
    manifest: &Manifest,
    source: &impl crate::ShardSource,
    mut out: impl Write,
) -> Result<u64, Error> {
    if manifest.root() != cap.root {
        return Err(Error::RootMismatch);
    }
    let header = *manifest.header();
    let cipher = SegmentCipher::new(&cap.read_key, &header);
    let k = usize::from(header.k());
    let n = usize::from(header.n());
    let mut payload_len = 0u64;
    let mut left = 0u64;

    for segment in 0..header.segment_count() {
        let shard_len = shard_len(&header, segment)?;
        let held = first_k_verified(manifest, segment, source, k, shard_len);
        let cipher_len = segment_len(header.segment_cipher_len(segment))?;
        // All n shards, rebuilt from the k verified ones (with every data
        // shard held, only the parity is computed), and checked against the
        // manifest (review S-002). Then the shards fetched and the parity
        // are freed before the output buffer is allocated, and each data
        // shard once it is copied in (review W-052).
        let mut all = neoblast_erasure::regenerate(&ReedSolomonSimd, k, n, shard_len, &held)
            .map_err(|e| unrecoverable(e, segment, &held, k))?;
        if let Some(index) = first_mismatch(manifest, segment, &held, &all) {
            return Err(Error::RebuildMismatch { segment, index });
        }
        drop(held);
        all.truncate(k);
        let mut buf = Zeroizing::new(Vec::with_capacity(k.saturating_mul(shard_len)));
        for shard in all {
            buf.extend_from_slice(&shard);
        }
        buf.truncate(cipher_len);
        cipher.open_in_place(segment, &mut buf)?;

        let mut plain: &[u8] = &buf;
        if segment == 0 {
            let (prefix, rest) = plain
                .split_first_chunk::<{ LENGTH_PREFIX as usize }>()
                .ok_or(CryptoError::Framing)?;
            payload_len = u64::from_be_bytes(*prefix);
            // The payload must fit in the framed length; checked before writing.
            if payload_len > header.padded_length().saturating_sub(LENGTH_PREFIX) {
                return Err(CryptoError::Framing.into());
            }
            left = payload_len;
            plain = rest;
        }
        let write = plain.len().min(usize::try_from(left).unwrap_or(usize::MAX));
        let (payload, padding) = plain.split_at(write);
        // Canonical encoding: padding must be all zero.
        if padding.iter().any(|&b| b != 0) {
            return Err(CryptoError::Framing.into());
        }
        out.write_all(payload)?;
        left -= write as u64;
    }
    if left != 0 {
        return Err(CryptoError::Framing.into());
    }
    out.flush()?;
    Ok(payload_len)
}

/// Rebuilds every missing or corrupt shard using only the verify cap, handing
/// each rebuilt shard to `sink` as soon as its segment is done. Returns how
/// many shards were rebuilt. Decodes a copy of `manifest_bytes`;
/// [`heal_manifest`] with [`Manifest::decode_owned`] holds the manifest once.
///
/// Every segment is rebuilt from k verified shards, even one with nothing
/// missing, and its shards checked against the manifest, as [`open_stream`]
/// does: a publisher can commit to shards that are not one codeword, so that
/// different shards open different content (reviews S-002 and S-011).
/// A segment with fewer than k good shards is skipped, and so is a shard that
/// `sink` fails to store (review W-003) or a rebuilt shard that does not match
/// the manifest; everything else is still repaired. Then the first segment
/// that could not be repaired or is inconsistent is returned, as
/// [`Error::Unrecoverable`] or [`Error::RebuildMismatch`]; failing that, the
/// sink's first error.
///
/// Shards that fail their hash check are ignored rather than aborting the heal
/// (code-review issue 2), so one bad peer cannot block repair.
pub fn heal_stream(
    cap: &FileVerifyCap,
    manifest_bytes: &[u8],
    source: &impl crate::ShardSource,
    sink: &mut impl ShardSink,
) -> Result<usize, Error> {
    heal_manifest(
        cap,
        &Manifest::decode(manifest_bytes, &cap.root)?,
        source,
        sink,
    )
}

/// [`heal_stream`] with a manifest already decoded, for example by
/// [`Manifest::decode_owned`] so that it is held only once. Fails with
/// [`Error::RootMismatch`] if it is not the manifest of `cap`'s file.
pub fn heal_manifest(
    cap: &FileVerifyCap,
    manifest: &Manifest,
    source: &impl crate::ShardSource,
    sink: &mut impl ShardSink,
) -> Result<usize, Error> {
    if manifest.root() != cap.root {
        return Err(Error::RootMismatch);
    }
    let mut rebuilt = 0;
    let mut first_failure = None;
    let run = heal_segments(manifest, source, sink, &mut rebuilt, &mut first_failure);
    // Even after a failure, what was written is made durable (review W-017).
    if let Err(e) = sink.finish() {
        first_failure.get_or_insert(Error::Io(e));
    }
    run?;
    match first_failure {
        Some(failure) => Err(failure),
        None => Ok(rebuilt),
    }
}

/// The segments of [`heal_manifest`]: counts each shard stored in `rebuilt`,
/// and keeps in `first_failure` the first segment that could not be repaired
/// or, failing that, the sink's first error. Returns early only on an error
/// that means a bug, not a bad store.
fn heal_segments(
    manifest: &Manifest,
    source: &impl crate::ShardSource,
    sink: &mut impl ShardSink,
    rebuilt: &mut usize,
    first_failure: &mut Option<Error>,
) -> Result<(), Error> {
    // A lost or inconsistent segment outranks a failed write.
    let lost = |failure: &mut Option<Error>, error: Error| {
        if !matches!(
            failure,
            Some(Error::Unrecoverable { .. } | Error::RebuildMismatch { .. })
        ) {
            *failure = Some(error);
        }
    };
    let header = *manifest.header();
    let k = usize::from(header.k());
    let n = usize::from(header.n());
    for segment in 0..header.segment_count() {
        let shard_len = shard_len(&header, segment)?;
        let (held, missing) = verify_all(manifest, segment, source, k, shard_len);
        // Rebuilt even with nothing missing, to check it (review S-002).
        // `regenerate` returns n shards of `shard_len` bytes or an error: a
        // broken codec is `Codec`, not a bad store or publisher (reviews
        // W-027, W-029).
        let all = match neoblast_erasure::regenerate(&ReedSolomonSimd, k, n, shard_len, &held) {
            Ok(all) => all,
            Err(e) => match unrecoverable(e, segment, &held, k) {
                // Keep repairing the other segments; report this one at the end.
                failure @ Error::Unrecoverable { .. } => {
                    lost(first_failure, failure);
                    continue;
                }
                other => return Err(other),
            },
        };
        // Not one codeword: keep repairing the others (review S-011) and
        // report the first shard that differs at the end.
        let mismatch = first_mismatch(manifest, segment, &held, &all);
        if let Some(index) = mismatch {
            lost(first_failure, Error::RebuildMismatch { segment, index });
        }
        drop(held);
        for index in missing {
            let listed = manifest.shard_hash(segment, index);
            // Not the shard the manifest lists, and reported above: not
            // stored. With no mismatch, `first_mismatch` has already found
            // every missing shard to be the one listed (review W-054).
            let Some(bytes) = all
                .get(usize::from(index))
                .filter(|b| mismatch.is_none() || listed == Some(&tree::shard_hash(b)))
            else {
                continue;
            };
            match sink.put(segment, index, bytes) {
                Ok(()) => *rebuilt += 1,
                // Keep writing the other shards; report this one at the end.
                Err(e) => {
                    first_failure.get_or_insert(Error::Io(e));
                }
            }
        }
    }
    Ok(())
}

/// The first of a segment's `all` shards, rebuilt from the verified ones in
/// `held`, that is not the shard the manifest lists. Then the shards it lists
/// are not one codeword, and other k of them would decode to other content
/// (review S-002). The shards in `held` are not hashed again: the k of them
/// that `all` was rebuilt from determine it, and it passes through each, as
/// any k shards of a Reed-Solomon codeword fix it. That trusts the codec,
/// which the Leopard vectors check (decision 0006).
fn first_mismatch(
    manifest: &Manifest,
    segment: u32,
    held: &[Option<Vec<u8>>],
    all: &[Vec<u8>],
) -> Option<u16> {
    (0..manifest.header().n()).find(|&index| {
        let i = usize::from(index);
        held.get(i).is_none_or(Option::is_none)
            && manifest.shard_hash(segment, index)
                != all.get(i).map(|s| tree::shard_hash(s)).as_ref()
    })
}

/// Fetches shards in index order and keeps the first `k` that match the
/// manifest. Fetching stops there: an intact segment costs exactly k reads.
/// A shard of the wrong length counts as missing (see [`verified`]).
fn first_k_verified(
    manifest: &Manifest,
    segment: u32,
    source: &impl crate::ShardSource,
    k: usize,
    shard_len: usize,
) -> Vec<Option<Vec<u8>>> {
    let n = manifest.header().n();
    let mut held = Vec::with_capacity(usize::from(n));
    let mut good = 0;
    for index in 0..n {
        let shard = if good < k {
            verified(manifest, segment, index, source, shard_len)
        } else {
            None
        };
        good += usize::from(shard.is_some());
        held.push(shard);
    }
    held
}

/// Checks every shard of a segment. Keeps the first `k` good ones for
/// rebuilding (more are never needed) and lists the indices that are missing
/// or fail their hash.
fn verify_all(
    manifest: &Manifest,
    segment: u32,
    source: &impl crate::ShardSource,
    k: usize,
    shard_len: usize,
) -> (Vec<Option<Vec<u8>>>, Vec<u16>) {
    let n = manifest.header().n();
    let mut held = Vec::with_capacity(usize::from(n));
    let mut missing = Vec::new();
    let mut kept = 0;
    for index in 0..n {
        match verified(manifest, segment, index, source, shard_len) {
            None => {
                missing.push(index);
                held.push(None);
            }
            Some(bytes) if kept < k => {
                kept += 1;
                held.push(Some(bytes));
            }
            Some(_) => held.push(None),
        }
    }
    (held, missing)
}

/// One shard from `source`, if it is as long as the header says and matches
/// the manifest. The length is checked here, not left to the source: a
/// publisher can commit to a shard of another length, which would otherwise
/// stop the decoder (review S-019).
fn verified(
    manifest: &Manifest,
    segment: u32,
    index: u16,
    source: &impl crate::ShardSource,
    shard_len: usize,
) -> Option<Vec<u8>> {
    source.get(segment, index, shard_len).filter(|bytes| {
        bytes.len() == shard_len
            && manifest.shard_hash(segment, index) == Some(&tree::shard_hash(bytes))
    })
}

/// Reads until at least one byte arrives or the input ends, retrying on
/// interruption.
fn read_some(input: &mut impl Read, buf: &mut [u8]) -> io::Result<usize> {
    loop {
        match input.read(buf) {
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            other => return other,
        }
    }
}

fn segment_len(len: Option<u64>) -> Result<usize, Error> {
    len.and_then(|l| usize::try_from(l).ok())
        .ok_or(Error::Manifest)
}

pub(crate) fn shard_len(header: &Header, segment: u32) -> Result<usize, Error> {
    segment_len(header.segment_shard_len(segment).map(u64::from))
}

fn unrecoverable(e: ErasureError, segment: u32, held: &[Option<Vec<u8>>], k: usize) -> Error {
    match e {
        ErasureError::NotEnough { .. } => Error::Unrecoverable {
            segment,
            have: held.iter().flatten().count(),
            need: k,
        },
        other => Error::Erasure(other),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    /// Takes every shard and keeps none.
    struct Discard;

    impl ShardSink for Discard {
        fn put(&mut self, _: u32, _: u16, _: &[u8]) -> io::Result<()> {
            Ok(())
        }
    }

    /// The manifest is allocated once, at its final length, so it never
    /// holds two buffers while it grows (review S-039).
    #[test]
    fn seal_sizes_the_manifest_once() {
        let params = Params {
            segment_size: 64,
            ..Params::default()
        };
        let input = vec![7u8; 10_000];
        let header = params.header(input.len() as u64).unwrap();
        let manifest = seal_segments(
            &input[..],
            input.len() as u64,
            &header,
            &[1; 32],
            &mut Discard,
        )
        .unwrap();
        let len = usize::try_from(crate::store::manifest_len(&header).unwrap()).unwrap();
        assert!(header.segment_count() > 100);
        assert_eq!(manifest.len(), len);
        // `reserve_exact` promises at least `len`, not exactly it (review
        // W-075). Grown by doubling, the buffer ends at least one segment's
        // hashes past `len`.
        let segment = 32 * usize::from(header.n());
        assert!(
            (len..len + segment).contains(&manifest.capacity()),
            "capacity {} for a manifest of {len}",
            manifest.capacity()
        );
    }
}
