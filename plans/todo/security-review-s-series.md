# Security review worklist: S-series

Status: todo. Opened 2026-10-14 by the first security review (empty tree to
`e24f453`), logged in `docs/logs/security-review-log.md`. The second review
(2026-10-15, `e24f453..a9445d9`) added S-005 to S-007, all low and none
blocking v0.0.1. The third review (2026-10-16, `a9445d9..5393f67`) added S-008
and S-009. The fourth (2026-10-20, `5393f67..9bf18dc`, the v0.0.2 candidate)
added S-010 to S-015, all low. The fifth (2026-10-21, `9bf18dc..255353b`,
#20 to #22) added S-016 to S-020, all low. The sixth (2026-10-25,
`255353b..c3d405d`, #23, #25 and #26) added S-021 to S-024, all low. The
seventh (2026-10-25, `c3d405d..118f710`, the review PR after #26) added S-025
and S-026, both low. The eighth (2026-10-27, `118f710..f2380e7`, #28, #30 and
#31) added S-028 and S-029, both low. The ninth (2026-10-28,
`f2380e7..ee97e24`, #32 and #33) added S-030 to S-032, all low. The tenth
(2026-10-28, `ee97e24..8c34bca`, #36) added S-033 and S-034, both low. The
eleventh (2026-11-02, `8c34bca..805a5ed`, #37 to #41) added S-035 and
S-036, both low. The twelfth (2026-11-03, `805a5ed..0572592`, #42 to
#45) added S-037, low. The fifteenth (2026-11-09, `05bbd95..6c2e947`, #52
to #55) added S-038 and S-039, both low. The sixteenth (2026-12-08,
`6c2e947..7c04ca6`, #56 to #62) added S-040 to
S-043, all low.

IDs are unique across all worklists and continue from the highest S-number used,
including one that so far appears only in a review log (`SECURITY.md`, "Our own
findings").
Each item has a status (open / fixed / won't fix) and, once fixed, the commit
that fixed it.

## Medium

### S-001 · Medium · `DirStore` writes through symlinks and opens special files in an untrusted shard directory

- **Where:** `crates/neoblast/src/store.rs:119-124` (`write_shard` uses
  `fs::write`, which follows symlinks), `crates/neoblast/src/store.rs:128-136`
  (`get` opens any entry type), reached from `crates/neoblast/src/main.rs:142`
  (`neoblast heal`).
- **Problem:** `ShardSource` treats shard bytes as untrusted, and `get` already
  defends against planted oversized files, so the directory is in the hostile
  model. But if `seg-NNNNNN/III.shard` is a symlink, `get` follows it, sees the
  wrong size and reports the shard missing; heal then rebuilds it and
  `fs::write` truncates and overwrites the symlink's target. Heal never
  decrypts, so a hostile publisher chooses the rebuilt bytes: they pick any data
  shard content, compute parity and the manifest with the public API, ship the
  directory with that shard replaced by a symlink (to `~/.bashrc`, say), and
  `neoblast heal` writes their bytes there (length a multiple of 64; padding
  with comment characters makes a script). A FIFO in place of a shard makes
  `File::open` block forever, so heal or open hangs.
- **Verified:** reproduced with the CLI on 2026-10-14: seal 2-of-4, replace
  `seg-000000/000.shard` with a symlink to a file outside the store, run
  `neoblast heal`. The outside file was overwritten with the rebuilt shard.
  A fresh agent then reproduced it independently (heal reported "rebuilt 1
  shard(s)", exit 0; the target now held the shard's bytes) and the FIFO hang
  (killed by a 5 s alarm). It also found the bug is wider: a dangling symlink
  makes heal create a file wherever the user can write, and a symlinked `seg-*`
  directory redirects every write, because `create_dir_all` follows it.
- **Fix:** in `DirStore`, refuse anything that `symlink_metadata` does not
  report as a regular file before reading (this also refuses FIFOs; `O_NOFOLLOW`
  would need the `libc` crate, which the crate does not use). Write shards to a temporary file in the segment
  directory and `rename` it into place (rename replaces a symlink, never its
  target). Also refuse a `seg-*` directory that is a symlink. Add a regression
  test to `crates/neoblast/tests/review_regressions.rs` for each case: a
  symlinked shard (target untouched), a dangling symlink (nothing created) and a
  symlinked `seg-*` directory.
- **Release:** blocks v0.0.1 (recommended). The fix is in `crates/`, so it
  changes every target's `code_id` and needs a new 24 h campaign. The
  alternative is to ship v0.0.1 with this listed as a known issue and fix it in
  v0.0.2; that is the maintainer's call.
- **Status:** fixed in `9a542da` (#6). Regression tests: the `s001_*` tests in
  `crates/neoblast/tests/review_regressions.rs`, each confirmed to fail on
  `e24f453`.

## Low

### S-002 · Low · A publisher can make different shard subsets decode to different content

- **Where:** `crates/neoblast/src/stream.rs:141-153` (open decodes from the
  first k shards that match their hashes), `crates/neoblast/src/stream.rs:218-236`
  (heal checks only the shards it rebuilds).
- **Problem:** the root commits to each shard's hash, but nothing checks that
  the n shards form one Reed-Solomon codeword. A publisher holds the read key,
  so they can encrypt two plaintexts under the same nonce, use one for the data
  shards and derive the parity from the other. With n − k ≥ k (the default
  20-of-50), a reader who gets only parity shards, for example because the data
  shards were censored, opens different content from a reader who gets the data
  shards. Any mixed subset fails authentication. The link alone does not pin a
  single plaintext.
- **Fix:** no format change is needed. Either check every parity shard against
  the manifest when sealing is verified and when healing (re-encode from the
  decoded data and compare all n hashes, then refuse the file as inconsistent),
  or state in `spec/threat-model.md` that a link pins shard bytes, not a unique
  plaintext against its own publisher.
- **Note (2026-10-21):** heal and open rebuild from the first k shards that
  match the manifest. In an inconsistent segment another k could rebuild a
  shard that matches, so heal reports `RebuildMismatch` (S-011) where a
  different choice would have repaired it. Only the manifest's author can
  cause this, and the fix above covers it.
- **Release:** not blocking.
- **Status:** fixed in `ecc91cb` (#44), by both remedies, as the
  maintainer chose (decision 0010). `open_manifest` and `heal_manifest`
  rebuild every segment's n shards from the k verified ones and compare
  each with the manifest (`first_mismatch` in `stream.rs`); `open` refuses
  the file with `RebuildMismatch`, and `heal` checks every segment, even
  one with nothing missing, still stores rebuilt shards that match, and
  reports the first that does not. `spec/header.md` ("Check the codeword")
  and `spec/threat-model.md` (rule 4) state it. Regression test:
  `s002_shards_that_are_not_one_codeword_are_refused` in
  `review_regressions.rs`, on one file's data shards listed with another's
  parity under the same key: with the code before, the data shards opened
  the one file and the parity shards the other; now opening from the data
  shards, from the parity shards, or from one of each, and a heal with
  nothing missing, all fail, and the same shards from one seal pass. It
  fails with the check removed from `open`, from `heal`, or with heal
  skipping intact segments again. `s019_a_shard_of_the_wrong_length_counts_as_missing`
  now expects `open` to refuse that file. An intact open is about 40%
  slower and an intact heal about 50%; working memory stays within
  decision 0009's 32 MiB (measurements in decision 0010).

### S-003 · Low · The read key passes through argv and unwiped copies

- **Where:** `crates/neoblast/src/main.rs:45-47` (`neoblast open <link>` takes
  the read link as an argument), `crates/neoblast-format/src/caps.rs:120-124`
  (`decode` builds an uppercase `String` and a `Vec` of the key that are not
  zeroized).
- **Problem:** command-line arguments can be seen by other local users via `ps`
  and end up in shell history. That does not break the rule that secrets
  appear only after `#`, but it puts the key in more places than needed.
  `FileReadCap` itself is `ZeroizeOnDrop`.
- **Fix:** let `open` read the link from stdin or a file (keeping the argument
  for convenience, with a warning in `--help`), and decode the key fragment into
  `Zeroizing` buffers.
- **Release:** not blocking.
- **Status:** fixed in `ef16ebb` (#43). `neoblast open` and `heal` read the
  link from the first line of stdin, at most 4096 bytes, when it is left
  out or `-`, into a buffer of that size that is wiped on drop; an argument
  still works, and `--help` warns about it. `caps.rs` decodes into
  `Zeroizing` buffers with `decode_mut`, so the uppercase text and the
  decoded bytes are wiped, on an error too. Tests:
  `s003_open_and_heal_read_the_link_from_stdin` in
  `crates/neoblast/tests/cli.rs` (a newline, `-`, CRLF, a last CR, no
  newline, a second line, an argument with stdin ignored, 4096 bytes pass;
  4097, empty, a blank line, `-` with nothing and a line not UTF-8 fail;
  `heal` with a verify link, a read link and an argument; both
  `--help`s), and
  `s003_key_fragment_errors_are_unchanged` in `caps.rs`. Not tested, as
  safe Rust cannot observe it: that the buffers are wiped. Left: the
  standard library's own stdin buffer, and the terminal's echo of a link
  pasted at it.

### S-004 · Low · The nightly fuzz job installs an unpinned `cargo-fuzz`

- **Where:** `.github/workflows/fuzz.yml:23` (`cargo install cargo-fuzz --locked`).
- **Problem:** each night's run takes whatever `cargo-fuzz` version is newest,
  so it is not pinned to an exact version. (Verification found it is not the
  only one: the same job's `toolchain: nightly` floats too.) The job has
  `contents: read` and no secrets, so the exposure is small.
- **Fix:** `cargo install cargo-fuzz --version <exact> --locked`, with
  Dependabot or a manual bump.
- **Release:** not blocking (CI only; not in `code_id`).
- **Status:** fixed in #12: `cargo-fuzz` 0.13.2 and `nightly-2026-10-14`, the
  compiler of the v0.0.1 campaign.

### S-005 · Low · Rejecting a planted manifest can cost about 3.2 times its size in memory

- **Where:** `crates/neoblast/src/manifest.rs:76-84` (`Manifest::decode`
  builds a list of hashes per segment before comparing with the link's root at
  `:85`) and `:92-102` (`compute_root` collects the segment roots and the
  content-root leaves); reached from `open` and `heal` via `read_manifest`
  (`crates/neoblast/src/store.rs:86-88`) and `Manifest::decode` at
  `crates/neoblast/src/stream.rs:131` and `:206`.
- **Problem:** W-001's cap limits the manifest file to 256 MiB, but decoding
  allocates per segment before the root check. A store's supplier picks the
  header, so it can choose the smallest n (3): a sparse
  `manifest.nbl` just under the cap, a few KiB on disk, made `heal` peak at
  about 822 MiB before it failed with "manifest does not match the link's root".
  At the default 20-of-50 and 4 MiB segments the same size costs about 556 MiB.
  The `MAX_MANIFEST_LEN` doc comment suggests the cap bounds memory at 256 MiB.
- **Impact:** bounded memory use, under 1 GB whatever the header says, before
  a clean error. An honest file sealed with the same parameters costs the same,
  so the store's supplier cannot force more than the largest legitimate file.
  It matters more once peers send manifests over the network (Phase 2).
- **Fix:** compute the segment roots and the content root from the raw bytes
  and compare with the expected root before building any per-segment list, or
  keep the hashes flat; correct the doc comment; add a regression test.
- **Verified:** reproduced twice by a fresh agent with the release CLI at
  `a9445d9`.
- **Release:** not blocking (a `crates/` change; v0.0.2).
- **Status:** fixed in #15. `Manifest::decode` computes the root from the
  raw bytes, one segment at a time and one tree node per level, and compares
  it before listing any hash; a manifest that passes keeps its hashes in one
  flat list, and `read_manifest` reserves exactly the declared size. On the
  reference Mac the planted manifest above (264 MB) now peaks `heal` at
  267 MB, 1.01 times its size, against 630 to 862 MB before (3 runs each).
  Regression test: `manifest::tests::s005_the_root_is_compared_before_the_bytes_are_copied`
  (#16 renamed it, and `Manifest` now keeps its encoding instead of a flat
  hash list; it marks the copy, and the peak above covers everything else);
  `tree::tests::builder_matches_level_by_level_pairing` checks the new tree
  builder against the old pairing, and the golden vectors are unchanged.

### S-006 · Low · An unfixed medium finding's exploit details were public before its fix

- **Where:** `plans/todo/security-review-s-series.md`, S-001, published with
  #5 (`b3c3c63`), about 5.5 hours before the fix in #6 (`9a542da`).
- **Problem:** the worklist described S-001 step by step while `main` was
  still vulnerable. `SECURITY.md` asks outside reporters to report privately,
  but says nothing about the maintainers' own unfixed findings.
- **Impact:** none on users: nothing had been released. A later finding could
  be exposed the same way.
- **Fix:** keep open findings of medium severity or higher out of the public
  repo, in a private draft advisory, until the fix merges, and land the
  worklist entry with the fix. Say so in `SECURITY.md` and in the review
  skill. Low items that are deliberate known issues may stay public.
- **Verified:** by reading the history.
- **Release:** not blocking (process and docs).
- **Status:** fixed in the v0.0.2 version-bump PR: `SECURITY.md` ("Our own
  findings") and the `review-since` skill's notes, which the security review
  follows too. One change from the fix above: the worklist entry follows the
  fix's merge instead of landing with it, because every change is first a
  public pull request; that pull request says what changed, not how to
  exploit it. A second, in #36 (`8c34bca`): the details stay with the
  maintainers rather than in a draft advisory, which is published only
  with a release that ships such a finding unfixed (`SECURITY.md`).

### S-007 · Low · GitHub's squash merges replace the project's commit metadata

- **Where:** every squash merge on `main`.
- **Problem:** GitHub creates the merge commit itself, so it carries the
  merging account's name, GitHub as committer and signer, and the merger's
  local time-zone offset instead of UTC. The project's own commits are UTC,
  `neoblast maintainers` and signed, but those are not the ones on `main`.
  The offset can reveal a maintainer's time zone, which matters for a
  censorship-resistance project. The pre-push hook cannot catch it, because
  the merge never passes through a client.
- **Impact:** privacy. It also let a maintainer's personal account into
  commit metadata; see S-008.
- **Fix:** merge so that the project's own commits land on `main` unchanged
  (for example a fast-forward of a squashed, UTC-stamped commit), or confirm
  where GitHub takes the offset from and set it to UTC. Rewriting the existing merges would need a force-push
  to `main`, which is the maintainer's call; copies may already exist.
- **Verified:** by reading the commit metadata of all merges on `main`.
- **Release:** not blocking, but decide the merge method before tagging, since
  the release commit will be one of these merges.
- **Status:** fixed in the PR after #56, by decision 0012: every change
  reaches `main` as a fast-forward of the project's own commits, and the
  merge button is never used. #9 and #10 were re-made on `main` with the
  project's identity (`36cb370`, `5393f67`), and every merge from #11 on
  was a fast-forward. The merges up to #8 keep GitHub's metadata; rewriting
  them would need a force-push to `main`, which stays the maintainer's
  call. `protect-main` allows the button only to squash, and one method
  must stay allowed, so a squash from the button is caught only after the
  fact, by the hygiene job on `main`; the maintainer's own push cannot
  land unless that job has passed (`hygiene-required`, S-014).

### S-008 · Medium · A maintainer's personal account reached public history

- **Where:** GitHub-side merge and branch-update commits made during the
  release.
- **Problem:** the GitHub CLI on the maintainer's machine was logged in to a
  personal account. Actions taken through it on GitHub put that account's name
  and address into commit metadata on `main` and onto GitHub's own records.
- **Impact:** it links a maintainer's identity to the project, which the
  threat model treats as sensitive (an author can be ordered or pressed).
- **Fix:** on 2026-10-16 the maintainer re-made the affected commits on
  `main` with the project's identity, moved the `v0.0.1` tag, re-created the
  release as `neoblast-dev`, and deleted the merged branches. Still to do:
  remove the remaining GitHub-side copies. A CI step (#12) now refuses any
  commit after `5393f67` whose author, committer, co-author or sign-off is not
  the project, in UTC; the pre-push hook cannot see merges made on GitHub.
- **Verified:** by reading the commit metadata and the remote refs.
- **Release:** v0.0.1 is tagged on the corrected commit.
- **Status:** fixed on `main`, and the CI check landed in #12; open until the
  GitHub-side copies are removed. This entry predates the rule in
  `SECURITY.md`, "Our own findings" (S-006), and stays as it is (maintainer's
  call, 2026-10-20).

### S-009 · Low · The 0.0.1 changelog left out that a hostile store can stop `heal`

- **Where:** `CHANGELOG.md`, 0.0.1, Security and Known issues.
- **Problem:** the Security section says a store directory is treated as
  hostile, but the known issues omitted W-003 and W-004 (one planted path
  ends the whole heal), W-005, and that `heal` also skips the disk sync
  (W-007).
- **Fix:** two known issues added (W-003 and W-004 together, and W-005) and
  W-007's widened to `heal`, in the Phase 1 closing PR; the GitHub release
  notes updated to match.
- **Verified:** by comparing the changelog with the worklists and
  `crates/neoblast/src/stream.rs`.
- **Release:** not blocking (docs).
- **Status:** fixed in the Phase 1 closing PR.

### S-010 · Low · On macOS, a volume without full syncs made every seal fail

- **Where:** `crates/neoblast/src/store.rs`, `sync_dir`, since #13.
- **Problem:** a file system that cannot sync directories was meant to be
  accepted as it is. On Apple systems std's `sync_all` is `F_FULLFSYNC`, and a
  file system without it answers `ENOTSUP`, which Rust reports as
  `Uncategorized`, not `Unsupported`; only the latter was accepted. devfs is
  one; some network and FUSE file systems likely are too.
- **Impact:** availability. A seal onto such a volume failed at its first
  shard and left partial shards and no manifest; v0.0.1 worked there. A heal
  wrote its shards but reported a sync error. It fails closed.
- **Fix:** on Apple systems `sync_dir` calls `F_FULLFSYNC` itself and falls
  back to a plain `fsync` on `ENOTSUP`, as SQLite does, and `ENOTSUP` is
  accepted by name.
- **Verified:** by a fresh agent, which reproduced the error kind on devfs.
- **Release:** fixed before the v0.0.2 campaign.
- **Status:** fixed in #20. Regression test:
  `store::tests::s010_a_directory_without_full_sync_is_accepted`.

### S-011 · Low · A publisher's inconsistent segment still stopped `heal` part-way

- **Where:** `crates/neoblast/src/stream.rs`, `heal_manifest`; the behaviour
  predates the range, the claim that it was gone (CHANGELOG, `heal_stream`'s
  doc) came with #13.
- **Problem:** whoever builds the manifest can commit to shards that are not
  one Reed-Solomon codeword (the S-002 setup). A shard rebuilt from the others
  then fails its hash, and heal returned at once: later segments were not
  repaired and the last directory was not synced. Only the manifest's author,
  in practice the publisher, can cause it.
- **Impact:** a publisher can block repair of their own file only.
- **Fix:** such a shard is skipped like an unwritable one, every other segment
  is still repaired, and the segment is reported at the end, ranking with an
  unrecoverable one.
- **Verified:** by a fresh agent, which ran a proof of concept.
- **Release:** fixed before the v0.0.2 campaign. S-002 itself stays open.
- **Status:** fixed in #20. Regression test:
  `s011_an_inconsistent_segment_does_not_stop_heal`.

### S-012 · Low · The hygiene job can print more than hashes

- **Where:** `.github/workflows/hygiene.yml`, steps 1 and 2 (before #12).
- **Problem:** the UTC step prints each failing commit's author and committer
  addresses and dates, and the session-link step the matching lines. A commit
  made as the project but committed elsewhere in local time fails here, before
  the hash-only identity step, and its committer address and offset reach the
  public Actions log.
- **Impact:** privacy. The same data is in the pushed commit, but the log
  repeats it.
- **Fix:** print only hashes in both steps.
- **Verified:** by a fresh agent, from the workflow.
- **Release:** in step 7c′ (#21), applied by hand.
- **Status:** fixed in #21: every step prints only
  hashes or tag names, and the UTC step runs with `pipefail`, so it fails
  closed.

### S-013 · Low · Attribution outside git's trailer block passes the hygiene job

- **Where:** `.github/workflows/hygiene.yml`, the identity step (#12).
- **Problem:** the step reads trailers as git parses them. A `Co-authored-by`
  line in an earlier paragraph, or followed by prose when there is no
  sign-off, is not a trailer, and other keys (`Co-developed-by`,
  `Reviewed-by`) are not checked.
- **Impact:** privacy: a name could reach public history. Criterion 1 names
  only `Co-authored-by` and `Signed-off-by` trailers, which are caught.
- **Fix:** also scan the whole message for `<key>-by:` lines that do not name
  the project, printing only hashes.
- **Verified:** by a fresh agent, in a scratch repository.
- **Release:** in step 7c′ (#21), applied by hand.
- **Status:** fixed in #21: a new step fails any
  `<key>-by:` line, anywhere in a message after `5393f67`, that does not name
  the project. Lines git does not read as trailers either (quoted, bulleted,
  `Reviewed by:`) are not checked.

### S-014 · Low · `[skip ci]` skips the hygiene job

- **Where:** GitHub Actions; `.github/workflows/hygiene.yml`.
- **Problem:** a head commit whose message contains `[skip ci]` or a similar
  marker runs no workflow, so a bad commit can be fast-forwarded to `main`
  unchecked. The next run catches it, after it is public.
- **Fix:** make the hygiene check required for `main` in a ruleset; a skipped
  required check blocks the push.
- **Verified:** by a fresh agent, from GitHub's documented behaviour; the
  repository's settings could not be seen.
- **Release:** in step 7c′ (maintainer, settings).
- **Status:** fixed 2026-10-20, in the settings. The review found `main`'s
  ruleset already requires the check, but organisation admins may bypass it,
  so a `[skip ci]` push by an admin was not stopped. A second ruleset,
  `hygiene-required`, now requires only the `hygiene` check from GitHub
  Actions on the default branch, with no bypass; read back through the API.
  The check is matched by its name and source, so a commit that changes
  `hygiene.yml` itself can pass it; changes under `.github/` are reviewed
  like any other (the fifth review).

### S-015 · Low · Tags are not checked for the project's identity

- **Where:** `.github/workflows/hygiene.yml`, `release.yml`; `RELEASING.md`
  tags with `git tag -s`, which takes the local identity and time zone.
- **Problem:** nothing checks a tag's tagger name, address or offset.
  `v0.0.1`'s tag is the project's, in UTC.
- **Fix:** check them in the hygiene job on tag pushes, printing only the tag.
- **Verified:** by a fresh agent.
- **Release:** in step 7c′ (#21), applied by hand, before `v0.0.2` is tagged.
- **Status:** fixed in #21: the hygiene job checks
  every tag, and the Release workflow the tag it publishes, before anything
  is published; `RELEASING.md` tags in UTC and checks the tag before pushing
  it. A tag of a tag passed these checks (S-017).

### S-016 · Low · On macOS, a failed full sync was reported as a success

- **Where:** `crates/neoblast/src/store.rs`, `full_sync`, since #20 (S-010's
  fix).
- **Problem:** a directory's `F_FULLFSYNC` that failed for any reason was
  followed by a plain `fsync`, as SQLite does. If the drive failed to flush
  its cache, `F_FULLFSYNC` returns `EIO`, and the plain `fsync` after it,
  which does not flush the cache, can succeed. Files there get only a plain
  `fsync` (#18), so shards still in the drive's cache were reported as
  written. Before #20, std's `sync_all` returned that error. S-010's entry
  and #20's commit describe a fallback on `ENOTSUP` only.
- **Impact:** durability: after a power loss, a seal or heal reported as
  complete can be missing shards. Needs a failing drive, not an attacker.
- **Fix:** an `EIO` from `F_FULLFSYNC` is returned. Every other error still
  falls back, since they vary by file system (`ENOTSUP` on devfs, others on
  network and FUSE file systems) and mean only that it is not offered.
- **Verified:** by two fresh agents, from rustix's and std's source and by
  probing APFS, HFS+, FAT32, exFAT and devfs (only devfs refused, with
  `ENOTSUP`).
- **Release:** fixed before the v0.0.2 campaign.
- **Status:** fixed in #23 (`86b8a67`). Regression test:
  `store::tests::s016_a_failed_full_sync_is_not_hidden`.

### S-017 · Low · A tag of a tag passed the tag checks

- **Where:** `.github/workflows/hygiene.yml`, the tag step, `release.yml`'s
  tag step and `RELEASING.md` step 2 (#21).
- **Problem:** the checks read only the outer tag. Re-tagging in place
  (`git tag -f -s v0.0.2 -m v0.0.2 v0.0.2`) makes a tag whose target is the
  old tag, which is pushed with it and keeps its own tagger, address and
  offset. A tag of a tree or blob passed too.
- **Impact:** privacy: an identity the checks exist to stop could reach
  GitHub inside a tag that passes them. Needs a maintainer's mistake.
- **Fix:** every check also requires the tag to point at a commit
  (`%(type)`; `%(*objecttype)` peels through to the commit and would not
  see it). `RELEASING.md` says to delete and re-make a bad tag, never
  `git tag -f` over it.
- **Verified:** by two fresh agents, in a scratch repository.
- **Release:** fixed before `v0.0.2` is tagged, applied by hand.
- **Status:** fixed in #23 (`86b8a67`). Tested in a scratch
  repository: a tag of a tag and a tag of a tree fail both checks; a project
  tag of a commit, and `v0.0.1`, pass.

### S-018 · Low · Some crafted attribution lines passed the hygiene job

- **Where:** `.github/workflows/hygiene.yml`, the attribution step (#21,
  S-013).
- **Problem:** a line that follows a lone carriage return was read as part
  of the line before, and a key with a Unicode hyphen (`Co‐authored‐by`)
  did not match. Either way the name is in the public message.
- **Impact:** privacy, for a crafted message only; tools write ASCII
  `-by:` lines ending in a newline, which were caught.
- **Fix:** a lone carriage return also ends a line, and any byte that is not
  a letter, digit, space or colon counts as the hyphen before `by:`, so
  `Standby:` and the like still pass.
- **Verified:** by two fresh agents, in a scratch repository.
- **Release:** fixed before `v0.0.2` is tagged, applied by hand.
- **Status:** fixed in #23 (`86b8a67`). Tested in a scratch
  repository: lone carriage returns, U+2010 and U+FF0D hyphens and a
  `Reviewed-by` naming someone else fail; `Standby:`, a CRLF sign-off by the
  project and a URL containing `-by:` pass; so does all of `main`'s history.

### S-019 · Low · A shard of the wrong length stopped `heal`

- **Where:** `crates/neoblast/src/stream.rs`, `verify_all` and
  `first_k_verified` (predates the range).
- **Problem:** a shard was checked against its hash but not its length; the
  length was left to the source, and `ShardSource::get` only "should" check
  it. A manifest can commit to a shard of another length. From a source
  that does not check, heal handed it to the decoder, whose error stopped
  the run: later segments were not repaired, and an earlier lost segment was
  not reported. `DirStore` checks the length, so the CLI was not affected.
- **Impact:** a publisher can stop repair of their own file only, through a
  library caller's source.
- **Fix:** a shard counts only if it is as long as the header says, whatever
  the source returns (parameters come only from a verified header).
- **Verified:** by a fresh agent, which ran a proof of concept.
- **Release:** fixed before the v0.0.2 campaign.
- **Status:** fixed in #23 (`86b8a67`). Regression test:
  `s019_a_shard_of_the_wrong_length_counts_as_missing`.

### S-020 · Low · `campaign.sh` ran Python with `fuzz/` on its module path

- **Where:** `fuzz/campaign.sh`, every `python3` call.
- **Problem:** `python3 -` puts the working directory, `fuzz/`, first on
  `sys.path`, so a stray `fuzz/json.py` would run in place of the module.
  A campaign refuses untracked files there, but `summary` does not check.
- **Impact:** code execution on the fuzzing machine for anyone who can
  already write into the clone. Hardening.
- **Fix:** run Python isolated (`-I`).
- **Verified:** by two fresh agents; `-I` tested with Python 3.9 (as on a
  fresh Mac) and 3.14.
- **Release:** not blocking (not in `code_id`).
- **Status:** fixed in #23 (`86b8a67`).

### S-021 · Low · The bench and vector scripts ran Python with the working directory on its module path

- **Where:** `bench/heal-check.sh`, `bench/heal-heap.sh`,
  `bench/segment-size.sh` and `tools/leopard-vectors/generate.sh`, every
  `python3` call (predates the range; S-020 fixed `campaign.sh` only).
- **Problem:** `python3 -`, `python3 -c` and `python3 -m venv` put the
  directory the script is run from first on `sys.path`, so a `json.py`,
  `pathlib.py` or `venv.py` there runs in place of the module. (`time` is
  built into the interpreter, so a `time.py` does not.)
- **Impact:** code execution for anyone who can already write into the
  directory the script runs from. Hardening, as S-020.
- **Fix:** `-I` on every call, the venv's own Python included, which now
  also runs `pip`; it still finds the venv's packages.
- **Verified:** by a fresh agent, with a planted `json.py` under the exact
  `-c` call on Python 3.9 and 3.14; a planted `venv.py` ran under
  `python3 -m venv` and not under `-I`.
- **Release:** not blocking (not in `code_id`).
- **Status:** fixed in the review PR after #26.

### S-022 · Low · An identity could ride inside a commit or tag object past the hygiene checks

- **Where:** `.github/workflows/hygiene.yml`, the identity and tag steps, and
  `release.yml`'s tag step (the commit side predates the range; the tag side
  is what S-017 left).
- **Problem:** the checks read git's parsed fields only. A merge of a signed
  tag writes a `mergetag` header holding that tag's tagger, a tag can carry
  another header (`git hash-object --literally`, which `fsck` accepts), and
  nothing read a tag's message. Each is public through `git cat-file -p`.
- **Impact:** privacy. It needs a maintainer to merge someone's signed tag,
  craft an object or write a name into a tag message. `main` has no merge
  commits, and `protect-main` requires a linear history except through its
  admin bypass.
- **Fix:** a new hygiene step allows a commit after `5393f67` only `tree`,
  `parent`, `author`, `committer` and `gpgsig` headers, with the author and
  committer read as stored, and a signature only as an SSH-armored block of
  base64. Both tag checks read the tag object as stored: only `object`,
  `type commit`, its name and the project's tagger in UTC, and as message
  only the tag's name and an SSH-armored block. A NUL becomes a control
  byte first, which fails every line, so it cannot hide the rest of a line
  from mawk. Nothing verifies
  the signature, so a block of base64 letters could still spell a name; an
  allowed-signers check would close that.
- **Verified:** by two fresh agents, in scratch repositories.
- **Release:** fixed before `v0.0.2` is tagged, applied by hand.
- **Status:** fixed in the review PR after #26. Tested on crafted objects
  under mawk, gawk and BSD awk: a `mergetag` or `encoding` header, another
  tag header, a name in a commit's or a tag's signature block or after it,
  a NUL in an author or tagger line, a name in a tag's message or after a
  lone carriage return, a tag whose name and message differ, and a tag of
  a tag all fail; all of `main`'s history, `v0.0.1`, and a tag next to a
  branch of the same name pass.

### S-023 · Low · A commit could reach `main`, and a tag be released, with `deny` failing

- **Where:** the merge rule in `plans/completed/v0.0.2.md`, and `release.yml`'s
  `verify` job (predates the range).
- **Problem:** `protect-main` requires `deny` among other checks, but the
  fast-forward push goes through its admin bypass, so only the maintainer's
  own wait enforces them. #25 was pushed 42 s after its CI began; `deny`
  then failed on RUSTSEC-2026-0385, published 2026-10-23, after the last
  green run. The Release workflow's `verify` job does not run `cargo deny`,
  so tagging #25 would have published with a lock file the advisory flags.
- **Impact:** a release built from a lock file with a known advisory, which
  `cargo install --locked` would install.
- **Fix:** `verify` runs `cargo-deny-action`, pinned as in CI, before the
  tests, and the merge rule waits for `gh pr checks <n> --watch --fail-fast`
  to succeed before the push.
- **Verified:** by two fresh agents, from the runs' times, the rulesets and
  advisory-db's history.
- **Release:** fixed before `v0.0.2` is tagged, applied by hand.
- **Status:** fixed in the review PR after #26.

### S-024 · Low · Library users can keep the `ctutils` that RUSTSEC-2026-0385 flags

- **Where:** the crates' `Cargo.toml` files set no minimum for `ctutils`,
  which `universal-hash` 0.6.1 asks for as `0.4`; `c3d405d` fixed this
  repository's lock files only.
- **Problem:** a program that uses `neoblast-crypto` as a library resolves
  `ctutils` itself. A lock file that already holds 0.4.2 or 0.4.3 keeps it.
  Where cargo honours a `rust-version` below 1.87 (resolver 3, the default
  from edition 2024), it picks 0.4.2, and `cargo update -p ctutils` keeps
  it; `--precise 0.4.5` moves it.
- **Impact:** in such a program, the tag comparison `poly1305` makes through
  `universal-hash` might not run in constant time. Probably not exploitable,
  since whether a tag is accepted is public anyway; not proven.
- **Fix:** the CHANGELOG tells library users how to update `ctutils` to
  0.4.4 or later. A minimum in `neoblast-crypto` would be a new direct
  dependency (the blast-radius rule in `decisions/README.md`) and changes
  `code_id`, so it waited until after v0.0.2 (see Status).
- **Verified:** by two fresh agents, with `cargo generate-lockfile` for a
  downstream crate at each `rust-version`.
- **Release:** not blocking.
- **Status:** fixed in `805a5ed` (#41). `neoblast-crypto` requires
  `ctutils = "0.4.4"` through the workspace, with the reason beside the
  blast-radius groups in `Cargo.toml` and in `decisions/README.md`: nothing
  calls it, so no wrapper, and an exact pin would clash with other users of
  0.4. All three lock files list it. The CI `deny` job checks that
  `neoblast-crypto` lists `ctutils ^0.4.4` as a normal, non-optional
  dependency for every target, that `cargo update -p ctutils --precise
  0.4.4` resolves, and that 0.4.3 fails on `neoblast-crypto`'s requirement;
  on the commit before, the step fails, as it does with the requirement
  moved to dev-dependencies, made optional, limited to one target, or set
  to 0.4.3 or 0.4.5. A downstream
  crate with `rust-version = "1.86"` and edition 2024 now resolves 0.4.7,
  where it resolved 0.4.2. `code_id` changes, so fuzz hours start again.
  The CHANGELOG note is in the review PR after #26 and in `[Unreleased]`.

### S-025 · Low · A NUL in a commit message hides the rest of it from the message checks

- **Where:** `.github/workflows/hygiene.yml`: the identity step's trailers,
  the session-link `--grep`, the attribution step's `%B` (S-008, S-013 and
  S-018, before the range) and S-022's header step, which skips the message
  (`118f710`).
- **Problem:** git reads a commit message only up to its first NUL. A
  commit object (`git hash-object -t commit --literally`) whose message
  holds `hidden`, a NUL, then `Co-authored-by: Alice <a@example.org>` shows
  `%B` as `subject`, a blank line and `hidden`; its trailers are empty;
  `--grep=alice` finds nothing; and S-022's step passes, since after the
  blank line it reads nothing. `git fsck` only warns (`nulInCommit`). The
  whole message is public through `git cat-file -p`. S-022 says a NUL
  "cannot hide the rest of a line", which holds for headers only.
- **Impact:** privacy, as S-022. It needs a maintainer to craft a commit
  object and push it.
- **Fix:** in S-022's step, fail any control byte but a tab, a CR included,
  in the message
  as stored (`body && /[\001-\010\013-\037\177]/ { bad = 1 }` before
  `body { next }`). No commit since `5393f67` holds one.
- **Verified:** reproduced under mawk 1.3.4 in a scratch repository by a
  fresh agent, then again by the reviewer; GitHub's own acceptance of the
  push was not tested.
- **Release:** fixed before `v0.0.2` is tagged, applied by hand; not in
  `code_id`.
- **Status:** fixed in `9b8cefe` (#30), in
  `.github/checks/commit-object.awk` (W-031). `.github/checks/test.sh`
  (`642ebc0`) fails without it, and no commit since `5393f67` fails with it.

### S-026 · Low · Nothing checks that a commit or tag is signed, or by whom

- **Where:** `.github/workflows/hygiene.yml` and `release.yml`'s `verify`
  job; `RELEASING.md` step 2 (predates the range; S-022's fix names it as
  what is left).
- **Problem:** CLAUDE.md says commits are signed and `RELEASING.md` says the
  tag is SSH-signed, but S-022's checks allow a signature without requiring
  one, and nothing runs `git verify-commit` or `git verify-tag`. An unsigned
  tag, made with `git tag -a` in place of `-s`, passes both workflows; so
  does a block of base64 letters that spells a name. `RELEASING.md` says the
  checks refuse a tag with "anything but its name and its signature as
  message", which reads as if a signature were required.
- **Impact:** a released tag that is unsigned, or signed by another key,
  with no check failing. Pushing a tag needs write access and publishing
  needs approval in the `release` environment, so this is about provenance
  and the documented guarantee, not about who can release.
- **Fix:** commit the project's SSH public keys as an allowed-signers file,
  and have `verify` (and the hygiene tag step) run `git -c
  gpg.ssh.allowedSignersFile=<file> verify-tag`; until then, `RELEASING.md`
  says only that a signature, if there is one, must be an SSH block.
- **Verified:** by the reviewer, with an unsigned tag and an unsigned commit
  under both checks; confirmed by a fresh agent.
- **Release:** not blocking; the tag step in `RELEASING.md` makes a signed
  tag.
- **Status:** fixed in `9f7839a` (#40), applied by hand.
  `.github/allowed_signers` lists one key, the project's
  (`SHA256:2LjH1DdSXCnd0CCNXdzF5XrJ52pFg8PqF0Z92uhH3aI`), which signed
  every commit from `f2380e7` on and both tags. `.github/checks/signed.sh`
  runs `git verify-commit` or `verify-tag` against a given allowed-signers
  file and prints nothing. It sets the file, `ssh-keygen` and, for OpenPGP
  and X.509 signatures, `false` on the command line, so neither a git
  config nor the caller's GnuPG keys change the result, and it never reads
  the revision as an option. The hygiene job checks every commit from
  `f2380e7` on and every tag against the file as `main` holds it, so a key
  that a pull request adds counts only after it merges; the checkout's
  file is read only while `main` has never held one. The Release workflow
  checks the tag before anything is published, and `RELEASING.md` has the
  check run before the tag is pushed. Older commits are not checked: three
  carry S-029's key, eight GitHub's own signature, and three another key
  of the account.
  `test.sh` has 21 cases on commits and tags git writes, signed with a
  throwaway key, and 5 for usage. A commit or tag signed with the listed
  key passes. These fail: unsigned; signed with another plain key; signed
  with the listed key, its message changed; a missing file, commit or tag;
  a commit given as a tag; `--help` as the revision; OpenPGP and X.509
  signatures with GnuPG and gpgsm set to call any signature good; and a
  configured allowed-signers file in place of the given one. A configured
  `gpg.ssh.program` is not used, and nothing is printed. `mutate.sh` has
  13 new mutants, one for each part of `signed.sh`.
  Not tested: the workflows' shell around `signed.sh`, such as which file
  the step reads, which was run by hand on this repository, with a missing
  start commit, a missing file and an empty one; `valid-before`; and a
  signature in another namespace, which git refuses. Left: a retired key
  must keep its line, with `valid-before`, or the commits it signed fail;
  that option compares the committer's or tagger's date, which the signer
  sets, so a retired key that leaks can still sign a backdated commit. A
  pull request runs its own copy of the whole job, so its result is only
  as good as the review of all it changes under `.github/` (S-036). Since
  `e711e5a` (#42), `.github/checks/main-signers.sh` reads the file from
  `refs/remotes/origin/main` alone (S-035), and the checkout's file is no longer
  read while `main` has never held one (W-045).

### S-028 · Low · An indented line that git folds into an attribution line passed the hygiene job

- **Where:** `.github/checks/message.awk` (S-013, S-018; moved there by
  #30 from `hygiene.yml`, where it was the same).
- **Problem:** git reads a line that starts with a space or tab, right
  after a trailer, as part of that trailer. A message whose trailer block
  holds `Reviewed-by: neoblast maintainers <dev@neoblast.dev>` and, on the
  next line, an indented `Alice Example <alice@example.org>` gives
  `Reviewed-by: neoblast maintainers <dev@neoblast.dev> Alice Example
  <alice@example.org>` under `%(trailers:unfold)`, and passed every step:
  the attribution check read each line alone, and the identity step
  unfolds only `Co-authored-by` and `Signed-off-by`, which it does catch.
- **Impact:** privacy, as S-013. It needs a maintainer to write the
  message; GitHub reads only `Co-authored-by` lines, which were caught.
- **Fix:** a line that starts with a space or tab and holds more than
  blanks fails when it follows a `<key>-by:` line, and `object.sh` drops a
  carriage return before a newline first, so a CRLF message folds as git
  reads it.
- **Verified:** reproduced under mawk 1.3.4 by a fresh agent, then by
  another; the same for `Acked-by`. The CRLF case was found by a third.
- **Release:** fixed before `v0.0.2` is tagged, applied by hand; not in
  `code_id`.
- **Status:** fixed in #32 (`c618dea`). `test.sh` has a folded line
  after a space, after a tab, in CRLF and in one git writes, which fail,
  and an indented line after a blank line, which passes; five mutants in
  `mutate.sh`. No commit since `5393f67` fails. The fix missed a carriage
  return that git folds as a blank, two before a newline or one at the
  start of the next line (W-035, found by the code review of #32), and a
  name after a CR inside the line, which `c618dea` also passed; fixed in
  `ee97e24` (#33), where `message.awk` reads git's lines as they are.

### S-029 · Low · Three commits reached `main` signed with a key GitHub does not know

- **Where:** `c97c0d2`, `9b8cefe` and `642ebc0` (#30); the `protect-main`
  ruleset's admin bypass (S-023).
- **Problem:** the three are signed with the SSH key
  `SHA256:32dP45eSMmVSt/G/CGvcxl/P+MO3Nwj9xeTh/GSA2wc`, used nowhere else in
  the history; the root commit, the commits from `36cb370` on and `v0.0.1`
  use two SSH keys GitHub verifies for the project's account, and the eight
  from 2026-10-14 and 15 between them carry GitHub's own signature. GitHub
  shows the three as unverified (`unknown_key`). `protect-main` requires
  verified signatures, but the fast-forward push goes through the admin
  bypass, and its rule-suite records that the signature rule failed and was
  bypassed. Nothing in the hygiene job checks signatures (S-026).
- **Impact:** provenance: three commits on `main` that no known key vouches
  for. Their author, committer and content are the project's and were
  reviewed.
- **Fix:** the maintainer decides whether the key is the project's: if so,
  it is added to the project's account, and GitHub then shows the commits
  as verified; if not, the commits stay as they are, recorded here, since
  rewriting `main` would break every clone. Before each fast-forward push,
  `gh api repos/neoblast-org/neoblast/commits/<sha> --jq
  .commit.verification.verified` must print `true` for every new commit,
  until S-026's check does this in CI.
- **Verified:** by two fresh agents, from the signatures and GitHub's API.
- **Release:** not blocking.
- **Status:** fixed with S-026, in `9f7839a` (#40): the hygiene job
  checks every commit from `f2380e7` on against `.github/allowed_signers`,
  so a commit signed with a key that is not listed fails before it merges.
  Decided 2026-10-27: the key is none of the maintainer's, so it is not
  added to the project's account, and the three commits stay as they are,
  before the check's start. They were most likely
  signed by the hosted environment that made them; work made elsewhere is
  re-signed with the project's key before it merges. `f2380e7` (#31), the
  first commit after them, and every commit since are verified. (The
  ninth review corrected this line, which had named `c618dea`.)

### S-030 · Low · A signature made with an SSH certificate carries a name, and the checks pass it

- **Where:** `.github/checks/commit-object.awk` and `tag-object.awk`, the
  rules for a signature's lines (S-022, `118f710`; moved in `9b8cefe`).
- **Problem:** an SSH signature embeds the signer's public key. When the
  key is a certificate, that blob holds the certificate's key ID and
  principals in clear, such as `Alice Example <alice@example.org>`. The
  checks allow any base64 line in a signature, so a commit or tag signed
  with a certificate passes `object.sh` and every hygiene and Release step;
  the identity step reads only author, committer and trailers.
- **Impact:** privacy, as S-013: it needs a maintainer to sign with a
  certificate in place of the project's plain key, which none does today.
- **Fix:** a signature must be laid out as git writes one with a plain
  ed25519 key: 173 bytes, SSHSIG version 1, the key, namespace `git`, an
  empty reserved field, `sha512` and the signature. Every commit since
  `5393f67` and `v0.0.1` is. Pinning one key would refuse history signed
  with the project's other keys. S-026's allowed-signers file must list
  plain keys, never a `cert-authority` line.
- **Verified:** reproduced by the reviewer, with a throwaway CA and
  certificate, then by a fresh agent, which also checked the prefix
  against every signature in the history and tried the fix on a copy.
- **Release:** not blocking; fixed before the tag.
- **Status:** fixed in `8c34bca` (#36): `.github/checks/ssh-signature.awk`,
  loaded by the commit and tag checks. A first version checked only the
  signature's first line; the second agent's review found that text in the
  reserved field, which OpenSSH reads and then ignores, still passed, and
  `ssh-keygen -Y check-novalidate` called such a signature good. `test.sh`
  fails a commit and a tag that git signs with a throwaway certificate, and
  crafted signatures by a certificate or an ECDSA key, of version 2, over
  `sha256`, of another signature type, with text in the reserved field, four characters longer, with
  a `=` inside or not ending in one; the crafted valid one is a real
  signature by a throwaway key, and each failing case differs from it in
  one way. A mutant for each part of the layout but the magic and the
  namespace (W-038). The 25 commits since
  `5393f67` and `v0.0.1` pass. Until S-026, the key's 32 bytes, the
  signature's 64 and the few bits that share a base64 character with them
  are unverified and could hold anything; so are two whole bytes of the
  layout (S-034).

### S-031 · Low · A committed `.mailmap` would show another name on every project commit

- **Where:** `.github/workflows/hygiene.yml`, the identity step (predates
  the range).
- **Problem:** a `.mailmap` in the tree that maps the project's identity to
  another makes `git log`, `shortlog` and `blame` show that identity on
  every project commit. The identity step reads `%an` and `%ae`, which
  ignore the mailmap, and no step refuses the file.
- **Impact:** privacy, in every clone's history view; it needs a reviewed
  change that adds the file. GitHub's own pages are believed not to read
  `.mailmap`.
- **Fix:** the hygiene job fails a commit whose top-level tree holds a
  `.mailmap` in any case of its name, with a case and a mutant. The
  Release workflow needs no step of its own: a tag must be on `main`, every
  commit of which the hygiene job checks.
- **Verified:** reproduced by the reviewer, then by a fresh agent.
- **Release:** not blocking; fixed before the tag.
- **Status:** fixed in `8c34bca` (#36): `.github/checks/tree.awk`, run as
  `object.sh tree` on `git ls-tree` of every commit since `5393f67` by the
  step "No mailmap", which fails if `git ls-tree` does. Any top-level name
  that starts with `.mailmap`, in any case and quoted or not, fails, as a
  file system could ignore a trailing dot or space or an invisible
  character; every byte outside ASCII is left out first, as ls-tree
  writes it in octal or as it is (found by the second agent's reviews).
  `test.sh` fails `.mailmap`, `.MailMap`, `.mailmap.`, U+200C after or
  before `.mailmap`, quoted or not, and one git makes, and passes
  `docs.mailmap` and a quoted `café.md`; eight mutants. No commit since
  `5393f67` holds one. Since `1f30277` (#38), nor may a name that starts
  with a dot, once bytes outside ASCII are left out, hold one, as written
  or in octal, so that `.maılmap`, with a dotless i, fails without knowing
  how a file system folds it (the security log's note on #36), also after
  U+200C: `test.sh` fails `.gıthub` and U+200C before `.github`, as they
  are and quoted, beside `.github` passing both ways, `.maılmap` as it is
  and after U+200C, and a quoted `.mailmap` in ASCII; six mutants. So
  `é.md` fails too, and a dot-name with a backslash before three digits;
  the check fails closed, and the project has none.

### S-032 · Low · The release gate's rule for the tagged commit is stated as a result, not a check

- **Where:** `plans/completed/v0.0.2.md`, criterion 10's amendment and row 8
  (`c618dea`, `ee97e24`).
- **Problem:** the gate says the tagged commit changes only logs, plans and
  the CHANGELOG, "so the logs cover every commit before it", and row 8
  names "the commit that logs the reviews of the PR after #32". A commit
  that lands after #33 and before the tag still meets row 8's words, while
  no log covers it.
- **Impact:** a release whose tag's parent no review covers, the gap
  W-037 was meant to close.
- **Fix:** before tagging, check that the tag's parent is both logs'
  newest Tip and baseline, that the tag commit has one parent, and that
  `git diff --name-only <tag>^ <tag>` lists nothing outside `docs/logs/`,
  `plans/` and `CHANGELOG.md`; the gate and row 8 say so.
- **Verified:** by a fresh agent, from the plan's text.
- **Release:** must be fixed before the tag; it changes only `plans/`.
- **Status:** fixed in #36 (`8c34bca`), which restates the gate; its
  checks held when `v0.0.2` was tagged on `083edfe` (#37), and
  `RELEASING.md` keeps them for every release. S-033 corrects its
  `git diff`, which a rename could get past.

### S-033 · Low · A rename gets past the release gate's file check

- **Where:** `plans/completed/v0.0.2.md`, criterion 10's checks, and S-032's
  fix (#36, `8c34bca`).
- **Problem:** the gate checks that the tagged commit changes nothing
  outside `docs/logs/`, `plans/` and `CHANGELOG.md` with `git diff
  --name-only`, which detects renames, so a moved file lists only its new
  path: `git mv .github/workflows/release.yml plans/release.yml` lists
  only `plans/release.yml`, and so does a rename that also edits the file.
- **Impact:** a release commit that moves a workflow or a crate's file
  into `plans/` would pass the gate's check; it is a maintainer's commit,
  reviewed by an agent before it merges.
- **Fix:** `git diff --no-renames --name-only <tag>^ <tag> -- .
  ':!docs/logs/' ':!plans/' ':!CHANGELOG.md'`, run at the top of the work
  tree, must print nothing; copies, deletions and mode changes are listed
  either way.
- **Verified:** reproduced by the reviewer, then by a fresh agent, with git
  2.54, also with `diff.renames=copies`.
- **Release:** must be fixed before the tag; it changes only `plans/`.
- **Status:** fixed in `083edfe` (#37), the commit `v0.0.2` tags, which
  states the check as above; it printed nothing when `v0.0.2` was tagged.
  `RELEASING.md` keeps it for every release.

### S-034 · Low · Two bytes of a signature's fixed layout are not checked

- **Where:** `.github/checks/ssh-signature.awk` (#36, `8c34bca`, S-030).
- **Problem:** the fixed segments end where base64's 3-byte groups do, so
  the bytes at offsets 65 and 108 (from 0), the namespace length's high
  byte and the signature length's low byte, are not compared, nor are
  the two padding bits of the last character before `=`. A signature
  with either byte changed passes
  `object.sh` for commits and tags, though OpenSSH refuses it. The comment
  says only "the few bits that share a base64 character" with the key and
  signature stay free.
- **Impact:** two more unchecked bytes beside the key's 32 and the
  signature's 64, which S-026 already leaves free; nothing that OpenSSH
  would parse differently.
- **Fix:** characters 87-88 must decode to a zero byte (`A` at 88, one of
  `AEIMQUYcgkosw048` at 87), 145-146 to `0x40` (`Q`, then one of `A-P`),
  and 231 must have its low bits clear; a case and a mutant for each, and
  the comment names them.
- **Verified:** reproduced by both reviewers with a throwaway key, then by
  a fresh agent, which also checked that the fix passes all 26 commits
  since `5393f67` and `v0.0.1`.
- **Release:** not blocking; a `.github/` change, so after the tag
  (W-037), with W-038.
- **Status:** fixed in `1f30277` (#38): `ssh-signature.awk` checks
  characters 87 and 88, 145 and 146, and 231, and its comment names them.
  `test.sh` fails a namespace length whose high byte is 0x01, 0x40 or
  0x80, a signature length whose low byte is 0x44, 0x41 or 0x42, and
  either padding bit set, each differing from the valid signature in that
  byte or bit only. OpenSSH 10.3's `ssh-keygen -Y check-novalidate`
  refuses each of these changes made to a throwaway signature of the same
  layout, and accepts it unchanged. A mutant for each check, and two for
  each of the three sets, each letting one more bit through.
  Every commit since `5393f67` and both tags pass.

### S-035 · Low · A tag named `origin/main` stands in for `main` in the signature and release steps

- **Where:** `.github/workflows/hygiene.yml`, "Commits and tags are signed
  with the project's key" (`9f7839a`, #40, S-026), and
  `.github/workflows/release.yml`, "Tag is on main" and "Tag is signed
  with the project's key".
- **Problem:** the steps name `origin/main`, and git resolves a name in
  `refs/tags/` before one in `refs/remotes/`. `actions/checkout` with
  `fetch-depth: 0` fetches every tag on every event, and the tag ruleset
  covers only `v*`, so a tag named `origin/main` on a commit that adds a
  key to `allowed_signers` makes the signature step read that file, and
  "Tag is on main" accept that commit. Reproduced on local clones: with
  the tag, the hygiene signature step and both release steps pass a
  commit and tag signed with a key `main` does not hold; without it, all
  three fail. Git warns only that the name is ambiguous.
- **Impact:** none beyond what its pusher could already do: pushing a tag
  takes write access, which also allows changing `.github/checks/`, which
  both workflows run from the commit they check (S-014), and every release
  waits for the maintainer's approval. It weakens S-026's "a key counts
  only once it has merged", and a tag left behind would keep doing so
  without a change under `.github/` on `main`.
- **Fix:** read `refs/remotes/origin/main` by its full name, resolved once,
  in all five places; optionally fail any tag whose name is not a release
  version, and widen the tag ruleset to every tag.
- **Verified:** by the reviewer and a fresh agent, on local clones only;
  the agent read `actions/checkout`'s source at the pinned commit for the
  tags it fetches, and the rulesets. Not tested: whether GitHub accepts a
  pushed tag of that name.
- **Release:** not blocking.
- **Status:** fixed in `e711e5a` (#42). `.github/checks/main-signers.sh`
  reads `refs/remotes/origin/main` alone, with `git show-ref --verify`,
  and prints its `.github/allowed_signers`; the hygiene signature step and
  the release's "Tag is signed" run it, and "Tag is on main" reads the
  same ref the same way. `git rev-parse` of the full name would still read
  a tag named `refs/remotes/origin/main` were `main` missing, as the
  second review of this fix found. `test.sh` passes `main`'s file beside a
  tag or a branch named `origin/main` and beside a tag named
  `refs/remotes/origin/main`, and fails a repository with only one of
  those tags; mutants that read either name with `git rev-parse` fail
  those cases. Not tested: "Tag is on main", a workflow line. Left: a tag
  ruleset for every tag, and failing a tag that is not a release version;
  neither tag name changes anything these steps read.

### S-036 · Low · The signature step's comment understates what a pull request can change

- **Where:** `.github/workflows/hygiene.yml`, the comment above "Commits
  and tags are signed with the project's key", and S-026's status
  (`9f7839a`, #40).
- **Problem:** both say a pull request runs its own copy of the step and
  of `signed.sh`, "so a change to either is reviewed as a change to the
  key". The job also runs the pull request's `test.sh`, `mutate.sh`,
  `object.sh` and awk programs first, and any of them can set the later
  step's environment or `PATH` (`$GITHUB_ENV`, `$GITHUB_PATH`), so it
  passes an unsigned commit.
- **Impact:** none beyond S-014's rule, that changes under `.github/` are
  reviewed like any other; a pull request can as well change the workflow.
  The comment only makes the guarantee read as narrower than it is.
- **Fix:** say that a pull request's result is as good as the review of
  everything it changes under `.github/`, in the comment and in S-026's
  status.
- **Verified:** by the reviewer and a fresh agent, by reading.
- **Release:** not blocking.
- **Status:** fixed in `e711e5a` (#42), in the step's comment and S-026's
  status.

### S-037 · Low · A publisher can make an intact open or heal hold n shards of up to 32 MiB per segment

- **Where:** `crates/neoblast/src/stream.rs`, `open_manifest` and
  `heal_segments`, which now rebuild every segment's n shards
  (`ecc91cb`, #44, S-002).
- **Problem:** before S-002, an intact open held only the k data shards,
  and a heal with nothing missing decoded nothing. Both now hold all n
  shards of a segment, plus the codec's buffers. The header allows k = 2,
  n = 128 and 64 MiB segments, so one segment's shards can be 128 × 32 MiB,
  about 4 GiB. Measured on an 8 MiB file sealed at 2-of-128 with 8 MiB
  segments (release builds, `/usr/bin/time -l`): an intact open went from
  20 MB to 0.9 to 1.1 GB, and an intact heal from 16 MB to 1.1 GB.
- **Impact:** a reader or a storage node healing such a file can run out of
  memory. The publisher already chooses the parameters, and the old code
  reached the same scale as soon as a shard was missing (a heal with one
  shard missing peaked at 1.3 GB at `805a5ed`), which anyone holding a
  store can arrange; S-002 removes the cheap intact case, it adds no new
  scale. No confidentiality or integrity is lost.
- **Fix:** document that memory grows with n × the shard length; then
  either refuse a header over a memory budget (a reader's policy, which
  needs a decision, since it refuses some v1 files), or check the rebuilt
  shards one at a time against the manifest, which keeps S-002's check
  without holding all n (a streaming `ErasureCode`).
- **Verified:** by the reviewer and a fresh agent, each on release builds of
  `805a5ed` and `0572592`.
- **Release:** not blocking.
- **Status:** fixed in `05b7838` (#54), as decision 0011 decides.
  Documented first in `3b93b8d` (#46): `spec/header.md` ("Check the
  codeword"), decision 0010's consequences and the README give the scaling
  and its bound. Checking shards one at a time cannot bound it, as the
  codec's work buffer has the same scale, so `seal`, `open` and `heal`
  refuse a file whose estimated working memory is over `--max-memory` MiB,
  1024 by default (`working_memory` and `within_budget` in
  `crates/neoblast/src/main.rs`). Unit tests pin the estimate for the
  decision's cases and the budget's rounding; `cli.rs` tests that each
  command passes at a file's estimate, and refuses one MiB below it and
  writes nothing. The library is left as it is. S-038 and S-039 are what
  the fifteenth review found the estimate leaves out.

### S-038 · Low · `open` and `heal` read the manifest before they check the memory budget

- **Where:** `crates/neoblast/src/main.rs`, `Command::Open` and
  `Command::Heal`: `read_manifest` and `Manifest::decode_owned` run before
  `within_budget` (`05b7838`, #54).
- **Problem:** the estimate counts the manifest, but the CLI has read and
  hashed it, up to `MAX_MANIFEST_LEN` (256 MiB), by the time it checks. A
  `--max-memory` below about 289 MiB does not bound that read.
- **Impact:** a publisher can seal a small file with a manifest of up to
  256 MiB (for example 64-byte segments at n = 128), and a healer run with
  `--max-memory 128` reads and hashes all of it, then refuses. It is
  bounded by `MAX_MANIFEST_LEN`, as before #54, and at the default budget
  it never matters.
- **Fix:** refuse from the 32-byte header `read_manifest` decodes first, or
  say that the budget applies once the manifest is read.
- **Verified:** by the reviewer, and by a fresh agent from `store.rs`'s
  `read_manifest`, which already refuses a manifest over the cap or of the
  wrong length before it reads it.
- **Release:** not blocking.
- **Status:** won't fix in code: that header is not yet checked against the
  link, and parameters come only from a verified header. Decision 0011 now
  says that a lower `--max-memory` refuses a file for its manifest only
  after reading it, in the PR after #55.

### S-039 · Low · `seal` held two copies of the manifest as it grew

- **Where:** `crates/neoblast/src/stream.rs`, `seal_segments`: the
  manifest's encoding grew by `extend_from_slice`, never reserved
  (predates the range; the estimate of `05b7838`, #54, counts it once).
- **Problem:** each time the vector grew it held its old and new buffers
  at once. For a manifest just over 128 MiB, the last growth held about
  128 MiB more than the estimate counts, and reserved 256 MiB.
- **Impact:** only the publisher's own `seal`, of a file over about 20 GiB
  at the defaults, could exceed a `--max-memory` it set; readers hold the
  manifest once (`decode_owned`). Allocators that grow a large block in
  place lower the cost.
- **Fix:** reserve the manifest's exact length once: `Params::header` has
  already held it to `MAX_MANIFEST_LEN`, so it is not a caller's length.
- **Verified:** by the reviewer, and by a fresh agent from `Vec`'s growth,
  which put the worst case at about 128 MiB, not the 256 MiB first
  claimed.
- **Release:** not blocking.
- **Status:** fixed in the PR after #55: `seal_segments` reserves
  `manifest_len` exactly, and `seal_sizes_the_manifest_once` checks that
  the manifest's capacity is its length; it fails without the reserve.
  The Fix above is not quite right: the header follows the caller's
  `payload_len`, so the reservation, at most `MAX_MANIFEST_LEN`, is sized
  from it. The comments are corrected, and the test no longer needs an
  exact capacity, in the PR after #62 (W-072, W-075).

### S-040 · Low · The spike's relays carry unlimited traffic for anyone while they run

- **Where:** `spike/p2p/libp2p/src/lib.rs`, `relay_config`
  (`max_circuit_bytes: u64::MAX`, 600-second circuits) and
  `spike/p2p/iroh-relay.toml` (no `[limits]`, access for everyone), run
  as `spike/p2p/SETUP.md` 1.5 says (`05a2ade`).
- **Problem:** anyone who finds the VPS, by scanning or from the relay's
  hostname in certificate-transparency logs, can push bulk traffic
  through either relay. libp2p-relay 0.22.0 still allows 16 circuits at
  once; iroh-relay 1.4.1 has no limit, and its per-client rate limit can
  be got round with more connections.
- **Impact:** the maintainer pays for the traffic and receives any abuse
  notices for it. Neither relay is an open proxy to other hosts. Someone
  holding all 16 libp2p circuits would make B's dial fail and be counted
  against libp2p, not as a harness error. No adversary in the threat
  model gains anything. The docs already said anyone can use the relays
  and to stop them between evenings, but not that the byte cap was
  removed.
- **Fix:** say so, and set a spending or bandwidth alert on the VPS's
  account. A finite `max_circuit_bytes`, such as 16 MiB, is far above an
  attempt's traffic, but it rebuilds a relay part-way through the runs; an
  `iroh-relay` rate limit could shift the timings measured. Neither is
  made during the runs.
- **Verified:** by the reviewer, and by a fresh agent from the libraries'
  source.
- **Release:** not blocking; the spike is not released.
- **Status:** fixed in the docs in the PR after #62 (README and
  SETUP section 6). The caps wait until the runs are finished, with W-078.

### S-041 · Low · The spike's setup opens every unprivileged port on the VPS and never checks what listens

- **Where:** `spike/p2p/SETUP.md` 1.1 (cloud firewall) and 1.2
  (`iptables`, saved), TCP and UDP 1024–65535 from anywhere (`05a2ade`,
  `7c04ca6`).
- **Problem:** the doc said only the relays and the spike listen there,
  with no step that checks it, and the range stayed open for the VM's
  life. Anything else listening on a high port, now or later, was open to
  the internet. Only the controls need the range, for B's random port.
- **Impact:** exposure of whatever else listens, on a VM used only for
  the spike. No adversary in the threat model gains anything.
- **Fix:** a step in 1.2 that lists what listens; the range is removed
  once both controls pass and added again only to run one again. The
  remaining decisive runs have B on the laptop, so nothing measured
  changes. The README's port table now lists the range.
- **Verified:** by the reviewer, and by a fresh agent, by reading. What
  actually listens on the VPS was not checked.
- **Release:** not blocking; the spike is not released.
- **Status:** fixed in the docs in the PR after #62.

### S-042 · Low · A compromised VPS could point the libp2p B at another relay and peer

- **Where:** `spike/p2p/run.sh`, B's dial: the address read from the
  mailbox goes to `spike-libp2p dial --to` with only a check that it is
  not empty, and `dial` takes its relay from that address, not from
  `LIBP2P_RELAY` (`05a2ade`). On A, the `seq` read from the mailbox is
  not checked. `iroh-relay` runs under `sudo` (SETUP 1.5), and the libp2p
  relay as the user that owns the mailbox.
- **Problem:** whoever controls the VPS (through a relay bug, say, as
  both relays face the internet) can send B to their own relay and peer,
  which then learns B's LAN addresses through identify, and can make
  attempts read `direct` falsely.
- **Impact:** no shell command runs on the home computers: the address
  and `seq` reach programs only as quoted arguments, A's requests are
  matched against fixed cases, and a log path cannot leave `logs/`.
  Whoever controls the VPS already sees every peer's public address.
  What it adds is LAN addresses and false records, an attack on the
  measurement's integrity.
- **Fix:** B refuses an address that does not begin with
  `$LIBP2P_RELAY/p2p-circuit/p2p/`, recorded as a `mailbox` error; A
  refuses a `seq` outside `[A-Za-z0-9._-]`; `iroh-relay` runs with
  `cap_net_bind_service` instead of `sudo`, and both relays run as a user
  without `sudo`. The checks change `run.sh` part-way through the runs:
  one that refused a genuine address would turn every libp2p attempt into
  a harness error.
- **Verified:** by the reviewer, and by a fresh agent, by reading.
- **Release:** not blocking; the spike is not released.
- **Status:** open. Waits until the runs are finished, with W-078.

### S-043 · Low · Decision 0012's merge pushed whatever the branch held at fetch time

- **Where:** `decisions/0012-merge-by-fast-forward.md` and
  `CONTRIBUTING.md` (`e30806d`): `git fetch origin <branch>`, then
  `git push origin FETCH_HEAD:main` through the admin bypass, which skips
  `protect-main`'s required checks.
- **Problem:** a project-signed commit pushed to the branch after CI was
  seen green would land without tests, clippy or `deny`, S-023's class.
  The decision kept the rule in prose; the commands that checked it
  (`plans/completed/v0.0.2.md`) were not carried over.
- **Impact:** only someone holding the project's signing key and write
  access can push such a commit, and `hygiene-required` still checks it.
  It is an accident to prevent, not an attack.
- **Fix:** the decision's commands, joined by `&&` so that any failed
  check stops them, fetch `main` and the branch, name the fetched commit,
  wait for the checks, compare the pull request's head with it
  afterwards, count the commits GitHub reports as verified against the
  commits to land, and push that commit. Checked with `bash -n` and
  `zsh -n`, and the verification count with a stand-in `gh` that reports
  one commit unverified or fails: both stop before the push.
- **Verified:** by the reviewer, and by a fresh agent, by reading.
- **Release:** not blocking.
- **Status:** fixed in the PR after #62.
