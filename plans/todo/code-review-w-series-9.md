# Code-review worklist (W-series, part 9)

Status: todo. Opened 2026-12-08 by the sixteenth `/review-since`
(`6c2e947..7c04ca6`, #56 to #62), logged in
`docs/logs/code-review-log.md`. Part 8, W-067 to W-071, is closed
(`plans/completed/code-review-w-series-8.md`). All items are low or
cleanup, and none blocks anything. W-072 to W-077 are fixed in the PR
after #62; W-078 waits until the spike's runs are finished, as it
would change what a run does (`plans/todo/p2p-library-spike.md`, note of
2026-12-08).

IDs are unique across all worklists and continue from the highest W-number used.

## Success criteria

1. W-072: `seal_stream`'s doc says it reserves up to `MAX_MANIFEST_LEN`
   before reading input, sized from the caller's length, and no comment
   says otherwise.
2. W-073: a test fails if `open` or `heal` gives `seal`'s advice.
3. W-074: `seal`'s advice is true whatever `--max-memory` is and
   whichever term of the estimate is the larger.
4. W-075: the test of the manifest's single reservation does not rely on
   `reserve_exact` giving exactly what was asked, and still fails without
   the reservation.
5. W-076: the spike's `Timings` doc gives the readings' real order and
   the test timings' real echo rate. Comments only.
6. W-077: `summary.py` passes a control only at 18 or more of exactly 20
   attempts; 18 of 20 passes, 17 of 20, 19 of 19 and 18 of 30 do not.
7. W-078: recorded, with its fix, to be decided when the runs are done.
8. Every test passes, and the golden vectors are unchanged.

## Findings

### W-072 (low): `seal_stream` reserves the manifest from the caller's length, and its comments say not

- Where: `crates/neoblast/src/stream.rs`, `seal_segments` (S-039's fix,
  `e90272e`); `crates/neoblast/tests/streaming.rs`,
  `huge_declared_length_is_an_error_not_an_abort`.
- What: the manifest is reserved before any input is read, from a header
  built from `payload_len`, and `Params::header` caps it at
  `MAX_MANIFEST_LEN` (256 MiB). The comment said it was "not from a
  caller's length", and the test's doc that "nothing is allocated from the
  declared size"; it now reserves about 12 MiB there. A reservation is
  address space, not resident memory (a 253 MiB one left the process at
  1.9 MB resident), and the CLI checks the real length against its budget
  first, so only a library caller that passes a length it has not checked
  is affected.
- Remediation: correct both comments; `seal_stream`'s doc says what is
  reserved and that a caller should bound an unchecked length.
- Verified: by a fresh agent, by reading and by measuring the reservation.
- Status: fixed in the PR after #62. Comments only; the
  behaviour is S-039's.

### W-073 (low): no test checks the advice `open` and `heal` give

- Where: `crates/neoblast/tests/cli.rs`,
  `s037_seal_open_and_heal_keep_to_the_memory_budget` (W-068, `e90272e`).
- What: only `seal`'s advice was checked. Passing `SHRINK_THE_FILE` at
  `open`'s or `heal`'s call in `main.rs` broke no test.
- Remediation: the test checks that the refused `open` and `heal` say
  "raise --max-memory to allow it".
- Verified: by a fresh agent, by the mutation.
- Status: fixed in the PR after #62. Each mutation now fails the
  test.

### W-074 (low): `seal`'s advice can be wrong under a lowered budget

- Where: `crates/neoblast/src/main.rs`, `SHRINK_THE_FILE` (W-068,
  `e90272e`).
- What: at 20-of-50 and 1 MiB segments, a 160 GiB file needs about 294
  MiB, 253 MiB of it the manifest, so `seal --max-memory 256` refuses it.
  The advice said a smaller `--segment-size` would help, but that grows
  the manifest (at 512 KiB the file is refused as too large; at 2 MiB it
  needs 175 MiB), and that readers would need a higher budget, though the
  default 1024 is enough for them.
- Remediation: name both directions for the segment size, and say readers
  need at least the same budget, with the default.
- Verified: by a fresh agent, with the estimate computed for the three
  segment sizes.
- Status: fixed in the PR after #62; the CLI test checks the new
  wording, and `the_budget_is_in_mib_and_inclusive` that the advice names
  `DEFAULT_MAX_MEMORY_MIB`.

### W-075 (cleanup): the reservation's test relied on an exact capacity

- Where: `crates/neoblast/src/stream.rs`, `seal_sizes_the_manifest_once`
  (`e90272e`).
- What: it asserted `capacity() == len`. `Vec::reserve_exact` promises
  at least that, not exactly it.
- Remediation: the capacity must be under `len` plus one segment's hashes,
  which growth by doubling exceeds.
- Verified: by a fresh agent, by reading.
- Status: fixed in the PR after #62. Without the reservation the
  test fails with a capacity of 262,144 for a manifest of 256,032.

### W-076 (cleanup): the spike's `Timings` doc gives the wrong order and echo rate

- Where: `spike/p2p/common/src/lib.rs`, `Timings::readings` and
  `Timings::TEST` (`05a2ade`).
- What: the doc read as 10, 60, 30; the code relies on 10, 30, 60. The
  test timings echo every eighth of the window, not every quarter.
- Remediation: correct both comments. Nothing a run does changes.
- Verified: by a fresh agent, by reading.
- Status: fixed in the PR after #62.

### W-077 (low): a control of more than 20 attempts could pass on 18

- Where: `spike/p2p/summary.py`, `report` (`05a2ade`).
- What: a control passed with 20 or more attempts and 18 connected, so 18
  of 30 passed. Rule 5 reads 18 of 20. It needs `run.sh --attempts`, and
  the verdict is only printed; `decide` does not use it.
- Remediation: a control of any length but 20 does not pass, and says
  why. `summary.py` reads the records after the runs, so nothing measured
  changes.
- Verified: by a fresh agent, with 30 made-up records.
- Status: fixed in the PR after #62. `test_summary.py` has 18 of
  20, 18 of 30 and 19 of 19; with the old rule the 18-of-30 case fails.

### W-078 (low): B carries on after 60 seconds without A's exit

- Where: `spike/p2p/run.sh`, B's wait for `.exited` (`05a2ade`).
- What: B waits at most 60 seconds for A's `.exited`, then counts the
  attempt and pauses 10 seconds. Normally A writes `.exited` only after
  its process has exited, so the pause holds. Over a failing mailbox link
  (ssh has no `ConnectTimeout`, and A's poll counts tries, not seconds) A
  can exit later, and the next attempt can start a few seconds after it,
  not 10 as rule 8 asks, without any trace.
- Remediation, either: A sleeps the pause after answering, before it
  starts the next listener; or B records when the wait timed out, so
  those attempts can be found. Both change what a run does.
- Verified: by a fresh agent, by reading.
- Status: open. Waits until the runs are finished, then the maintainer
  chooses; any change is noted in the spike's plan with its date.
