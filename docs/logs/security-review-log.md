# Security Review Log

<!-- baseline --> **Next review diffs from:** `7c04ca6c76057ad94f5e9cf2da854d1bae0dcaa7` (`main`, recorded 2026-12-08)

A running record of branch security reviews. Each entry records the exact commit range
reviewed; the baseline marker line above is the machine-owned frontier the next
incremental review starts from. Newest entry first. Code reviews are logged separately
in `code-review-log.md`.

**Starting point:** no security review has been logged here yet. The baseline is
`main`'s first commit, so the first `/security-review-since` covers the full history,
including that first commit (the review-since skill's step 3 explains how). Review it
against `spec/threat-model.md` and `spec/scenarios.md`.

**How to run the next review:** `/security-review-since` (or `/review-since
security`). The skill files (`.claude/skills/review-since/SKILL.md` and its alias)
are the sole definition of the mechanics — this header does not restate them. A
hand-run review must follow the same protocol steps, pinning the tip before reviewing
and doing both halves of the bookkeeping: prepend the entry AND move the baseline
marker line; a frontier-moving entry's Base must equal the previous one's Tip unless
the entry explains why not.

## Entries

### 2026-12-08 · `6c2e947..7c04ca6` (#56 to #62)

| | Commit | Date | Subject |
| --- | --- | --- | --- |
| Base | `6c2e947cce83e038f34ec697d10eec8c2b2ca9b7` | 2026-11-09T18:00:20Z | chore: bump ctutils to 0.4.8 and rustix to 1.1.6 (#55) |
| Tip | `7c04ca6c76057ad94f5e9cf2da854d1bae0dcaa7` | 2026-11-11T21:43:56Z | docs: open the VPS's unprivileged ports for the controls |

- **Scope:** 8 commits (`git rev-list --count 6c2e947..7c04ca6`) and 38
  files, +9798/−58 (`git diff --shortstat 6c2e947 7c04ca6`): the
  fifteenth reviews' fixes and logs, decision 0012 (S-007), the
  libp2p-or-iroh spike's plan, notes and rule 12 answer, its programs,
  harness and summary, and its setup. Of them, 3 files, +137/−29, under
  `crates/`, 20 files, +8760, under `spike/` (5860 of them its
  `Cargo.lock`), and none under `.github/` (the same command with
  `-- crates`, `-- spike` and `-- .github`). Base equals the previous
  entry's Tip. Only the committed range is covered.
- **Method:** a fresh agent reviewed the range diff and the tip: S-039's
  fix and the CLI's budget, decision 0012 against S-007 and S-023, and
  for the spike what anyone reaching the relays, the open ports or the
  mailbox can do to the home computers and the VPS, what the records and
  committed files can leak, and its supply chain. A second fresh agent
  tried to refute each finding, from the files and from libp2p-relay
  0.22.0's and iroh-relay 1.4.1's source.
- **Findings:** 4, all low, none blocking; none gives an adversary in the
  threat model anything. S-040: the spike's relays carry unlimited
  traffic for anyone while they run. S-041: the setup opens TCP and UDP
  1024–65535 on the VPS and never checks what listens. S-042: a
  compromised VPS could point the libp2p B at another relay and peer, and
  learn its LAN addresses; no command runs on the home computers. S-043:
  decision 0012's merge pushed whatever the branch held at fetch time,
  not the commit CI passed.
- **Informational:** the libp2p relay's protocol string and the relay's
  certificate tie the VPS's address to the project for whoever probes
  it; the plan already accepts that the hostname is public. Decision 0012
  closes S-007 by rule, not by a setting; one more guard to look at is a
  required approval in `protect-main`, which a sole maintainer cannot
  give, so the button would need the bypass too.
- **Checked, no finding:**
  - S-039's fix reserves the manifest once, held to `MAX_MANIFEST_LEN`;
    the comment that it is not sized from the caller's length is wrong,
    which W-072 corrects. `open` and `heal` still estimate only from a
    manifest verified against the link.
  - `run.sh`: A matches requests against fixed cases, values reach
    programs only as quoted arguments, Python runs with `-I` and takes
    its values through argv, `box_put` sends content on stdin, and a log
    path cannot leave `logs/`.
  - The programs: iroh's echo reads at most 64 bytes, A lives about 2.5
    minutes, the libp2p relay's key is created 0600 outside the
    repository, and TLS checks stay on outside tests.
  - Records hold no times, addresses, identities or hostnames;
    `.gitignore` covers the logs, `relays.env` and the build.
  - The spike is outside the workspace and `publish = false`, its lock
    file uses only crates.io, libp2p and iroh are pinned exactly, and the
    root `Cargo.lock` is unchanged.
  - The 8 commits are the project's, in UTC, signed off once and signed
    with the project's key.
  - Privacy: no names, addresses, paths or session links in the range's
    text or commit messages; the addresses in the docs are documentation
    or loopback addresses.
- **Outcome:** no blocker. S-040 and S-041 are fixed in the spike's docs
  and S-043 in decision 0012, in the PR after #62, which logs this
  review. S-040's caps and S-042's checks would change the spike part-way
  through its runs, parked on 2026-12-08, so they wait until the runs are
  finished, with W-078.
- **Carried-over items:** S-007 fixed by decision 0012 (`e30806d`), as
  its status says; S-008 open until the GitHub-side copies are removed;
  S-027 handled privately and open, not re-checked here, as its details
  are kept out of the repository; S-038 won't fix, unchanged; S-039 fixed
  in `e90272e`, its Fix text corrected by W-072.

### 2026-11-09 · `05bbd95..6c2e947` (#52 to #55)

| | Commit | Date | Subject |
| --- | --- | --- | --- |
| Base | `05bbd95e1238de51c81808a6ffc2f7ce0ea14870` | 2026-11-08T20:46:31Z | fuzz: 24 h campaign on 3b93b8d; all five targets clean (#51) |
| Tip | `6c2e947cce83e038f34ec697d10eec8c2b2ca9b7` | 2026-11-09T18:00:20Z | chore: bump ctutils to 0.4.8 and rustix to 1.1.6 (#55) |

- **Scope:** 4 commits (`git rev-list --count 05bbd95..6c2e947`) and 17
  files, +605/−84 (`git diff --shortstat 05bbd95 6c2e947`): the commit
  `v0.0.3` tags (#52), the plan's close (#53), the CLI's memory budget for
  S-037 (#54), and ctutils 0.4.8 and rustix 1.1.6 in the three lock files
  (#55). Of them, 2 files, +309/−13, under `crates/`, and none under
  `.github/`. Base equals the previous entry's Tip. Only the committed
  range is covered.
- **Method:** a fresh agent reviewed the range diff and the tip: it checked
  the estimate against `reed-solomon-simd` 3.1.0's high-rate encoder and
  decoder and each phase of seal, open and heal, the order of the check and
  what it protects, the link-reading refactor, both bumps' sources and
  lock files, the release commit and tag, and the new rule in
  `RELEASING.md`. A second fresh agent tried to refute each finding.
- **Findings:** 2, both low, none blocking. S-038: `open` and `heal` read
  the manifest, at most 256 MiB, before they check the budget. S-039:
  `seal` grew the manifest by doubling, holding two copies at once, up to
  about 128 MiB more than the estimate counts (the reviewer said 256 MiB;
  the verifier corrected it).
- **Informational:** `RELEASING.md` did not say what to do when the day
  passes after the release commit merges but before the tag. Nothing
  unreviewed can be released that way, only a CHANGELOG date a day early;
  `RELEASING.md` now says so, in the PR after #55.
- **Checked, no finding:**
  - S-037's fix: the estimate's codec term is the high-rate decoder's
    work size, which bounds the encoder's; every phase's shards stay
    within two sets of n plus that; the first segment's shards are the
    largest; nothing overflows or panics; each command checks before it
    writes; `open` and `heal` check the header verified against the link.
  - The link-reading refactor keeps the line in a pre-sized, wiped buffer,
    and no error or `Debug` output carries link bytes.
  - ctutils 0.4.8 and rustix 1.1.6 change nothing the crates call; the
    three lock files agree; `cargo deny check` passes.
  - The release commit changes only `docs/logs/`, `plans/` and
    `CHANGELOG.md`, with one parent, the previous Tip; `v0.0.3` is a
    signed tag of it, by the project, in UTC, on the day `CHANGELOG.md`
    gives.
  - The 4 commits are the project's, in UTC, signed off once and signed
    with the project's key.
  - Privacy: no names, addresses, paths or session links in the range's
    text or commit messages.
  - No open finding of medium severity or higher is described in public:
    S-027 appears only by ID, severity, open status and the release rule.
- **Outcome:** no blocker. S-039 is fixed in the PR after #55, which logs
  this review; S-038 won't be fixed in code, as refusing before the
  manifest is checked would take parameters from an unverified header, and
  decision 0011 now says when the check runs.
- **Carried-over items:** S-007 open, with every merge a fast-forward;
  S-008 open until the GitHub-side copies are removed; S-027 handled
  privately and open; S-037 fixed in `05b7838` (#54), which its status
  called "the PR after #53".

### 2026-11-08 · `281bd1a..05bbd95` (#50 and #51)

| | Commit | Date | Subject |
| --- | --- | --- | --- |
| Base | `281bd1a6b7d9513a635a9af14bbccd9ebc465df8` | 2026-11-07T04:34:56Z | docs: decision 0011, a memory budget for the CLI (S-037) (#49) |
| Tip | `05bbd95e1238de51c81808a6ffc2f7ce0ea14870` | 2026-11-08T20:46:31Z | fuzz: 24 h campaign on 3b93b8d; all five targets clean (#51) |

- **Scope:** 2 commits (`git rev-list --count 281bd1a..05bbd95`) and 17
  files, +555/−39 (`git diff --shortstat 281bd1a 05bbd95`): the
  thirteenth reviews' logs and fixes (#50), and the v0.0.3 campaign's
  records with the README's status line (#51). Of them, 10 files, +270,
  under `fuzz/`, all records, and none under `crates/` or `.github/` (the
  same command with `-- fuzz`, `-- crates` and `-- .github`). Base equals
  the previous entry's Tip. Only the committed range is covered. This is
  step 5 of `plans/todo/v0.0.3.md`, logged in the commit `v0.0.3` tags.
- **Method:** a fresh agent reviewed the range diff and the tip: it
  recomputed each target's `code_id` with `campaign.sh`'s recipe at
  `3b93b8d` and at the Tip, checked each record against what `record()`
  writes, ran `fuzz/campaign.sh summary`, compared the records' compiler
  with CI's pin, recomputed decision 0011's figures, and read the open
  S-series items' release lines.
- **Findings:** none.
- **Corrections to the entry below:** it says it ran during the v0.0.3
  campaign; the campaign ended on 2026-11-07 at 19:13 UTC, and that
  review ran on 2026-11-08 (the code review's W-064).
- **Not tracked:**
  - `code_id` leaves out the compiler: `summary` warns on mixed
    compilers, and every record here has the one CI pins.
  - The stopped 58 s start is counted: the script counts stopped runs on
    purpose, it ends before the 24 h runs begin, and each of those is
    clean for at least 86,400 s on its own.
  - The README's quick-start still writes into a link file that exists:
    the code review's W-066.
- **Checked, no finding:**
  - The release ships the fuzzed code: nothing under `crates/`, the
    Cargo files, `fuzz/Cargo.*`, the fuzz targets, `rust-toolchain.toml`,
    `deny.toml` or `.github/` changed since `3b93b8d`, and every
    `code_id` matches its records at both ends.
  - The records are what `record()` writes: start plus run time is the
    end, executions match the rate, no new artifacts; the compiler is
    `nightly-2026-10-14`'s and `cargo-fuzz` is 0.13.2, as CI pins; they
    name no host, user or path.
  - Decision 0011's rate, manifest and size figures (W-056, W-057, W-059)
    recompute; the README's `umask` note (W-061) is right.
  - The 2 commits are the project's, in UTC, signed off once and signed
    with the project's key.
  - Privacy: no names, addresses, paths or session links in the range's
    text, records or commit messages.
  - No open finding of medium severity or higher is described in public:
    S-027 appears only by ID, severity, open status and the release rule.
  - The open items' release lines: S-007 asks for the merge method to be
    decided before tagging, and every merge is a fast-forward; S-008's
    line is met by v0.0.1's corrected tag; S-037 does not block.
- **Outcome:** no blocker.
- **Carried-over items:** S-007 open, with every merge a fast-forward;
  S-008 open until the GitHub-side copies are removed; S-027 handled
  privately and open; the maintainer has checked that it is not shipped in
  v0.0.3, so it does not block the release and needs no advisory; S-037
  open, its code after v0.0.3.

### 2026-11-08 · `0572592..281bd1a` (#46 and #49)

| | Commit | Date | Subject |
| --- | --- | --- | --- |
| Base | `0572592f6469c003a8ba9f7c14ca9fd0ef910a42` | 2026-11-03T13:50:05Z | chore: bump to 0.0.3; plan the release (#45) |
| Tip | `281bd1a6b7d9513a635a9af14bbccd9ebc465df8` | 2026-11-07T04:34:56Z | docs: decision 0011, a memory budget for the CLI (S-037) (#49) |

- **Scope:** 2 commits (`git rev-list --count 0572592..281bd1a`) and 15
  files, +481/−37 (`git diff --shortstat 0572592 281bd1a`): the twelfth
  reviews' fixes and logs (#46), and decision 0011 (#49). Of them, 3
  files, +35/−21, under `crates/` and none under `.github/` (the same
  command with `-- crates` and `-- .github`). Base equals the previous
  entry's Tip. Only the committed range is covered. Run during the v0.0.3
  campaign (`plans/todo/v0.0.3.md`, step 3), so that step 5 reviews only
  what follows.
- **Method:** a fresh agent reviewed the range diff on a scratch copy: it
  tried to make `heal` store a shard the manifest does not list now that
  W-054 skips the second hash, with three mutants of the filter and of
  `first_mismatch`; truncated before `open`'s check; read the stdin link
  path for a way past W-050's terminal check and for link material in
  errors; and checked the docs' claims. A second fresh agent checked each
  claim.
- **Findings:** none new. The one low point, that the README's `umask`
  does not protect a link file that already exists, is the code review's
  W-061, tracked in the code log.
- **Not tracked:**
  - Two wording points in decision 0011 ("up to k = 2", and a "Good" that
    claims more than its estimate): the code review's W-062 and W-063.
  - `cat | neoblast open` at a terminal passes W-050's check: the user has
    chosen to type into a pipe, and the terminal echoes either way.
- **Checked, no finding:**
  - With no mismatch, every index `heal` stores was hashed by
    `first_mismatch` against the manifest; a missing hash is a mismatch;
    nothing is read from the store after it is verified. Each mutant
    fails the S-011, S-019 or W-024 tests.
  - `open` checks all n shards before it truncates to k, decrypts or
    writes; a mutant that truncates first fails every open.
  - Every `link_or_stdin` and `CapError` message is fixed text; `</dev/tty`
    is refused.
  - The README's, the spec's and decision 0011's figures (2.6 MB at the
    defaults, cases A to E, 557 MiB) recompute.
  - The 2 commits are the project's, in UTC, signed off once and signed
    with the project's key; `cargo test --all` (106 passed) at the Tip.
  - Privacy: no names, addresses, paths or session links in the range's
    text or its commit messages.
  - No open finding of medium severity or higher is described in public:
    S-027 appears only by ID, severity, open status and the release rule.
- **Outcome:** no blocker, nothing that changes `code_id`.
- **Carried-over items:** S-007 open, with every merge a fast-forward;
  S-008 open until the GitHub-side copies are removed; S-027 handled
  privately and open, and the maintainer is checking that it is not
  shipped in v0.0.3, which the release waits for; S-037 open, documented
  in `3b93b8d` (#46) and decided in `281bd1a` (#49, decision 0011), its
  code waiting until after v0.0.3. The twelfth entry's "the PR after #45"
  is `3b93b8d` (#46).

### 2026-11-03 · `805a5ed..0572592` (#42 to #45)

| | Commit | Date | Subject |
| --- | --- | --- | --- |
| Base | `805a5ed727555de816d98a76b8711e7be0f9e6b9` | 2026-11-02T15:31:42Z | fix: neoblast-crypto requires ctutils 0.4.4 or later (S-024) (#41) |
| Tip | `0572592f6469c003a8ba9f7c14ca9fd0ef910a42` | 2026-11-03T13:50:05Z | chore: bump to 0.0.3; plan the release (#45) |

- **Scope:** 5 commits (`git rev-list --count 805a5ed..0572592`) and 30
  files, +1275/−158 (`git diff --shortstat 805a5ed 0572592`): the
  eleventh reviews' fixes (#42); S-003 and W-049 (#43); S-002 (#44); and
  the 0.0.3 bump with the release plan (#45). Of them, 6 files, +189/−39,
  under `.github/` and 7 files, +422/−73, under `crates/` (the same
  command with `-- .github` and `-- crates`). Base equals the previous
  entry's Tip. Only the committed range is covered. This is step 2 of
  `plans/todo/v0.0.3.md`.
- **Method:** a fresh agent reviewed the range diff on a scratch clone: it
  tried to make the signature and release steps read another signers file
  (tags and branches named `origin/main`, `refs/remotes/origin/main` and
  main's own hash, a symlink), built every control byte before `.mailmap`
  with `git mktree`, mutated `first_mismatch`, read the stdin link path,
  and measured `open` and `heal` at both ends of the range on release
  builds. A second fresh agent reproduced the finding's measurements and
  checked its severity.
- **Findings:** 1, low, in
  [`plans/todo/security-review-s-series.md`](../../plans/todo/security-review-s-series.md):
  - **S-037 (Low):** a publisher can make an intact open or heal hold n
    shards of up to 32 MiB per segment, about 4 GiB, as S-002's check
    rebuilds every segment; the old code reached the same scale whenever
    a shard was missing (#44).
- **Not tracked:**
  - On Windows, a console keeps a link pasted at it in its input history,
    as the terminal's echo already noted under S-003; W-050 now refuses a
    terminal on stdin.
  - A link file in UTF-16 or with a byte-order mark is refused cleanly: a
    usability point, not a security one.
  - A backslash, a quote or a leading space before `.mailmap` passes
    `tree.awk`; nothing reads such a name as `.mailmap`, and Git for
    Windows refuses the first two in paths.
  - The code review's W-050 (a terminal on stdin) and W-051 (a link file
    others may read) touch S-003; they are tracked in the code log.
- **Checked, no finding:**
  - `first_k_verified` and `verify_all` hold at most k shards, so
    `regenerate` decodes from exactly k, which fix the codeword; every
    shard not held is hashed; nothing out of range can make a missing
    hash compare equal; `open` checks before it decrypts or writes, and
    the CLI leaves no output file. A hostile store cannot make an honest
    file fail the check, nor two sets of k shards open different content.
    A mutant of `first_mismatch` fails the S-002 test.
  - The stdin link is bounded, never reallocated, wiped on error, and no
    error message holds input; `decode_mut` cannot reach its panic.
  - `main-signers.sh` and "Tag is on main" read only
    `refs/remotes/origin/main`; a symlinked `allowed_signers` fails
    closed; every control byte before `.mailmap` fails `tree.awk`;
    `test.sh` passes 271 cases.
  - The 5 commits are the project's, in UTC, signed off once and signed
    with the project's key; `cargo test --all` (106 passed) at the Tip.
  - Nothing under `.github/`, `docs/`, `plans/`, `spec/`, `fuzz/` or
    `bench/` is in the published crates (`cargo package --list`); the
    workflows' triggers, permissions, environment and pins are unchanged.
  - Privacy: no names, addresses, paths or session links in the range's
    text or its commit messages.
  - No open finding of medium severity or higher is described in public:
    S-027 appears only by ID, severity and the release rule.
- **Outcome:** no blocker. S-037 is documented in the PR after #45, and
  its code change waits until after v0.0.3.
- **Carried-over items:** S-002 fixed in `ecc91cb` (#44); S-003 fixed in
  `ef16ebb` (#43); S-007 open, with every merge a fast-forward; S-008 open
  until the GitHub-side copies are removed; S-027 handled privately and
  open, and the maintainer is checking that it is not shipped in v0.0.3,
  which the release waits for; S-035 and S-036 fixed in `e711e5a` (#42). Their statuses had
  "the PR after" #41, #42 and #43.

### 2026-11-02 · `8c34bca..805a5ed` (#37 to #41)

| | Commit | Date | Subject |
| --- | --- | --- | --- |
| Base | `8c34bcaf796de268b55a3d7ed7b46821c8959af8` | 2026-10-28T18:14:43Z | fix: S-030 and S-031; log the security review of #32 and #33 (#36) |
| Tip | `805a5ed727555de816d98a76b8711e7be0f9e6b9` | 2026-11-02T15:31:42Z | fix: neoblast-crypto requires ctutils 0.4.4 or later (S-024) (#41) |

- **Scope:** 8 commits (`git rev-list --count 8c34bca..805a5ed`) and 33
  files, +1346/−217 (`git diff --shortstat 8c34bca 805a5ed`): the v0.0.2
  release (#37); the plan's close-out, the action bumps, S-034, W-038 to
  W-043 and W-028 to W-030 (#38); W-034 (#39); S-026 and S-029 (#40); and
  S-024 (#41). Of them, 15 files, +597/−103, under `.github/` and 5 files,
  +220/−54, under `crates/` (the same command with `-- .github` and
  `-- crates`). Base equals the previous entry's Tip. Only the committed
  range is covered: the code log's entry for the same range was
  uncommitted when it ran.
- **Method:** a fresh agent read `.github/` and tried to get commits and
  tags past `signed.sh` and the release steps on local clones (other
  namespaces and principals, signatures over other bytes, a
  `gpgsig-sha256` header, a second signature, refs that shadow others);
  another read `crates/`, the lock files and the public text, ran the
  tests, clippy and `cargo deny`, and read the tag, the release, the
  crates.io records, the range's commits and #37 to #41 through GitHub's
  and crates.io's APIs. A third fresh agent tried to refute each finding,
  and lowered the first from the reviewer's medium to low.
- **Findings:** 2, both low, in
  [`plans/todo/security-review-s-series.md`](../../plans/todo/security-review-s-series.md):
  - **S-035 (Low):** a tag named `origin/main` stands in for `main` in
    the signature and release steps, as git resolves tags first (#40,
    and the release workflow before the range).
  - **S-036 (Low):** the signature step's comment understates what a
    pull request can change (#40).
- **Not tracked:**
  - `heal_segments` no longer checks that `regenerate` returned n shards:
    `regenerate` now guarantees it, and only a codec bug could break it,
    which would be reported as a mismatch.
  - The code review's W-044 (a control byte written as a letter escape
    before a dot-name) and W-045 (the choice of allowed-signers file has
    no test) touch S-031's and S-026's checks; they are tracked there.
- **Checked, no finding:**
  - `signed.sh` refuses another namespace or principal, a signature over
    other bytes, a `gpgsig-sha256` header and a second signature;
    OpenPGP and X.509 go to `false`; `object.sh` refuses a `mergetag` and
    a second `gpgsig` first. The range from `f2380e7` covers merges, and
    a commit reachable only from a tag is checked on the tag's push.
  - `ssh-signature.awk`'s positions for S-034 match SSHSIG's layout.
  - The changed `neoblast-erasure` and `store.rs` paths: no new panic,
    unchecked index or allocation from input; a hostile store or manifest
    cannot reach `Codec`; `after_full_sync` behaves as `full_sync` did.
    `cargo test --all` (103 passed), clippy and `cargo deny` pass.
  - The lock files keep `ctutils` 0.4.5 and add only `neoblast-crypto`'s
    edge. #34 and #35 are closed unmerged; `35a6193` makes their two bumps
    as a project commit, at the SHAs of the upstream tags.
  - `v0.0.2` is annotated, signed with the project's key and verified on
    GitHub, on `083edfe`, which meets the release gate; the release and
    all four crates are the project's, published from that commit by
    trusted publishing.
  - The 8 commits are the project's, in UTC, signed off once, signed with
    the project's key and verified on GitHub; #37 to #41 were opened and
    merged by the project, with no reviews or comments.
  - Privacy: no names, addresses, paths or session links in the range's
    text, its commit messages or #37 to #41.
  - No open finding of medium severity or higher is described in public:
    S-027 appears only by ID, severity and the release rule.
- **Outcome:** no blocker. S-035 and S-036 change only `.github/` and the
  worklist.
- **Carried-over items:** S-002 open; S-003 open; S-007 open, with every
  merge a fast-forward; S-008 open until the GitHub-side copies are
  removed; S-024 fixed in `805a5ed` (#41); S-026 and S-029 fixed in
  `9f7839a` (#40), the signature step passing on its CI and on #41's;
  S-027 handled privately and open, not shipped in the release; S-033
  fixed in `083edfe` (#37), the commit `v0.0.2` tags; S-034 fixed in
  `1f30277` (#38). Their statuses had "the PR after" #37, #39 and #40.

### 2026-10-28 · `ee97e24..8c34bca` (#36)

| | Commit | Date | Subject |
| --- | --- | --- | --- |
| Base | `ee97e249c20aee06f44a6ebb0da54734d7ed0fff` | 2026-10-28T05:06:18Z | fix: the code review of #32; log it (#33) |
| Tip | `8c34bcaf796de268b55a3d7ed7b46821c8959af8` | 2026-10-28T18:14:43Z | fix: S-030 and S-031; log the security review of #32 and #33 (#36) |

- **Scope:** 1 commit (`git rev-list --count ee97e24..8c34bca`) and 13
  files, +391/−60 (`git diff --shortstat ee97e24 8c34bca`): S-030's and
  S-031's fixes, `SECURITY.md`, the review skill and the security log of
  #32 and #33, of which 8 files, +205/−41, under `.github/` (the same
  command with `-- .github`) and none under `crates/`. Base equals the
  previous entry's Tip. Only the committed range is covered: the code
  log's entry for `c618dea..8c34bca` was uncommitted when it ran.
- **Method:** a fresh agent read `.github/` and tried bypasses with objects
  git makes (`git mktree`, certificates and other key types, rebuilt
  signatures, names a file system might fold), and probed APFS for code
  points it folds or ignores; another read the docs, the commit, #36 and
  its timeline, and #34 and #35, through GitHub's API. A third fresh agent
  tried to refute each finding.
- **Findings:** 2, both low, in
  [`plans/todo/security-review-s-series.md`](../../plans/todo/security-review-s-series.md):
  - **S-033 (Low):** a rename gets past the release gate's file check, as
    `git diff --name-only` lists only its new path (#36).
  - **S-034 (Low):** two bytes of a signature's fixed layout are not
    checked, though `ssh-signature.awk` says only a few bits are free
    (#36).
- **Not tracked:**
  - A top-level `.maılmap`, with a dotless i, passes `tree.awk`: APFS folds
    no code point to a letter of `.mailmap` and ignores none in it, and a
    non-bare repository reads `.mailmap` from the work tree only; whether
    NTFS's case table maps U+0131 to `I` is unknown and believed not.
    Refusing a top-level dot-name with a byte outside ASCII would cost
    nothing; left as hardening a later review may weigh, not tracked.
  - `8c34bca`'s message has `Open: …` right above `Signed-off-by`, so git
    reads it as a trailer: it names no one, and the sign-off still counts.
  - A commit reachable only from a tag: the hygiene job runs on tag pushes
    too, and the Release workflow refuses a tag whose commit is not on
    `main`. It does not wait for the hygiene job, so row 8 now says to
    approve it only once that job has passed on the tag's push.
  - S-006's fix still said "a private draft advisory"; it now matches
    `SECURITY.md`.
- **Checked, no finding:**
  - Certificates, ECDSA, `sk-` and RSA keys, text in the reserved field, any
    other length, an empty or unended block, a second `gpgsig` and a header
    inside one all fail; no free byte makes another valid OpenSSH parse.
  - `tree.awk` refuses `.mailmap`, `.MAILMAP`, one with U+200C inside and
    `.mailmap.`; git on macOS applies a work-tree `.MAILMAP`, so the case
    folding is needed; a mailmap from config cannot be pushed; a gitlink
    named `.mailmap` is refused by name.
  - "No mailmap" fails closed, covers merges, takes `HEAD_SHA` through the
    environment and lists the top level; a tag name cannot inject a
    workflow command or an `awk -v` escape.
  - The 26 commits since `5393f67` and `v0.0.1` pass every check.
  - `SECURITY.md`'s section for outside reporters is unchanged, and no
    other document still promises a draft advisory.
  - `8c34bca` is the project's, in UTC, signed off and signed with the
    project's key; GitHub shows it verified, and its push to `main` passed
    `protect-main` with no bypass. #36 was opened and merged as the
    project, with no comments or reviews.
  - #34 and #35 are Dependabot's, open and unmerged; the range uses neither
    bump.
  - Privacy: no names, addresses, paths or session links in the range's
    text, its commit message or #36.
  - No open finding of medium severity or higher is described in public:
    S-027 appears only by ID, severity and the release rule.
- **Outcome:** no blocker. S-033 is fixed in the commit `v0.0.2` tags,
  which states the gate's check with `--no-renames`; S-034 changes
  `.github/` and waits until after v0.0.2, with W-038.
- **Carried-over items:** S-002 open; S-003 open; S-007 open, with every
  merge a fast-forward; S-008 open until the GitHub-side copies are
  removed; S-024 open, its `Cargo.toml` minimum after v0.0.2; S-026 open;
  S-027 handled privately and open, not shipped in the release, so it
  does not block v0.0.2 and needs no advisory (`SECURITY.md`), where the
  previous entry had it fixed before the tag;
  S-029 open until S-026's check runs in CI; S-030 and S-031 fixed in
  `8c34bca` (#36), which their statuses had as "the PR after #33"; S-032
  fixed in `8c34bca`, its check corrected by S-033.

### 2026-10-28 · `f2380e7..ee97e24` (#32 and #33)

| | Commit | Date | Subject |
| --- | --- | --- | --- |
| Base | `f2380e7ff4ac4708d9dc8599915feb49397b4c98` | 2026-10-26T20:00:22Z | ci: pin dtolnay/rust-toolchain to 683b588 (#31) |
| Tip | `ee97e249c20aee06f44a6ebb0da54734d7ed0fff` | 2026-10-28T05:06:18Z | fix: the code review of #32; log it (#33) |

- **Scope:** 2 commits (`git rev-list --count f2380e7..ee97e24`) and 12
  files, +521/−48 (`git diff --shortstat f2380e7 ee97e24`): the eighth
  reviews' logs and fixes (#32) and the fixes from the code review of #32
  (#33), of which 6 files, +98/−27, under `.github/` (the same command
  with `-- .github`) and none under `crates/`. Base equals the previous
  entry's Tip. Only the committed range is covered.
- **Method:** a fresh agent read `.github/` and how both workflows call
  `object.sh`, compared `message.awk` with `git interpret-trailers --parse`
  on 16,000 random messages, made commits and tags with git in a throwaway
  repository, and ran `test.sh` under mawk, gawk, busybox and macOS awk and
  `mutate.sh`; another read the docs, both commits and #32's and #33's pull
  requests and timelines through GitHub's API. A third fresh agent tried to
  refute each finding.
- **Findings:** 3, all low, in
  [`plans/todo/security-review-s-series.md`](../../plans/todo/security-review-s-series.md):
  - **S-030 (Low):** a signature made with an SSH certificate carries a
    name, and the checks pass it (predates the range).
  - **S-031 (Low):** a committed `.mailmap` would show another name on
    every project commit, and no step refuses one (predates the range).
  - **S-032 (Low):** the release gate's rule for the tagged commit is
    stated as a result, not a check (#32, #33).
- **Not tracked:**
  - A pull request runs its own copy of the checks and workflows, so one
    that weakens a check passes its own run: no change inside the
    repository can close that, and every `.github/` change is reviewed as
    the check itself and applied by hand.
  - `Co-authored-by` with a no-break space before the colon is no trailer
    to git and passes; whether GitHub counts it is unknown, and it is no
    more than a name in prose, which is not checked by design.
  - S-029's status named `c618dea` as the first commit after the three
    with the unknown key; it is `f2380e7` (#31), and the line is
    corrected.
- **Checked, no finding:**
  - No message passed `object.sh message` while git read a `-by:` trailer
    naming anyone else, among the 16,000; the fold rule's blanks are git's
    (space, tab, CR; not `\v` or `\f`); every CR case also fails
    `commit-object.awk` first.
  - `tag-object.awk` compares the name as a string under every awk;
    `HEAD_SHA` and the tag's ref reach the steps only through quoted
    environment variables, and a ref name cannot hold a control byte,
    space or `:`.
  - `object.sh` sets `LC_ALL=C` for every `tr` and `awk`; `test.sh` and
    `mutate.sh` touch only `mktemp -d` directories with a cleared git
    environment.
  - `test.sh`: 127 cases under each of mawk, gawk, busybox and macOS awk,
    none wrong; `mutate.sh`: 60 mutants under mawk, none survived.
  - Both commits are the project's, in UTC, signed off and signed with the
    project's key; GitHub shows both verified, and both pushes to `main`
    passed `protect-main` with no bypass.
  - #32 and #33 were opened and merged as the project, with no comments or
    reviews, and every timeline actor is the project's account.
  - Privacy: no names, addresses, paths or session links in the range's
    text, its commit messages or the two pull requests.
  - No open finding of medium severity or higher is described in public:
    S-027 appears only by ID, severity and the release rule.
- **Outcome:** no blocker. S-030 and S-031 are fixed in the PR after #33,
  applied by hand, and the same PR restates the gate for S-032. `SECURITY.md`
  said a private finding's details go into a draft advisory, and S-027's
  are in none: the maintainer keeps them out of the repository, and the PR
  after #33 says so in `SECURITY.md`. With no advisory to publish with the
  release, S-027 is fixed before the tag.
- **Carried-over items:** S-002 open; S-003 open; S-007 open, with every
  merge a fast-forward; S-008 open until the GitHub-side copies are
  removed; S-024 open, its `Cargo.toml` minimum after v0.0.2; S-026 open;
  S-027 handled privately, not yet fixed; S-028 fixed in `c618dea` (#32)
  and completed in `ee97e24` (#33, W-035), so `c618dea` is not tagged
  (W-037); S-029 open until S-026's check runs in CI, the key not added to
  the project's account.

### 2026-10-27 · `118f710..f2380e7` (#28, #30 and #31)

| | Commit | Date | Subject |
| --- | --- | --- | --- |
| Base | `118f710bb1944b9c3817c10e8eae3b4274948bec` | 2026-10-25T06:08:20Z | fix: review findings from #23, #25 and #26 outside code_id; log the sixth reviews (#27) |
| Tip | `f2380e7ff4ac4708d9dc8599915feb49397b4c98` | 2026-10-26T20:00:22Z | ci: pin dtolnay/rust-toolchain to 683b588 (#31) |

- **Scope:** 5 commits (`git rev-list --count 118f710..f2380e7`) and 27
  files, +1077/−65 (`git diff --shortstat 118f710 f2380e7`): #28's ten
  campaign records and CHANGELOG date, #30's three commits (the seventh
  reviews' logs, `.github/checks/` with its tests, S-025's fix) and #31's
  action pin, of which 10 files, +567/−55, under `.github/` (the same
  command with `-- .github`) and none under `crates/`. Base equals the
  previous entry's Tip. Only the committed range is covered. The last part
  of step 7e; `f2380e7` is `main`'s tip.
- **Method:** a fresh agent read `.github/` and CLAUDE.md, ran the steps'
  bodies on crafted objects under mawk 1.3.4, gawk, busybox and macOS awk,
  and ran `test.sh` and `mutate.sh` offline; another read the records,
  docs, worklists, commits and pull requests, recomputed every record's
  `code_id`, and read GitHub's API for check times, signatures, runs and
  pushes. A third fresh agent tried to refute each finding, together with
  the code review's.
- **Findings:** 3, in
  [`plans/todo/security-review-s-series.md`](../../plans/todo/security-review-s-series.md)
  except the first:
  - **S-027 (Medium):** kept out of the public repository until fixed
    (`SECURITY.md`, "Our own findings"). Not blocking.
  - **S-028 (Low):** an indented line that git folds into an attribution
    line passed the hygiene job (predates the range; the check moved in
    #30 unchanged).
  - **S-029 (Low):** three commits reached `main` signed with a key GitHub
    does not know, through `protect-main`'s admin bypass (#30).
- **Not tracked:** a tag named like a number passed with the number spelt
  another way (`1` and `1.0`), and macOS's `tr` printed an error on bytes
  outside UTF-8; no name fits either, and both are fixed with W-032. The
  new CLAUDE.md rule to say which tests cover a change could put a private
  finding's details in a test's label before its fix merges; `SECURITY.md`
  already keeps such details out until then.
- **Checked, no finding:**
  - The 10 records: `code_id` recomputed at `c3d405d`, `57b7b54` and
    `f2380e7` matches each; every target has one clean run of 86401 or
    86402 s with no artifacts, after a start stopped at about 57 s; the
    compiler is `nightly-2026-10-14` and `cargo-fuzz` 0.13.2, as CI pins;
    no host, user or path; `summary` shows `met` ×5.
  - S-025 is fixed: a NUL anywhere in a message, a CR, FF, VT, BS, ESC or
    DEL fails; a tab and bytes above DEL pass.
  - Moving the checks changed no rule; a missing or failing `object.sh`
    fails each step; `release.yml` runs them from the tag's checkout,
    after "Tag is on main".
  - `test.sh` and `mutate.sh` use no network, only `mktemp -d` with a
    cleanup trap, a throwaway key and a cleared git environment, and print
    only labels and a made-up identity.
  - #31: `683b588` is `dtolnay/rust-toolchain`'s `master`, one commit after
    `e2a55d2`, with `action.yml` unchanged; every action is pinned to a full
    SHA; no `${{ }}` in any `run:` block; permissions unchanged.
  - S-023: #28, #30 and #31 each reached `main` after all their checks had
    passed.
  - Privacy: all 5 commits are the project's, in UTC, signed off and
    fast-forwarded; no names, addresses, paths or session links in the
    range's text, its commit messages or #28's, #30's and #31's pull
    requests.
  - No open finding of medium severity or higher is described in public.
- **Outcome:** no blocker. S-028 is fixed in the review PR after #31,
  applied by hand; S-029 is open, waiting on the maintainer's decision about
  the key; S-027 is handled privately.
- **Carried-over items:** S-002 open; S-003 open; S-007 open, with every
  merge a fast-forward; S-008 open until the GitHub-side copies are
  removed; S-024 open, its `Cargo.toml` minimum after v0.0.2; S-025 fixed
  in `9b8cefe` (#30), which its status had as the change after `7f8b3e9`;
  S-026 open, with S-029 a case of it.

### 2026-10-25 · `c3d405d..118f710` (the review PR after #26)

| | Commit | Date | Subject |
| --- | --- | --- | --- |
| Base | `c3d405de4e4ff39c0132dd2f049f664396b22080` | 2026-10-25T02:34:33Z | fix: ctutils 0.4.5 for RUSTSEC-2026-0385; MSRV 1.87 (#26) |
| Tip | `118f710bb1944b9c3817c10e8eae3b4274948bec` | 2026-10-25T06:08:20Z | fix: review findings from #23, #25 and #26 outside code_id; log the sixth reviews |

- **Scope:** 1 commit (`git rev-list --count c3d405d..118f710`) and 13
  files, +423/−46 (`git diff --shortstat c3d405d 118f710`), none under
  `crates/`, so no `code_id` changes. Base equals the previous entry's Tip.
  Only the committed range is covered. The first part of step 7e's second
  half, run while the second v0.0.2 campaign runs on `c3d405d`; the rest,
  from `118f710` to 7d‴, follows once 7d‴ lands.
- **Method:** the diff read directly against `SECURITY.md` and CLAUDE.md.
  The new commit and tag checks ran under mawk 1.3.4, as on the runner,
  over all 18 commits since `5393f67`, over `v0.0.1` and over crafted
  objects; `ctutils`' `rust-version`s were read from crates.io; CI's runs on
  `118f710` were read through GitHub's API. A fresh agent then tried to
  refute each verdict, together with the code review's, in a scratch
  repository.
- **Findings:** 2, both low, in
  [`plans/todo/security-review-s-series.md`](../../plans/todo/security-review-s-series.md):
  - **S-025:** a NUL in a commit message hides the rest of the message
    from every message check, and S-022's new step skips the message
    (found by the refuting agent; the message checks predate the range).
  - **S-026:** nothing checks that a commit or tag is signed, or by whom,
    though `RELEASING.md` and CLAUDE.md require a signature (S-022's own
    residual note; predates the range).
- **Not tracked:** the Release workflow's `deny` reads only the root lock
  file, which is the graph that is published; CI's `deny` job did the same
  before the range, and the logs' "all three lock files" are a reviewer's
  own runs. No test exists for a workflow check; S-012 to S-017 and S-022
  were checked by hand on crafted objects, as here.
- **Checked, no finding:**
  - S-021: every `python3` call in the scripts and workflows has `-I`; the
    venv's Python under `-I` still finds its packages through
    `pyvenv.cfg`.
  - S-022: all 18 commits since `5393f67` and `v0.0.1` pass; a `mergetag`
    or `encoding` header, another tag header, a second message line, a
    NUL in a message or signature line, text after the signature, a
    truncated signature and a PGP block all fail. A valid ref name holds
    no backslash, space or control byte, so `awk -v name=` cannot change
    it. `shell: bash` gives `pipefail`, so a failing `git` fails the step.
    Commit hygiene passed on `118f710` on GitHub.
  - S-023: `cargo-deny-action` is pinned to the same commit as in CI and
    runs before the tests; `gh pr checks --watch --fail-fast` fails while
    no check has registered yet.
  - S-024: `ctutils` 0.4.3 to 0.4.5 all need Rust 1.87, so below it
    resolver 3 keeps 0.4.2 and `--precise 0.4.5` is the right advice.
  - Privacy: the commit is the project's, in UTC, signed and signed off;
    no names, addresses, paths or session links in the range's text.
  - No open finding of medium severity or higher is described in public.
- **Outcome:** no blocker. Both findings are outside `code_id`, so they can
  be fixed before the tag without restarting the campaign; S-025's fix is
  one line in the hygiene step, applied by hand.
- **Carried-over items:** S-002 open; S-003 open; S-007 open; S-008 open
  until the GitHub-side copies are removed; S-021 to S-023 fixed in
  `118f710`, the review PR the last entry named; S-024 open, its
  CHANGELOG note in `118f710` and its `Cargo.toml` minimum after v0.0.2.

### 2026-10-25 · `255353b..c3d405d` (#23, #25 and #26)

| | Commit | Date | Subject |
| --- | --- | --- | --- |
| Base | `255353b780c0a41de3d32259a2178d40d39691b5` | 2026-10-20T22:35:07Z | fuzz: campaign lock held by the fuzzers; warn on mixed compilers (#22) |
| Tip | `c3d405de4e4ff39c0132dd2f049f664396b22080` | 2026-10-25T02:34:33Z | fix: ctutils 0.4.5 for RUSTSEC-2026-0385; MSRV 1.87 (#26) |

- **Scope:** 3 commits (`git rev-list --count 255353b..c3d405d`) and 37
  files, +1096/−95 (`git diff --shortstat 255353b c3d405d`): #23, #25 and
  #26, of which 5 files, +303/−36, under `crates/` (the same command with
  `-- crates`). Base equals the previous entry's Tip. Only the committed
  range is covered. Run while the second v0.0.2 campaign runs on `c3d405d`.
- **Method:** a fresh agent read the `crates/` diff, the lock files and the
  MSRV change against `spec/threat-model.md`, `SECURITY.md` and CLAUDE.md,
  ran the tests, `cargo deny` on all three lock files and mutations; another
  read CI, scripts, the campaign records and docs for security and privacy,
  in scratch repositories and through GitHub's API. Two more fresh agents
  tried to refute each finding, together with the code review's.
- **Findings:** 4, all low, in
  [`plans/todo/security-review-s-series.md`](../../plans/todo/security-review-s-series.md):
  - **S-021:** the bench and vector scripts ran Python with the working
    directory on its module path, as S-020 was for `campaign.sh`
    (predates the range).
  - **S-022:** an identity could ride inside a commit or tag object, in a
    `mergetag` or another header or a tag's message, past the hygiene
    checks (the commit side predates the range).
  - **S-023:** #25 reached `main` while `deny` failed on an advisory
    published after the last green run, and the Release workflow does not
    run `cargo deny`.
  - **S-024:** library users can keep the `ctutils` that RUSTSEC-2026-0385
    flags; #26 fixed this repository's lock files only.
- **Not tracked:** a zero-width space, a fullwidth colon, a Cyrillic `у` or
  a line separator after prose still hides a `-by:` line from the
  attribution check, but git reads none of these as a trailer, and only a
  maintainer can write the message; the check exists for tools' ASCII
  trailers. The check also flags prose such as `(by: x)`: it fails closed,
  and no commit since `5393f67` matches.
- **Checked, no finding:**
  - #23's fixes fail closed: an `EIO` is returned, `EINTR` is retried, a
    shard counts only at the header's length, and heal still writes only
    bytes that match the manifest. Parameters still come only from the
    verified header.
  - `ctutils` 0.4.5 is in all three build graphs, its checksum matches the
    crate, it needs Rust 1.87 as the new MSRV says, and no other advisory is
    open.
  - S-017 and S-018 work as described; no `${{ }}` in any `run:` block;
    every step prints only hashes or tag names.
  - The 15 records hold no host, user or path; all are on `86b8a67`, with
    `nightly-2026-10-14`, `cargo-fuzz` 0.13.2 and no artifacts, and
    `summary` counts none of their hours for `c3d405d`.
  - Privacy: all 3 commits are the project's, in UTC, signed, signed off and
    fast-forwarded; no names, addresses, paths or session links in the
    range's text. The last line of `7c06619`'s message is garbled, but
    holds nothing private.
  - No open finding of medium severity or higher is described in public.
- **Outcome:** no blocker. S-021 to S-023 are fixed in the review PR that
  follows, outside `code_id`, the workflows applied by hand; so is S-024's
  CHANGELOG note, and its change to `Cargo.toml` waits until after v0.0.2.
- **Carried-over items:** S-002 open; S-003 open; S-007 open, with every
  merge a fast-forward (#25 before its checks had finished: S-023); S-008
  open until the GitHub-side copies are removed; S-016 to S-020 fixed in
  #23, the review-fix PR the last entry named.

### 2026-10-21 · `9bf18dc..255353b` (#20 to #22)

| | Commit | Date | Subject |
| --- | --- | --- | --- |
| Base | `9bf18dccf6e6603b10518b37852a1cda1a2b99bb` | 2026-10-17T17:30:52Z | chore: bump to 0.0.2; keep medium findings private until fixed (S-006) (#19) |
| Tip | `255353b780c0a41de3d32259a2178d40d39691b5` | 2026-10-20T22:35:07Z | fuzz: campaign lock held by the fuzzers; warn on mixed compilers (#22) |

- **Scope:** 3 commits (`git rev-list --count 9bf18dc..255353b`) and 18
  files, +909/−148 (`git diff --shortstat 9bf18dc 255353b`): #20, #21 and
  #22, of which 5 files, +379/−91, under `crates/` (the same command with
  `-- crates`). Base equals the previous entry's Tip. Only the committed
  range is covered. Run before the v0.0.2 campaign.
- **Method:** a fresh agent read the `crates/` diff against
  `spec/threat-model.md`, `SECURITY.md` and CLAUDE.md, ran the new tests
  against `9bf18dc` and probes; another read CI, scripts and docs for
  security and privacy, in a scratch repository. Two more fresh agents tried
  to refute each finding, together with the code review's; one read
  `actions/checkout`'s source and `v0.0.1`'s runs, the other probed
  `F_FULLFSYNC` on five file systems.
- **Findings:** 5, all low, in
  [`plans/todo/security-review-s-series.md`](../../plans/todo/security-review-s-series.md):
  - **S-016:** on macOS, a full sync that failed with an I/O error was
    followed by a plain `fsync` and reported as a success (from #20).
  - **S-017:** a tag of a tag, or of a tree, passed the tag checks (#21).
  - **S-018:** a line after a lone carriage return, or with a Unicode
    hyphen, passed the attribution check (#21).
  - **S-019:** a shard of the wrong length, from a source that does not
    check lengths, stopped `heal` (predates the range).
  - **S-020:** `campaign.sh` ran Python with `fuzz/` on its module path.
- **Not tracked:** the required `hygiene` check is matched by name, so a
  commit that changes the workflow can pass it (noted under S-014); GitHub
  sends no push event for more than three tags at once, and CI sees a
  branch or tag only once it is public, so `RELEASING.md` pushes one tag and
  checks it first.
- **Checked, no finding:**
  - Heal writes only bytes that match the manifest, and parameters still
    come only from the verified header. The `PermissionDenied` skip applies
    only outside the store; a symlinked segment directory is still refused.
  - No `${{ }}` in any `run:` block; every step prints only hashes or tag
    names, and fails closed. Ref names cannot break the parsing.
  - The campaign lock holds across a SIGKILL, also on Linux; records hold no
    host, user or path.
  - Privacy: all 3 commits are the project's, in UTC, signed, signed off and
    fast-forwarded; no names, addresses, paths or session links in the
    range's text; `v0.0.1` is the project's, in UTC.
  - No open finding of medium severity or higher is described in public.
- **Outcome:** no blocker. S-016, S-019 and S-020 are fixed in the
  review-fix PR that follows, before the v0.0.2 campaign; S-017 and S-018
  there too, applied by hand.
- **Carried-over items:** S-002 open (noted: heal rebuilds from the first k
  shards that match), S-003 open; S-007 open, with every merge a
  fast-forward; S-008 open until the GitHub-side copies are removed;
  S-010 and S-011 fixed in #20; S-012, S-013 and S-015 in #21 (step 7c′,
  not 7d as the last entry planned); S-014 fixed in the settings.

### 2026-10-20 · `5393f67..9bf18dc` (#11 to #19, the v0.0.2 candidate)

| | Commit | Date | Subject |
| --- | --- | --- | --- |
| Base | `5393f6704b5059c4c8ecfbb6adc01718c13c4455` | 2026-10-16T06:38:16Z | docs: release v0.0.1 on 2026-10-16 (#10) |
| Tip | `9bf18dccf6e6603b10518b37852a1cda1a2b99bb` | 2026-10-17T17:30:52Z | chore: bump to 0.0.2; keep medium findings private until fixed (S-006) (#19) |

- **Scope:** 11 commits (`git rev-list --count 5393f67..9bf18dc`) and 56 files,
  +3785/−306 (`git diff --shortstat 5393f67 9bf18dc`): #11 to #19, everything
  in v0.0.2 so far, of which 14 files, +1139/−201, under `crates/` (the same
  command with `-- crates`). Base equals the previous entry's Tip. Only the
  committed range is covered.
- **Method:** a fresh agent read the `crates/` diff against
  `spec/threat-model.md`, `SECURITY.md` and CLAUDE.md, with proofs of concept;
  another read CI, scripts and docs for security and privacy, testing the
  hygiene job's checks in a scratch repository. Two more fresh agents tried
  to refute each finding; S-010 and S-011 were reproduced.
- **Findings:** 6, all low, in
  [`plans/todo/security-review-s-series.md`](../../plans/todo/security-review-s-series.md):
  - **S-010:** on macOS, a volume without full syncs made every seal fail,
    against the docs (a regression from #13).
  - **S-011:** a publisher's inconsistent segment still stopped `heal`
    part-way, which the CHANGELOG said could no longer happen.
  - **S-012:** two older hygiene steps print more than hashes.
  - **S-013:** attribution outside git's trailer block passes the hygiene job.
  - **S-014:** `[skip ci]` skips the hygiene job unless it is required.
  - **S-015:** tags are not checked for the project's identity.
- **Checked, no finding:**
  - A hostile store: temporary files are made with `create_new` and renamed
    into place; the new syncs open only directories already checked as real
    ones, or ones the run made. S-001's, W-001's and W-008's tests pass.
  - S-005 is fixed: in this review's run a 264 MB planted manifest peaked
    `heal` at 265.7 MB (267 MB in #15's) and was refused in 2.5 s.
  - No secret reaches an error, a log or `Debug` output.
  - `rustix` is Apple-only, with its `fs` and `std` features; no `unsafe` in
    first-party code; `cargo deny` passes.
  - Privacy: no names, addresses, hosts, paths, time zones or session links in
    the range's text or the benchmark records; all 11 commits are the
    project's, in UTC, signed, and fast-forwarded.
  - Every number checked in the CHANGELOG, README, ROADMAP and decision 0009
    matches its record or the code.
  - Within the range no open finding of medium severity or higher is
    described in public. S-008's entry, written before `SECURITY.md`'s rule,
    stays as it is: it names no identity and points only at data already
    public on GitHub (maintainer's call, noted in the worklist).
- **Outcome:** no blocker. S-010 and S-011 are fixed in the review-fix PR
  that follows, before the v0.0.2 campaign; S-012 to S-015 in step 7d, applied
  by hand, with the hygiene check made required.
- **Carried-over items:** S-002 and S-003 open and unchanged; S-004 fixed in
  #12; S-005 fixed in #15 (its entry's test name corrected); S-006 fixed in
  #19; S-007 open, with every merge since #11 a fast-forward; S-008 open until
  the GitHub-side copies are removed; S-009 fixed.

### 2026-10-16 · `a9445d9..5393f67` (#8, #9, #10)

| | Commit | Date | Subject |
| --- | --- | --- | --- |
| Base | `a9445d9a32dcafe4a8bd018e4280e03411ce6a12` | 2026-10-15T00:34:56Z | docs: freeze the v1 format; changelog; first full code and security reviews (#7) |
| Tip | `5393f6704b5059c4c8ecfbb6adc01718c13c4455` | 2026-10-16T06:38:16Z | docs: release v0.0.1 on 2026-10-16 (#10) |

- **Scope:** 3 commits (`git rev-list --count a9445d9..5393f67`) and 24 files,
  +783/−20 (`git diff --shortstat a9445d9 5393f67`): #8 (review logs and
  worklists), #9 (15 fuzz records) and #10 (CHANGELOG date, decision 0004,
  `bench/heal-check.sh`, plan). Nothing under `crates/`, the Cargo files, the
  fuzz targets or `.github/`. Base equals the previous entry's Tip. Only the
  committed range is covered.
- **Method:** a fresh agent read the range against `spec/threat-model.md`,
  `SECURITY.md` and CLAUDE.md, recomputed every fuzz record's `code_id`, and
  checked the commit metadata and remote refs. A second fresh agent
  confirmed both findings.
- **Findings:** 2 (0 high, 1 medium, 1 low), in
  [`plans/todo/security-review-s-series.md`](../../plans/todo/security-review-s-series.md):
  - **S-008 (Medium):** a maintainer's personal account reached commit
    metadata through GitHub-side actions during the release. Fixed on `main`
    the same day; the remaining GitHub-side copies are being removed.
  - **S-009 (Low):** the 0.0.1 known issues omitted that a hostile store can
    stop `heal` (W-003, W-004). Fixed in the closing PR.
- **Checked, no finding:**
  - Within the range, no open medium-or-higher issue is described in public.
  - The fuzz records hold no host, user or path data, and all are UTC.
    Every record's `code_id` matches the release commit. Each target has a
    clean 24 h run with no artifacts; the overlap in the stopped runs is
    W-014.
  - `bench/heal-check.sh`: `mktemp -d` with an exit trap, quoted paths. It
    prints seal's and heal's stderr, which never contains the read link:
    `seal` prints the read link on stdout only, and heal gets only the
    verify link.
  - The CHANGELOG's S-001, W-001, S-005 and fuzz claims, and decision
    0004's new status, match the code and `spec/caps.md`.
- **History note:** while the review ran, the last two commits of the range
  were re-made on `main` with the project's identity and the same files
  (S-007, S-008). The review read the earlier commits; their trees equal
  `36cb370` and `5393f67`, so the Tip and the baseline name `5393f67`.
- **Carried-over items:** S-002, S-003, S-004 and S-006 open and unchanged;
  S-005 open, now listed in the CHANGELOG; S-007 open, with the last two
  commits re-made with the project's identity.

### 2026-10-15 · `e24f453..a9445d9` (#5, #6, #7)

| | Commit | Date | Subject |
| --- | --- | --- | --- |
| Base | `e24f4538e88320993d7cd5497239f3bf8a776786` | 2026-10-14T15:39:21Z | feat: streaming seal, open and heal; segment-size benchmark (#4) |
| Tip | `a9445d9a32dcafe4a8bd018e4280e03411ce6a12` | 2026-10-15T00:34:56Z | docs: freeze the v1 format; changelog; first full code and security reviews (#7) |

- **Scope:** 3 commits (`git rev-list --count e24f453..a9445d9`), 25 files,
  +942/−80 (`git diff --shortstat e24f453 a9445d9`). Code: #6's change to
  `crates/` (6 files, +335/−40), `bench/heal-check.sh` (#5) and the `vectors`
  CI job (#7); the rest is docs. Base equals the previous entry's Tip. Only the
  committed range is covered; the uncommitted code-review log edits in the
  working tree are not.
- **Method:** a fresh agent read the range diff directly against
  `spec/threat-model.md`, `spec/scenarios.md` and the hostile-store model in
  `crates/neoblast/src/store.rs`, and ran 10 hostile-store cases against a
  release build of `a9445d9`. A second fresh agent then checked each finding:
  S-005 reproduced twice with the release CLI, S-006 and S-007 confirmed from
  the history and commit metadata.
- **Findings:** 3 (0 high, 0 medium, 3 low), none blocking v0.0.1, in
  [`plans/todo/security-review-s-series.md`](../../plans/todo/security-review-s-series.md):
  - **S-005 (Low, open):** rejecting a planted manifest just under the 256 MiB
    cap costs about 3.2 times its size in memory (about 822 MiB) before the root
    check (`crates/neoblast/src/manifest.rs:76-84` and `:92-102`). Bounded, and no worse than
    an honest file with the same parameters.
  - **S-006 (Low, open):** S-001's exploit details were public on `main` for
    about 5.5 hours before its fix. Process gap; no release was affected.
  - **S-007 (Low, open):** GitHub's squash merges replace the project's UTC,
    signed commit metadata with the merger's, including a local time-zone
    offset.
- **Checked, no finding:**
  - S-001's fix holds within its model (races excluded): a shard hard-linked
    to an outside file, a shard path that is a directory, a `seg-*` entry that
    is a file or a symlink, `manifest.nbl` as a symlink, a dangling symlink or
    a FIFO, and `seal --force` over planted symlinks and hard links. Nothing
    outside the store was read, written or truncated, and nothing blocked.
  - `replace_file` removes its temporary file only after creating it.
  - `open_regular` refuses symlinks, FIFOs, sockets and devices for both the
    segment directory and the file; on Windows, junctions are reported as
    symlinks and refused too.
  - The W-001 cap is checked before any allocation on every read path, and
    `read_manifest` is the only place a manifest is read. The remaining cost is
    S-005, plus W-006 in the library.
  - `seal --force` validates the parameters and the manifest size before it
    removes the old manifest.
  - `Header::new`'s new ordering has no panic path.
  - The `vectors` CI job: checkout pinned to the same SHA as the other jobs,
    `contents: read`, `pull_request` trigger, no `${{ }}` in `run:`. It is a
    tripwire, not a control, since a PR can change a file and its hash
    together.
  - New errors show store paths and lengths, never links. The CHANGELOG's
    security bullets match the code.
  - Correction to the previous entry: "Manifest size is checked before it is
    read" held only for a manifest whose size disagreed with its own header
    (W-001); since #6 it holds in general.
  - Suggested, not filed: a regression test with a symlink or FIFO at
    `manifest.nbl` (W-008's area), and a threat-model row for a hostile local
    store. Races while healing a store others can write to are out of scope.
- **Carried-over items:** S-001 fixed in `9a542da` (#6); S-002, S-003 and S-004
  still open, unchanged in the range. The code-review findings W-003 and W-004
  (a hostile store can stop heal) stay low, with no security ID.

### 2026-10-14 · Full history (first security review)

| | Commit | Date | Subject |
| --- | --- | --- | --- |
| Base | empty tree `4b825dc642cb6eb9a060e54bf8d69288fbee4904` (includes root `57d6ed43503ab1e0421fa43c20c23cc699bfe0ed`) | — (root 2026-10-14T05:08:11Z) | (root) Phase 0/1: workspace, spec, decisions and offline crypto core |
| Tip | `e24f4538e88320993d7cd5497239f3bf8a776786` | 2026-10-14T15:39:21Z | feat: streaming seal, open and heal; segment-size benchmark (#4) |

- **Scope:** 5 commits (`git rev-list --count e24f453`), 107 files, +10454/−0
  (`git diff --shortstat <empty tree> e24f453`). The logged baseline was the root
  commit with no entries yet, so the review started from the empty tree (protocol
  step 3). Only the committed range was reviewed; the uncommitted doc edits in the
  working tree at the time are not covered.
- **Method:** the range diff was read directly against `spec/threat-model.md` and
  `spec/scenarios.md` (R1 forged input, H2 disk contents, C3 no kill switch), in
  this order: `neoblast-format` (header, layout, caps), `neoblast-crypto`
  (KDF, nonce, header as AAD), `neoblast-erasure`, `neoblast` (manifest, tree,
  stream, store, CLI), fuzz targets, then supply chain (`Cargo.toml`, `Cargo.lock`
  sources, `deny.toml`, all four workflows, Dependabot, `tools/leopard-vectors`).
  **Deviation:** the protocol asks for subagent fan-out and verification by a fresh
  subagent. This review ran as a single agent that could not start subagents, so
  each finding was instead checked by trying to refute it against the code. S-001
  was reproduced with the CLI; S-002 to S-004 were checked by reading the code.
  Afterwards a fresh agent verified all four against `e24f453` and confirmed them
  at the same severities. It reproduced S-001 independently and found it wider
  (dangling symlinks, symlinked segment directories); it corrected S-004's "only
  unpinned tool" claim. The worklist has the details.
- **Findings:** 4 (0 high, 1 medium, 3 low), in
  [`plans/todo/security-review-s-series.md`](../../plans/todo/security-review-s-series.md):
  - **S-001 (Medium, open):** `DirStore` writes through symlinks and opens FIFOs
    in an untrusted shard directory. `neoblast heal` overwrote a file outside the
    store with bytes the publisher chose. Fixing it needs a `crates/` change;
    recommended as **blocking v0.0.1**, which means a new 24 h fuzz campaign.
    (Later the same day: the maintainer agreed; fixed before the release in #6,
    see the worklist.)
  - **S-002 (Low, open):** nothing checks that the shards form one codeword, so a
    publisher can serve different content to readers who decode from parity.
  - **S-003 (Low, open):** the read link passes through argv, and the decoded key
    is copied into buffers that are not zeroized.
  - **S-004 (Low, open):** the nightly fuzz job installs an unpinned `cargo-fuzz`.
- **Checked, no finding:**
  - Every parameter comes from a header checked against the root; the decoders
    don't panic and are fuzzed.
  - Manifest size is checked before it is read; shard reads are capped by length.
  - The domain-separated hash tree has no self-pairing.
  - The KDF contexts and the per-file random key make deterministic nonces safe.
    The last-segment flag and the header (as AAD) stop truncation, reordering and
    moving segments between files.
  - `Debug` redacts the read key, and errors never carry secrets.
  - Partial output is never left behind: writes go to a `create_new` file that is
    renamed only on success.
  - No API deletes another party's shards (C3).
  - The release workflow is split: the verify job runs third-party code; the
    publish job has `id-token`, runs no build and needs the environment's
    approval.
  - Actions are pinned to SHAs, `reed-solomon-simd` to an exact version, Leopard
    to a commit, and the lockfiles use only crates.io.
- **Carried-over items:** none (first entry).
