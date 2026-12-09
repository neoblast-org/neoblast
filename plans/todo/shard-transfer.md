# Shard transfer messages (Phase 2)

Status: todo. Opened 2026-12-08, before any transfer code. Owner:
maintainer, with Claude doing the code and docs. Step 1 is this plan; it
waits for the maintainer's answers to the questions below.

## Why now

Phase 2's gate is "a file still fetches with n − k of its holders
offline". Fetching needs messages that ask a peer for a file's header,
hashes and shards, and answers a reader can check against the file root
`H` alone. The bytes of those messages do not depend on the
libp2p-or-iroh spike, which is parked: both libraries carry a
request-response stream under a protocol ID of our own (decision 0007
already assumes "Neoblast's own protocol IDs"). This plan fixes the
messages and their checks, so the networking work after the spike only
moves bytes.

## What is already fixed

From `spec/header.md` (v1, frozen):

- `H = BLAKE3.derive_key("nbl/v1/root", header || content_root)`, so a
  header and its 32-byte content root are checked against `H` by one hash.
- A segment's root is a tree over its `n` shard leaves, and the content
  root a tree over the segment leaves; an odd node is promoted unchanged.
- The verify manifest is `header || every shard hash`: 32 bytes per
  shard, 1.6 MB for a 1 GiB file at 20-of-50 and 1 MiB segments. The
  spec sets no limit on its size; the `neoblast` crate refuses one over
  256 MiB (`MAX_MANIFEST_LEN` in `crates/neoblast/src/store.rs`), and
  this plan makes that limit part of the transfer spec (Q5).
- Opening or healing a segment needs all `n` of its shard hashes, to
  check the codeword (decision 0010).

Nothing here changes those bytes. The messages are a new format with
their own version byte, spec file and vector file.

## Questions for the maintainer, before any code

Each has a recommendation. The answers go under a dated heading in Notes,
then into a decision record.

- **Q1. What a reader fetches to check shards.** (a) The whole manifest,
  as the CLI reads today; (b) per segment: the header and content root
  once, then each segment's `n` shard hashes with the path from that
  segment's leaf to the content root. *Recommended: (b), with (a) kept
  for a whole-file fetch.* A reader holds one segment's hashes at a time
  (`n · 32` bytes plus a path of at most `⌈log2 segments⌉` hashes) and
  can start on the first segment at once; the codeword check has the `n` hashes it
  needs.
- **Q2. The path's format.** *Recommended:* the sibling hashes from the
  segment leaf up, with the segment index and the segment count (from the
  verified header) saying at each level whether a sibling exists or the
  node was promoted. No direction bits travel, so a peer cannot send an
  inconsistent one. The path's length is the number of levels where the
  segment's node has a sibling, derived from the index and the count: at
  most `⌈log2 segments⌉`, and shorter where a node is promoted (the last
  of 3 segments has one sibling, the last of 5 has one).
- **Q3. The messages.** *Recommended:* four requests, each answered by
  one response or an error:
  `Header(H)` → `header ‖ content_root`;
  `Segment(H, s)` → the `n` shard hashes and the path;
  `Shard(H, s, i)` → the shard's bytes;
  `Have(H)` → a bitmap of the shards the peer holds, one bit per shard,
  `segment_count · n` bits.
  `Manifest(H)` for Q1's (a) is a fifth, served in chunks of 1 MiB
  named by a 4-byte chunk number.
  `Have(H)` tells anyone who knows `H` which shards a node holds; the
  DHT announces the same, so nothing new is shown.
- **Q4. Encoding.** *Recommended:* fixed binary fields, big-endian, as
  the header is: a version byte (`0x01`), a message type byte, then the
  fields. No general serialisation crate, so every byte is in the spec
  and a second implementation needs nothing but it.
- **Q5. Sizes.** Before asking for `Segment`, `Shard`, `Have` or
  `Manifest`, a reader refuses a header whose manifest would be over
  `MAX_MANIFEST_LEN`, 256 MiB, which the spec now states; that also bounds
  the segment and shard counts (at most about 8.4 million shards, so a
  `Have` bitmap of at most about 1 MiB). Every length a response may have
  then follows from the verified header, so a reader refuses a longer one
  before reading it. The spec gives each message's full layout: a
  version byte, a type byte, then the payload, and an error is those two
  bytes and a one-byte code, 3 bytes in all.
  a request is at most 40 bytes (version, type, `H`, then a 4-byte
  segment or chunk number and a 2-byte index); after the two leading
  bytes, a `Header` response is exactly 64 bytes, a `Shard` response
  exactly that segment's `shard_len`, a `Segment` response exactly
  `n · 32` plus 32 for each hash of Q2's derived path, and a `Have`
  response exactly `⌈segment_count · n / 8⌉` bytes. *Recommended:* a
  reader reads at most the size it expects plus the two leading bytes,
  and stops early only for an error.
- **Q6. Errors.** *Recommended:* one error response with a code: not
  held, unknown file, busy (try later), refused (rate limit). No error
  carries text from the peer to the user.
- **Q7. Who is served.** *Recommended:* anyone who asks, as shards and
  hashes are ciphertext and public commitments; a node limits each
  peer's rate. Rate limits and peer scores (scenario R1) belong to the
  networking work, not to this format.

## Success criteria

1. **Questions first:** Q1 to Q7 are answered and dated in Notes before
   any code; any later change is recorded with its date.
2. **Spec:** `spec/transfer.md` defines every message's bytes, the
   protocol ID, the order of a reader's checks for each response, and
   which error each failed check gives. `spec/README.md` lists it.
3. **Checked against `H` alone:** a reader given only `H` and a peer's
   responses accepts a header only if it hashes to `H` with its content
   root, a segment's hashes only if their path reaches that content root,
   and a shard only if it matches a hash from an accepted `Segment`; so
   each rests on `H`, in that order. Tests change one thing at a time in a valid
   response: a header byte, the content root, one shard hash, one path
   hash, a missing or extra path hash, the segment index, a shard byte, a
   shard one byte short or long; each is refused with its own error.
4. **Paths:** for every segment count from 1 to 70 and every segment, a
   path built from a sealed file verifies, and a path for one segment
   fails for every other; the property test covers counts that are and
   are not powers of two (the promoted-node case). Named cases check the
   short paths: the last segment of 3, 5, 6 and 7, and a path of 0
   hashes for a file of one segment.
5. **Sizes before reading:** a test feeds a response longer than its
   expected size from a reader that never ends, and the reader stops at
   the expected size plus the two leading bytes; no length a peer sends
   sizes a buffer. A header whose manifest would be over 256 MiB is
   refused before any `Segment`, `Shard`, `Have` or `Manifest` request.
6. **Parameters only from a verified header:** `k`, `n`, the shard and
   segment counts and every length used to check a response come from
   the header checked against `H`; a test sends a `Segment` response
   whose hash count disagrees with `n` and it is refused.
7. **Vectors:** a new file, `spec/test-vectors/transfer-v1.json`, with
   one of each request and response for a small sealed file, including a
   file whose segment count is not a power of two; the generator is gated
   like `phase1.json`'s. The v1 vector files are unchanged; CI pins the
   new file's hash, from a patch the maintainer applies.
8. **Fuzzed:** a target, `transfer_decode`, decodes arbitrary bytes as
   every message and, with a fixed verified header, checks them as
   responses; it runs clean for 10 minutes locally and joins the next
   24-hour campaign.
9. **End to end without a network:** a test fetches a file through the
   messages from an in-memory peer that holds only `n − k` shards per
   segment, and opens it; another peer that answers with forged shards
   is detected and the file still opens from honest peers.
10. **Code:** message codecs in `crates/neoblast-format/src/transfer.rs`
    (no I/O); path building and checking in `crates/neoblast/src/tree.rs`;
    no `unwrap`, `expect`, `panic` or unchecked indexing outside tests.
    No new dependency.
11. **Decided:** a decision record (the next free number when it is
    written) records the answers; this plan moves to `plans/completed/`.
12. fmt, clippy `-D warnings`, `cargo test --all`, `cargo deny` and the
    golden vectors stay green; an adversarial review checks each step
    against these criteria before it is handed over.

## Precedent to match

- The plan: `plans/todo/channel-records.md` (questions answered and
  dated before code, one pull request per step).
- The spec: `spec/header.md` (bytes in a table, then the reader's checks
  in order).
- The code: `crates/neoblast-format/src/header.rs` for a pure codec;
  `crates/neoblast/src/tree.rs` and its `TreeBuilder` for the tree.
- Hostile inputs: `fuzz/fuzz_targets/open_hostile_shards.rs` and the
  tests in `crates/neoblast/tests/review_regressions.rs`.
- The vectors: `spec/test-vectors/phase1.json` and
  `crates/neoblast/tests/golden_vectors.rs`.

## Steps

| # | Step | Touches | Who |
| --- | --- | --- | --- |
| 1 | This plan; the maintainer answers Q1 to Q7, written here, dated | `plans/` | Claude, then maintainer |
| 2 | The spec, the decision record, the path code and its tests | `spec/`, `decisions/`, `crates/neoblast` | Claude, then maintainer |
| 3 | The message codecs, the reader's checks, the vectors, the fuzz target, the end-to-end test | `crates/`, `spec/test-vectors/`, `fuzz/` | Claude, then maintainer |

## Out of scope

The transport and its protocol negotiation, finding holders (the DHT),
rate limits and peer scores, uploads and swaps (Phase 3's claims), and
storing what is fetched. They come with the networking work once item 6
is settled.

## Notes
