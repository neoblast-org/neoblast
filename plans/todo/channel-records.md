# Channel records (ROADMAP open item 4)

Status: todo. Opened 2026-12-08, before any channel code. Owner:
maintainer, with Claude doing the code and docs. Step 1 is this plan; it
waits for the maintainer's answers to the questions below.

## Why now

The libp2p-or-iroh spike (item 6) is parked until the VPS is back. Channel
records do not depend on it: they live on the BitTorrent Mainline DHT as
BEP 44 mutable items, whichever library carries shards. Phase 2's
"channel records on the Mainline DHT" needs their bytes fixed first, and
`spec/channel-record.md` is still an 18-line draft with two open questions
and ROADMAP item 4 unsettled.

## What step 2 found (2026-12-08)

Read before writing this plan: BEP 44 (draft, 2017-02-01), pkarr's
`design/base.md` and README (MIT), the `mainline` crate's
`src/common/mutable.rs` and `src/rpc.rs` (MIT), and libtorrent's
`kademlia/item.cpp`, `dht_storage.cpp` and `types.hpp` (BSD). Ideas only;
no code is copied.

1. **`seq` is a signed 64-bit integer in practice.** BEP 44 says it
   "SHOULD not exceed MAX_INT64" and a client "MAY reject" a larger or a
   negative one. libtorrent stores it as `std::int64_t`; `mainline` as
   `i64`. Item 4's rule, **`seq = u64::MAX`**, cannot be put on the DHT:
   it is not an `i64`, and bencoded as `i18446744073709551615e` most nodes
   would reject it or fail to parse it.
2. **Equal `seq` is resolved two ways.** A storing node MUST refuse a
   put whose `seq` equals the stored one, so a tie arises only between
   nodes, each holding a different record: libtorrent keeps what it
   stored first; `mainline`'s reader keeps the larger value bytes. Two
   records with one `seq` can therefore show different readers different
   targets.
3. **BEP 44 already signs `seq` and `v`** with the channel's Ed25519 key:
   the signed bytes are `3:seqi<seq>e1:v<len>:<v>` (with `4:salt…` first if
   a salt is used). The draft's second signature, over
   `"nbl/v1/channel-record" || record`, signs the same content again with
   the same key.
4. **Items expire after about 2 hours** without a re-put (libtorrent's
   floor is 120 minutes); BEP 44 says re-put once an hour. Anyone may
   re-put a signed item without the key.
5. **pkarr uses a microsecond Unix timestamp as `seq`,** so a key used on
   several devices needs no shared counter. It signs nothing beyond BEP 44.
6. The draft's AEAD binds `pk || seq` but not `flags` or `expires_at`.
   Both are under the BEP 44 signature, so this is not a forgery, but the
   AEAD alone does not commit to them.

## Questions for the maintainer, before any code

Each has a recommendation. The answers go under a dated heading in Notes
and then into the decision record; nothing below is built until they are
given.

- **Q1. The tombstone's `seq`.** Item 4's rule says `u64::MAX`; BEP 44
  allows at most `i64::MAX`. *Recommended:* `seq` is in `0..=2^63 − 1`
  everywhere, inside the record and on the DHT, and a tombstone has
  `seq = 2^63 − 1` with flag bit 0 set. This reads item 4's rule "from BEP
  44's sequence rules", as its own "How we decide" column says; it changes
  the number, not the idea. A record with `seq` above `2^63 − 1` is invalid.
  The cost, under either number: a tombstone can never be overtaken, as
  no `seq` is higher. More generally, whoever holds the write seed, a
  thief included, controls the channel for good: a record at
  `2^63 − 2`, which no honest clock reaches, can only be ended by a
  tombstone; a tombstone ends it outright; and two tombstones tie, so a
  thief can grind a successor whose record bytes are larger and win the
  tie (Q3). A stolen seed is a lost channel, as `caps.md` already says
  of a lost one. The spec's limits say so.
- **Q2. Where `seq` comes from.** (a) A counter the publisher keeps;
  (b) pkarr's choice, Unix time in microseconds. *Recommended: (b)*, since a
  BIP39 phrase can restore the same channel seed on a second device, and
  two counters would reuse a `seq`. It shows when each record was
  published, to the microsecond, even with `expires_at` at its default
  `0`; anyone watching the DHT sees roughly when a record appears anyway.
  A publisher whose clock is behind its last record uses last `seq` + 1.
  A clock far ahead would publish a `seq` no correct clock reaches for
  years, freezing the channel for every other device, so a publisher
  MUST NOT sign an ordinary record with a `seq` more than 24 hours past
  its clock; a tombstone, at `2^63 − 1` by Q1, is the exception. Readers
  do not check this: under Q3a a reader that refused such a record would
  return an error instead of falling back, so the channel is frozen
  either way, and only a publisher's check prevents it.
- **Q3. Equal `seq`.** *Recommended:* readers take the record with the
  larger signed value bytes (as `mainline` does), so every reader holding
  the same set picks the same one. Signing two values at one `seq` is a
  publisher's bug, which two devices can hit in the same microsecond
  under Q2 (b); the spec says a publisher MUST NOT, and the tie-break is
  only the safety net. Two tombstones naming different successors are
  the case that matters; the same rule settles it, which a seed holder
  can steer (Q1).
- **Q3a. Which record decides.** *Recommended:* the reader takes the
  highest `seq` among records whose BEP 44 signature is valid, then
  applies every other check to that one record only. If it fails one
  (expired, unknown version or flag, AEAD, target kind), the reader
  returns that error and never falls back to a lower `seq`: a record that
  fails a check is never replaced by an older one. Someone replaying old
  signed records cannot outrank the newest, so this stops a rollback
  past a failing record. It does not stop a reader that only ever sees
  old records, such as one eclipsed by its DHT nodes; querying several
  nodes (the draft's SHOULD) is the only defence there, and eclipse is out
  of scope here. A seed holder can sign a higher record that fails a
  check and so make every reader return an error; that is Q1's accepted
  cost, not a new one.
- **Q4. One signature or two, and the BEP 44 item.** *Recommended: one,*
  the BEP 44 signature, with no salt (so the item's DHT target is SHA-1
  of the public key, as BEP 44 defines), and `v` a bencoded byte string,
  `<len>:<record>` (`124:` for a file target, `58:` for a tombstone with
  no successor), so anyone can rebuild the signed bytes from the record
  and `seq`.
  Neoblast's own DHT mirrors the same `(seq, v, sig)` triple, so a record
  copied between the two DHTs verifies unchanged, and the record's `seq`
  MUST equal BEP 44's. This removes the draft's second signature (64
  bytes) and the case where the two disagree. The channel key is derived
  for this one use (`seed_i` in `caps.md`), and BEP 44's signed bytes
  begin with `3:seqi` or `4:salt`, so they cannot be mistaken for
  another Neoblast signature.
- **Q5. `expires_at`.** (a) Drop it: a record lives while someone
  re-puts it, as BEP 44 already works. (b) Keep it as a hard limit set by
  the publisher: readers MUST NOT accept a record after `expires_at`,
  `0` means none, and pinners cannot extend it. *Recommended: (b)* with
  `0` as the default, so a publisher can choose that a stale pointer stops
  being served, and pinners keep the default case alive as decision 0005
  intends. An expired record that has the highest `seq` gives an error,
  not an older record (Q3a). Leases for stored shards stay item 5's
  question (Phase 3).
- **Q6. The record key and AEAD data.** *Recommended:*
  `K_record = BLAKE3.derive_key("nbl/v1/channel-record-key", Rc)`, named
  like the other contexts and unlike the draft's signature string, a random
  24-byte nonce per record, and AAD = `pk || version || flags || seq ||
  expires_at`, so the AEAD commits to every clear field.
- **Q7. The target's bytes.** *Recommended:* a kind byte, then the link's
  own binary payload: `0x01` a file read cap (`0x01 ‖ H ‖ R`, 65 bytes),
  `0x02` a channel read cap (`0x01 ‖ pk ‖ Rc`, 65 bytes; a tombstone's
  successor). Other kinds are reserved; a v1 reader refuses them. A
  tombstone with no successor has an empty target. Collections (Phase 4)
  get a new kind then. A record is then 18 + 24 + 66 + 16 = 124 bytes,
  far under BEP 44's 1,000.
- **Q8. Decision number.** The spike's plan already names decision 0013.
  *Recommended:* this is decision 0014, and 0013 stays reserved for the
  spike, so neither plan is renumbered.

## Success criteria

1. **Questions first:** Q1 to Q8 and Q3a are answered and dated in
   Notes before any code, and any later change is recorded with its
   date.
2. **Spec:** `spec/channel-record.md` defines every byte of a v1 record,
   its BEP 44 put (signed bytes, no salt, `seq`), the reader's rules
   in order (signature, `seq` range, `seq` match, version, flags, expiry,
   decryption, target kind) and the tombstone, with no open questions
   left. `spec/caps.md`'s channel section and `spec/README.md` show the
   new status. Every reader rule says which error a reader returns.
3. **Vectors:** a new file, `spec/test-vectors/channel-v1.json`, with a
   generator gated like `phase1.json`'s (`NBL_UPDATE_VECTORS=1`), holding
   at least: a file target, a tombstone with a successor, a tombstone with
   none, `expires_at` set and `0`, and `seq` at `0` and `2^63 − 1`. Each
   gives the seed, `Rc`, nonce, record bytes, BEP 44 signed bytes and
   signature. The DHT target (SHA-1 of the key) belongs to the DHT crate
   and is not in this plan's vectors or code. `phase1.json` and
   `erasure-leopard.json` are unchanged (CI's pin passes). CI pins the new
   file's hash beside `phase1.json`'s, from a patch to
   `.github/workflows/ci.yml` the maintainer applies.
4. **Rejections tested,** each differing from a valid record in one way
   only: a bad signature; `seq` above `2^63 − 1`; record `seq` ≠ BEP 44
   `seq`; an unknown version; an unknown flag bit; a tombstone flag
   without `seq = 2^63 − 1`, and `2^63 − 1` without the flag; an expired
   record; a flipped ciphertext byte; each clear field changed under a
   valid re-signature (so the AEAD's binding is tested apart from the
   signature's); an unknown target kind; a wrong-length target; a
   truncated record at every length; a record over 1,000 bytes bencoded.
5. **Choosing among records:** a test with several valid records picks
   the highest `seq`, and on a tie the larger value bytes, whatever their
   order; a tombstone beats every other record. When the highest record
   is expired, or fails its AEAD, the reader returns that error even
   though a valid lower record is present (Q3a). A publisher refuses to
   sign an ordinary record with a `seq` more than 24 hours past its
   clock, and signs a tombstone at any clock (Q2).
5a. **No kill switch:** the spec says a tombstone ends only the channel's
   pointer, under the channel's own key; nothing in the format asks any
   node to delete or stop serving a shard, and no code path reached from
   a channel record removes one. The decision records the tombstone's
   permanence (Q1).
6. **Code:** the record's layout (encode and decode, no I/O, no crypto)
   in `crates/neoblast-format/src/channel.rs`; key derivation, sealing,
   opening, signing and verifying in `neoblast-crypto`. No `unwrap`,
   `expect`, `panic` or unchecked indexing outside tests. `Debug` and
   errors never print `seed`, `Rc` or `K_record`; a test checks `Debug`.
7. **Fuzzed:** a new target `channel_record_decode` that decodes and,
   with a fixed key, opens arbitrary bytes, with a seed corpus from the
   vectors. It runs clean for at least 10 minutes locally; its 24-hour
   campaign joins the next one recorded in `fuzz/campaigns/`.
8. **Dependencies:** `ed25519-dalek` (large radius) is the only new
   crate, pinned through `Cargo.lock`, and `cargo deny check` passes.
   No DHT or networking crate is added in this plan.
9. **Decided:** decision 0014 records the answers, the retrieval above
   and the licences; ROADMAP item 4 is marked settled with a link;
   decision 0004 and `decisions/README.md` note that the channel record
   is accepted. This plan moves to `plans/completed/`.
10. fmt, clippy `-D warnings`, `cargo test --all`, `cargo deny` and the
    golden vectors stay green, and an adversarial review checks the
    result against these criteria before each step is handed over.

## Precedent to match

- The plan: `plans/todo/p2p-library-spike.md` (questions fixed and dated
  before any code, retrieval notes, steps per pull request) and
  `plans/completed/erasure-leopard-check.md` (a desk check that settles a
  ROADMAP item).
- The spec: `spec/header.md` (a byte layout, then the reader's checks in
  order).
- The code: `crates/neoblast-format/src/header.rs` and `caps.rs` for a
  pure codec and its errors; `neoblast-crypto`'s key derivation for the
  BLAKE3 contexts.
- The vectors: `spec/test-vectors/phase1.json`, its generator and
  `crates/neoblast/tests/golden_vectors.rs`.
- The fuzz target: `fuzz/fuzz_targets/header_decode.rs` and
  `link_parse.rs`.
- The decision: `decisions/0007-no-multiformats-cids.md` (a desk check)
  and `0010-check-the-whole-codeword.md`.

## Steps

Each step is its own branch and pull request, reviewed by a second agent
before it is handed over.

| # | Step | Touches | Who |
| --- | --- | --- | --- |
| 1 | This plan; the maintainer answers Q1 to Q8 and Q3a, written here, dated | `plans/` | Claude, then maintainer |
| 2 | The spec, decision 0014, the vectors' generator and the vector file; the CI pin as a patch | `spec/`, `decisions/`, `crates/neoblast/tests/`, `.github/` (patch) | Claude, then maintainer |
| 3 | The codec, crypto and their tests; the fuzz target | `crates/neoblast-format`, `crates/neoblast-crypto`, `fuzz/` | Claude, then maintainer |
| 4 | ROADMAP item 4 settled; this plan to `completed/` | `ROADMAP.md`, `plans/` | Claude, then maintainer |

Steps 2 and 3 may be one pull request if the vectors cannot be made
without the code; the plan says so when it happens.

## Out of scope

Putting or getting records on the DHT (the `mainline` crate), the CLI
(`neoblast channel …`), the BIP39 phrase and keyring, collections, and
re-put scheduling. They come in Phase 2's networking work, on top of this
format.

## Notes
