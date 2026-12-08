# Changelog

All four crates (`neoblast`, `neoblast-format`, `neoblast-crypto`,
`neoblast-erasure`) share one version (decision 0008). The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/) (0.0.x: anything may change except
the frozen v1 byte format).

## [Unreleased]

### Changed

- `neoblast open` and `heal` give one message when they get no link,
  whether stdin is a terminal or empty (review W-060).
- When `seal` refuses a file over `--max-memory`, it advises a smaller `--n`
  or `--segment-size`, as a higher `--max-memory` makes a file that every
  reader and healer refuses by default (review W-068). The advice names
  both ways to change `--segment-size`, as a smaller one grows the
  manifest, and says readers need at least the same budget, which the
  default may already give (review W-074).

### Security

- `neoblast seal`, `open` and `heal` refuse a file whose estimated working
  memory is over `--max-memory`, in MiB, 1024 by default, and the error
  names the estimate and the option (review S-037, decision 0011). Before,
  a publisher could choose parameters that made every reader and healer of
  a file need several GiB. The estimate is two sets of a segment's n
  shards, the erasure codec's work buffer, the manifest and 32 MiB: about
  40 MiB plus the manifest at the defaults. `seal` refuses too, so that it
  does not by default make a file that readers refuse; a refused file opens
  with a higher `--max-memory`, and no bytes change. A `seal` from a pipe
  first reads its input into memory, and the estimate does not count it.
  The library does not check: a program that embeds it sets its own limit.
  `open` and `heal` read the manifest, at most 256 MiB, before they can
  estimate, as they take parameters only from a manifest checked against
  the link (review S-038).
- `seal` allocates the manifest once, at its final length. Before, it grew
  by doubling and held two copies at once each time, up to about 128 MiB
  more than the estimate counts for a manifest just over 128 MiB (review
  S-039).
- `ctutils` moves to 0.4.8 in every lock file (from 0.4.5), which hardens
  its constant-time comparisons on Thumb-1 (Cortex-M0) and 32-bit RISC-V.
  A program that uses the crates as a library picks its own `ctutils`.

## [0.0.3] - 2026-11-09

Hardening of the offline core, fuzzed again for 24 hours per target with no
crash. Still experimental and **not audited**.

### Changed

- `neoblast open` and `heal` read the link from the first line of stdin when
  it is left out or `-`, so a read link need not be on the command line,
  where other local users can see it and the shell keeps it; `--help` says
  so. Giving it as an argument still works (review S-003). Stdin must be a
  file or a pipe: at a terminal they refuse at once, rather than wait with
  no prompt and show the link as it is typed (review W-050).
- `neoblast-erasure` checks every result of an `ErasureCode`: parity that is
  not `n - k` shards of the shard length, or a missing data shard that
  `restore` does not return at that length, is `ErasureError::Codec`. Before,
  a codec that returned too few shards made `reconstruct_data` report
  `NotEnough` with enough shards held, and one of the wrong length passed
  (review W-029). `ReedSolomonSimd`, the only codec, returns neither.

### Security

- `open` and `heal` rebuild every segment's shards from the k they decode
  with and check each against the manifest; `open` refuses a file whose
  shards are not one codeword, and `heal` reports it. Before, a publisher
  could list one file's data shards with another's parity, so that the data
  shards opened one content and the parity shards another, from the same
  link (review S-002, decision 0010). An intact open is about 40% slower,
  and a manifest that lists a shard of the wrong length can no longer be
  opened. It also holds a segment's n shards, as opening from parity and
  healing after losses already did: 2.6 MB at the defaults, but up to
  several GiB at parameters a publisher may choose (review S-037). A memory
  limit in the CLI is planned for a later release (decision 0011).
- Parsing a read link decodes its key into buffers that are wiped when
  dropped, and `neoblast` reads a link from stdin into one (review S-003);
  a copy the compiler leaves on the stack on the way is not wiped (review W-055).
- `neoblast-crypto` requires `ctutils` 0.4.4 or later, which it reaches
  through `chacha20poly1305`. A program that uses the crates as a library
  can no longer resolve 0.4.2 or 0.4.3, where code meant to run in constant
  time might not (RUSTSEC-2026-0385), even where cargo honours a
  `rust-version` below 1.87 (review S-024).

## [0.0.2] - 2026-10-30

Hardening of the offline core, fuzzed again for 24 hours per target with no
crash. Still experimental and **not audited**.

### Added

- `Manifest::decode_owned`, and `open_manifest` and `heal_manifest`, which take
  a decoded manifest, so a caller that read the manifest holds it once. The
  CLI uses them.
- `bench/heal-heap.sh` counts heal's peak live heap exactly, with dhat.
- `Params::header` plans a file's header and refuses parameters whose
  manifest would be larger than a store reads, with the new
  `Error::ManifestTooLarge`.
- `ShardSink::finish`, called once at the end of every run, also one that
  fails: by `seal_stream` past its parameter check, by `heal_stream` past its
  root check. The default does nothing. `DirStore` uses it to sync the
  directories it wrote last, so a caller that uses `put` directly calls it
  too, and a `DirStore` sealed into again after a failed seal no longer
  tries to sync a directory of that run (review W-025).

### Changed

- `neoblast` depends on `rustix` on Apple systems, for the plain `fsync` that
  std does not offer there (its `sync_all` is always a full flush).
- The default segment size is 1 MiB instead of 4 MiB (decision 0009). On a
  1 GiB file at 4 MiB, `heal` and opening from parity used more than the
  32 MiB of working memory that ROADMAP item 2 allows; at 1 MiB every
  operation stays within it. A file keeps the segment size it was sealed
  with, so existing stores open and heal as before, and `--segment-size`
  still chooses another. With the defaults, the largest file `seal` accepts
  falls from about 648 GiB to about 162 GiB, because the manifest is four
  times larger.
- `seal`, `seal_with_key` and `seal_stream` refuse parameters whose manifest
  would be larger than 256 MiB (`MAX_MANIFEST_LEN`) before they write a shard,
  whatever the sink. Before, `seal_stream` into a `DirStore` wrote every shard
  and then left the store with no manifest (review W-006).
- `Header::new` reports bad k or n as `HeaderError::Params` even when the
  segment size or layout would also fail; the bytes of valid headers are
  unchanged.
- `heal_stream` no longer stops at a shard its sink cannot store, nor at a
  rebuilt shard that does not match the manifest (review S-011): it goes on,
  then returns the first segment it could not repair or, failing that, the
  first write error.
- `DirStore::write_sealed` writes the shards before the manifest, as a
  streaming seal does.
- The minimum supported Rust version is 1.87 instead of 1.85, because the
  `ctutils` release that fixes RUSTSEC-2026-0385 needs it.

### Fixed

- Rejecting a planted manifest costs little more than its own size: the root
  is computed from the raw bytes and compared before anything else is built.
  A 264 MB manifest that matches no link now peaks `heal` at 267 MB instead of
  up to 862 MB (review S-005).
- `heal` and `open` hold the manifest once, as its encoding, instead of two or
  three copies. Heal's live heap now grows with the file only by the manifest
  itself (`n × 32` bytes per segment), measured to the byte. Its peak RSS at
  4 MiB segments is still above the 32 MiB working-memory target listed under
  0.0.1's known issues, mostly memory the system allocator keeps; the new
  1 MiB default (see Changed) stays within it.
- `seal` refuses a non-empty `--out` given without `--force` before it reads
  the input, so a piped input is no longer read into memory first (review
  W-005).
- `seal --k 0` reports invalid k/n, and a file that needs too many segments
  gets the hint to use a larger `--segment-size` or a smaller `--n` (review
  W-009).
- A store directory from someone else can no longer stop `heal` part-way. A
  shard that cannot be written is skipped, every other one is still rebuilt,
  and `heal` then fails naming the path. Temporary files get random names, so
  names planted in advance no longer block a write (reviews W-003 and W-004).
  Nor can a publisher, by committing to shards that are not one codeword
  (S-002): a rebuilt shard that does not match is skipped the same way
  (review S-011).
- `seal` and `heal` sync every shard and the manifest before renaming them into
  place, and on Unix the directories after, so what they report as written
  survives a power loss (review W-007). A file system that cannot sync
  directories is accepted as it is; on macOS one that cannot sync them fully
  gets a plain `fsync` (review S-010), but a full sync that fails with an I/O
  error is reported, not hidden by one (review S-016). A store made in a
  directory that can be written to but not read, such as a shared drop box,
  is not synced into it (review W-015). On macOS a file gets a plain `fsync` and its directory one
  full sync (`F_FULLFSYNC`) after its last write, which flushes the drive's
  cache for every file before it, so a segment pays for one full flush instead
  of one per shard (review W-016). In the measurements for #18, at 1 MiB
  segments on an Apple M5, sealing 1 GiB took about 33 s and healing it about
  24 s, against about 260 s and 165 s with a full flush per shard.
- An error names the directory that could not be made or synced, instead of
  the shard that was to be written (review W-018).
- `tree::segment_root` returns `None` for more than 65,536 hashes instead of
  overflowing the 16-bit shard index; a verified header has at most 128
  (review W-019).
- `open` and `heal` count a shard only if it is as long as the header says,
  whatever the `ShardSource` returns. A publisher's manifest can commit to a
  shard of another length, which stopped `heal` part-way with a source that
  does not check lengths; `DirStore` does (review S-019).

### Security

- `ctutils`, which `chacha20poly1305` uses through `poly1305`, moves to 0.4.5
  in every lock file (from 0.4.2 and 0.4.3). Before 0.4.4 its mask functions could
  compile to a branch, and its `u128` comparisons branched on 32-bit targets,
  so code meant to run in constant time might not (RUSTSEC-2026-0385).
  A program that uses the crates as a library picks its own `ctutils`: make
  sure its lock file has 0.4.4 or later (`cargo update -p ctutils`). Where
  cargo honours a `rust-version` below 1.87 (resolver 3, the default from
  edition 2024), it keeps 0.4.2: use
  `cargo update -p ctutils --precise 0.4.5` (review S-024).

## [0.0.1] - 2026-10-16

The offline core (Phase 1). Experimental and **not audited**: do not rely on it
to protect anything yet. It keeps content unreadable to storage hosts; it does
not hide who published or read it ([`spec/threat-model.md`](spec/threat-model.md)).

### Added

- The `neoblast` CLI: `seal` a file into shards, `open` it with the read link,
  and `heal` missing shards with only the verify link. All three work one
  segment at a time.
- The v1 byte format, now frozen ([`spec/header.md`](spec/header.md)):
  - a 32-byte header (magic `NBL\x01`, suite `0x01`) that the file root commits
    to, together with every shard (decision 0002);
  - Padmé padding and segmented XChaCha20-Poly1305 with the header as
    associated data;
  - Leopard-RS high-rate Reed-Solomon over GF(2^16), byte-for-byte compatible
    with the Leopard C library (decision 0006);
  - a BLAKE3 hash tree, the file root and the verify manifest.
- Capability links `nbl://f/…#<read key>` and `nbl://fv/…`, with a version
  byte instead of multiformats CIDs (decisions 0004 and 0007).
- Defaults: 20-of-50 shards over 4 MiB segments.
- Golden vectors (`spec/test-vectors/`), pinned by hash in CI; Leopard
  fixtures; property tests that drop any n − k shards; and five fuzz targets,
  each run for 24 hours without a crash before release (`fuzz/campaigns/`).

### Security

- A store directory is treated as hostile, since it may come from someone else.
  `open` and `heal` read only regular files, so they don't read through a
  planted symlink or block on a FIFO. Shards and manifests are written to a new
  file and renamed into place, so a planted symlink is replaced, not written
  through. A segment directory that is a symlink is neither read nor written.
  The store directory itself is yours to choose and may be a symlink (review
  S-001).
- A manifest larger than 256 MiB is refused before it is read, and `seal`
  refuses a file that would need one: about 640 GiB at the default parameters,
  less with smaller segments (review W-001).

### Known issues

- A publisher can build shards so that readers who decode from different
  subsets get different content; nothing checks that all n shards agree
  (review S-002). Treat a link as naming the publisher's file, not one fixed
  plaintext, until this is closed.
- `neoblast open` takes the read link as an argument, so it can show in `ps`
  and shell history, and decoded copies of the key are not wiped from memory
  (review S-003).
- Rejecting a planted manifest near the 256 MiB limit can take up to about
  820 MiB of memory before the clean error (review S-005).
- A store directory from someone else can stop `heal` part-way: one planted
  directory, or planted temporary-file names, at a shard's path ends the run,
  so later segments are not repaired. No shard is lost, and `open` still works
  from any k good shards (reviews W-003, W-004 and S-009).
- `seal` reads a whole piped input into memory before it refuses a non-empty
  `--out` given without `--force` (review W-005).
- `seal` and `heal` do not sync shards or the manifest to disk before they
  report success, so a power loss soon after can leave them empty. Run `sync`
  before deleting the original or other copies (review W-007).
- Memory has only been measured on macOS (Apple M5, `bench/results/` and
  `bench/heal-check.sh`). There, `heal`'s working memory grows with the file
  size: between a 256 MiB and a 1 GiB file it went from about 11 to 20 MiB with
  1 MiB segments, and from about 36 to 43 MiB with the default 4 MiB segments,
  above the 32 MiB target. A fix that reuses the codec's buffers lowered the
  peak by up to 5 MiB but did not stop the growth; it is for a later release.
- The default segment size is not final (ROADMAP open item 2) and may change.
  Files sealed with any segment size stay readable, because the size is
  recorded in the header.

[Unreleased]: https://github.com/neoblast-org/neoblast/compare/v0.0.3...HEAD
[0.0.3]: https://github.com/neoblast-org/neoblast/compare/v0.0.2...v0.0.3
[0.0.2]: https://github.com/neoblast-org/neoblast/compare/v0.0.1...v0.0.2
[0.0.1]: https://github.com/neoblast-org/neoblast/releases/tag/v0.0.1
