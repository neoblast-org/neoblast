# Placement data (ROADMAP open item 9)

Status: todo. Opened 2026-12-08, before any placement code. Owner:
maintainer, with Claude doing the code and docs. Step 1 is this plan; it
waits for the maintainer's answers to the questions below.

## Why now

The threat model's defence against a hosting provider and a national
firewall rests on placement: "at most one shard per provider/ASN per
segment" (`spec/threat-model.md`; scenario H1). Placement needs to know a
peer's provider and country, from the address Neoblast observes, never
from what the peer says (item 9). None of this depends on the
libp2p-or-iroh spike, which is parked: every library exposes the remote
address of a direct connection.

Item 9's rule, "≥ 95% of testnet peers resolve", can only be measured on
the testnet. This plan chooses the dataset and builds the lookup and the
placement check, so the rule can be applied at the Phase 2 gate, and it
measures an early proxy now.

## What step 2 found (2026-12-08)

Licences and terms were read on each dataset's own pages.

| Dataset | Licence | Can ship | Account | Updates | IPv6 | Gives |
| --- | --- | --- | --- | --- | --- | --- |
| DB-IP Lite (ASN, Country) | CC BY 4.0 | Yes, with credit | No | Monthly | Yes | ASN and country, two files |
| IPFire Location | CC BY-SA 4.0 | Yes; the data stays BY-SA | No | Daily, signed | Yes | ASN and country, one file |
| iptoasn | PDDL 1.0 | Yes | No | Says hourly; the file was 5 weeks old | Yes | ASN and the AS's registry country |
| MaxMind GeoLite2 | EULA + CC BY-SA | No, without a paid licence | Key | Unstated | Yes | Rejected: internal use only, old copies destroyed in 30 days |
| IPinfo Lite | CC BY-SA 4.0, but the terms forbid passing it on | Unclear | Token | Daily | Yes | Rejected until IPinfo confirms |
| CAIDA pfx2as | CAIDA's use agreement | No grant | No | Daily | Yes | Rejected: no right to redistribute |
| RIR delegated stats | None found | Probably | No | Daily | Yes | The holder's legal country, not where addresses are used |

How others do it: Bitcoin Core's `asmap` is built by Kartograf (MIT)
from RPKI, the RIRs' IRR data and RouteViews (CC BY 4.0) by several
people at once, who sign matching hashes; a release embeds one file and
logs its hash. Tor commits country files generated from IPFire Location
(CC BY-SA 4.0) and refreshes them with releases. Arti's `tor-geoip`
reads those files.

Two things in the threat model's words need settling before code:

1. **"At most one shard per ASN per segment" needs n ASNs.** At the
   default 20-of-50 that is 50 distinct ASNs for every segment. The Phase
   2 gate's testnet is 20 nodes on 3 or more networks, where it cannot
   hold. What H1 needs is weaker: no single provider (or country) may
   hold more than `n − k` of a segment's shards, or the segment is lost
   when it goes.
2. **A peer can show more than one address,** IPv4 and IPv6 from two
   ASNs, and a relayed connection shows the relay's address, not the
   peer's.

## Questions for the maintainer, before any code

Each has a recommendation. The answers go under a dated heading in Notes,
then into a decision record.

- **Q1. The dataset.** *Recommended: DB-IP Lite,* ASN and Country: CC
  BY 4.0, credit only, no account, IPv6, monthly. IPFire Location is the
  alternative if daily signed updates matter more than avoiding
  share-alike (the share-alike binds the data file, not the Apache/MIT
  code). iptoasn (PDDL) is used only to cross-check.
- **Q2. How it ships.** The data is about 10 MB compressed, too large and
  too short-lived for a crate. *Recommended:* a script in the repository
  converts one named DB-IP month into a compact table; the project
  publishes it as a release asset with a NOTICE crediting DB-IP; the
  binary pins its SHA-256 and refuses any other file. A node can also be
  given the file by path (`--placement-table <path>`), checked against
  the same hash; a table with another hash is used only with a separate,
  explicit `--placement-table-unpinned`, which the node logs. Anyone can rebuild the table and compare its hash, as with
  Bitcoin Core's `asmap`.
- **Q3. The placement rule.** *Recommended:* no ASN and no country holds
  more than `c` shards of one segment, with `c = max(1, ⌊(n − k) / 2⌋)`
  (15 at 20-of-50). When `n − k ≥ 2`, losing any one bucket leaves
  margin for one more loss (`n − 2c ≥ k`); when `n − k = 1`, `c = 1`
  survives one loss with no margin. Placement prefers distinct buckets
  first, and reaches `c` only when it must. It needs at least `⌈n / c⌉`
  distinct ASNs and as many distinct countries: 4 of each at 20-of-50,
  but `n` of each at `n = k + 1` or `k + 2`.
  `spec/threat-model.md` and scenario H1 change to say this, in place of
  "at most one per ASN", which a small network cannot meet. If this
  answer is "keep one per ASN", the plan instead defines what happens
  when there are too few ASNs (placement refuses, or stores fewer shards).
- **Q3b. The Phase 2 gate.** "20 nodes on 3+ networks" cannot place a
  20-of-50 file under Q3: that needs 4 ASNs and 4 countries. *Recommended:*
  the gate's testnet spans at least 4 ASNs in at least 4 countries, and
  the gate's file uses the defaults; the ROADMAP's gate says so. The
  alternative is a gate file with parameters its networks can place,
  which tests less.
- **Q3c. ASN is not provider.** One provider can run several ASNs, so a
  cap per ASN can let it hold `c` shards per ASN, more than H1 allows.
  *Recommended:* accept it for v1 and say so in the threat model;
  grouping ASNs by organisation needs data no listed dataset gives
  reliably (DB-IP gives a name string, not an organisation ID).
- **Q3d. What placement does not stop.** An adversary that rents
  addresses at many providers in many countries meets both caps by
  design, and geolocation of hosting ranges is only as good as the
  registries. *Recommended:* the threat model says placement limits what
  one provider or one country can take down, not what a well-funded
  Sybil can hold; proof-of-work on node IDs only raises its cost.
- **Q4. An address that does not resolve.** *Recommended:* every
  unresolved address counts as one shared provider and one shared
  country, "unknown", so an adversary gains nothing from addresses the
  table lacks.
- **Q5. Which address counts.** *Recommended:* only addresses of direct
  connections that Neoblast observed; a peer seen only through a relay
  cannot hold shards until it is seen directly; a peer seen from several
  ASNs or countries counts against each of them.
- **Q6. Where the code lives.** *Recommended:* a module of the `neoblast`
  crate (`placement.rs`), not a fifth published crate (decision 0008).
  The table's format is Neoblast's own, defined in `spec/` and covered by
  a fuzz target, as it is read from a downloaded file.
- **Q7. An early proxy for item 9's rule.** *Recommended:* before the
  testnet, resolve every address in one Tor consensus (public, about
  8,000 relays on many providers, IPv4 and IPv6) with each candidate
  dataset, and record the rates in `bench/results/`. Fixed now, before
  any result:
  - the consensus is the first one published on the day the run is made,
    named by its valid-after time in the record;
  - the unit is an address: a relay with an IPv4 and an IPv6 address
    counts twice;
  - an address resolves if the dataset gives both an ASN and a country
    code that is a real ISO 3166 code (not a placeholder such as `ZZ`);
  - a dataset that resolves under 95% of addresses is not chosen; of
    those that pass, Q1's order decides (DB-IP Lite, then IPFire, then
    iptoasn); if none passes, nothing is chosen and the question goes
    back to the maintainer.
  Q1's answer is provisional until this run. The proxy measures coverage,
  not accuracy, and Tor relays sit mostly in well-registered server
  ranges, so it is likely higher than the rate for home and carrier
  peers; item 9's own rule still applies to testnet peers at the gate.

## Success criteria

1. **Questions first:** Q1 to Q7 and Q3b to Q3d are answered and dated
   in Notes before any code; any later change is recorded with its date.
2. **Licence:** the chosen dataset's licence and terms are quoted with
   their URLs in the decision, and the release's NOTICE gives the
   credit they ask for. `cargo deny` is unaffected, as no crate is added
   for the data.
3. **Table:** a script builds the table from one named source file,
   byte for byte the same on a second run (its hash is compared), with
   IPv4 and IPv6. Its format is in `spec/placement-table.md`: sorted,
   non-overlapping ranges, each with an ASN and a country code; the
   reader's checks are listed in order.
4. **Lookup:** `lookup(IpAddr)` returns the ASN and country, or
   "unknown". Tests cover the first and last address of a range, the
   addresses just outside it, a gap between ranges, IPv4-mapped IPv6
   addresses (looked up as IPv4), and loopback, private and link-local
   addresses (always "unknown"). A table that is unsorted, overlapping,
   truncated or has a wrong hash is refused without a panic; a fuzz
   target, `placement_table_decode`, runs clean for 10 minutes locally
   and joins the next 24-hour campaign.
5. **Placement check:** a pure function takes candidate holders, each
   with its observed addresses, and `k` and `n`, derives `c` by Q3, and
   returns an assignment or an error. Property tests: no ASN or country
   exceeds `c` for any segment; "unknown" is one bucket; a peer with
   addresses in two ASNs counts against both; with fewer than `⌈n / c⌉`
   distinct buckets it refuses rather than breaking the cap. Cases at
   `n = k + 1`, `n = k + 2`, the default 20-of-50 and the largest,
   64-of-128. H1 is run as a test: remove every holder in the largest
   ASN, or in the largest country, and the segment still has at least `k`
   shards.
6. **No self-reports:** the placement function's inputs carry no field a
   peer supplies about itself; a test-only peer that claims an ASN gets
   none from it.
7. **Proxy recorded:** the Q7 run's rates for each candidate, with the
   consensus's date and the datasets' versions, are in `bench/results/`,
   and the choice follows the rule fixed in Q7.
8. **Decided:** a decision record (the next free number when it is
   written; 0013 and 0014 are taken)
   records the answers, the retrieval and the licences;
   `spec/threat-model.md` and `spec/scenarios.md` say what Q3, Q3c and
   Q3d decide, and ROADMAP's Phase 2 gate what Q3b decides;
   ROADMAP item 9 shows the dataset chosen and the rule still to apply at
   the gate. This plan moves to `plans/completed/` when the gate's rule
   has been applied.
9. fmt, clippy `-D warnings`, `cargo test --all`, `cargo deny` and the
   golden vectors stay green; an adversarial review checks each step
   against these criteria before it is handed over.

## Precedent to match

- The plan: `plans/todo/channel-records.md` and
  `plans/todo/p2p-library-spike.md` (questions answered and dated before
  code, retrieval notes, one pull request per step).
- A measured choice with its rule fixed first: `plans/completed/segment-size-decision.md`
  and `bench/segment-size.sh` with its records in `bench/results/`.
- Data from outside, pinned and regenerable: `spec/test-vectors/erasure-leopard.json`
  and the script that rebuilds it (decision 0006).
- A pure parser of untrusted bytes with a fuzz target:
  `crates/neoblast-format/src/header.rs` and `fuzz/fuzz_targets/header_decode.rs`.

## Steps

| # | Step | Touches | Who |
| --- | --- | --- | --- |
| 1 | This plan; the maintainer answers Q1 to Q7 and Q3b to Q3d, written here, dated | `plans/` | Claude, then maintainer |
| 2 | The Q7 proxy run and its record | `bench/` | Claude, then maintainer |
| 3 | The table's spec, its build script, the lookup, its tests and fuzz target | `spec/`, `crates/neoblast`, `fuzz/`, a script | Claude, then maintainer |
| 4 | The placement check, its property tests and H1 as a test; the threat model's words | `crates/neoblast`, `spec/` | Claude, then maintainer |
| 5 | The decision record; ROADMAP item 9 updated | `decisions/`, `ROADMAP.md` | Claude, then maintainer |

Steps 2 and 3 need the network only to download the public files; the
downloaded files go in their own empty directory and are not committed.

## Out of scope

Choosing holders on a live swarm, shard transfer, the release that
publishes the table, and refreshing it on a schedule. They come with the
networking work.

## Notes
