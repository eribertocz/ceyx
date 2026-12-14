# Roadmap of the audit of 2026-12-14

Not normative. Each finding of [`findings.md`](findings.md) gets the version that fixes it,
with an acceptance criterion a check can verify, the test that proves it and the metric before
and after. Blockers and critical findings come first. None of them breaks a contract. The
structural changes (D-2, D-3, D-5) come later, each with a migration note. This file proposes;
the version plans in `status.md` and `coverage/` change only through their own specification
pull requests that the maintainer approves.

0.2.0 is in its waves now and has a target date (RDM-8). The rows given to 0.2.0 change no
product code: they are checks, configuration of checks and documents, so they run beside the
waves without touching their files. The maintainer took every row marked "0.2.0" into 0.2.0 on
2026-12-14, because each one guards something 0.2.0 already ships (contracts after a release,
parsers of outside input, sign-in). F-32 (CON-29.13) is the one row of 0.2.0 that changes
product code, in the door HTTP server.

## 0.2.0: enforce what is already promised

| Finding | Acceptance criterion | Test that proves it | Metric before → after |
|---|---|---|---|
| F-03 | `contracts` fails on a pull request whose schema rejects an example of `v0.1.0` and does not raise the contract's major version | A fixture schema that drops an enum value; a fixture that only adds an optional field passes | Schemas compared with the last release: 0 of 30 → 30 of 30 |
| F-13 | One rule for breaking changes before 1.0.0 and a deprecation policy in CON-1 | `spec-structure`; the test of F-03 reads it | Contradicting rules: 2 → 0 |
| F-04 | `spec-structure` fails when an exempt rule names no job of a workflow in the committed map | A fixture map without the job of CIN-2.1 `garbage` | Exempt rules with an existing job: unknown → 100 % |
| F-09 | A daily workflow runs `cargo deny check advisories` and `npm audit` on `main` and opens one issue per advisory | Its script's test with a fixture advisory | Days between an advisory and its issue: unbounded → 1 |
| F-08 | `clippy.toml` sets both limits to 2 | A fixture function with three boolean parameters fails `lint` (chapter 22 case 15) | Booleans allowed: 3 → 2 |
| F-12 | `lint` fails on `#[ignore]`, `.skip`, `.todo`, `xtest`, `retries` other than 0 | One fixture each in `scripts/ci/tests/` | Skips detected: 0 → all |
| F-06 | Job `coverage` fails below the floor of each crate; `sign_in` and `crypto` at 100 % of lines | The job on a commit that deletes one test of `sign_in` | Floor: none → 95 % workspace lines, 92 % regions, 100 % for `sign_in` and `crypto` |
| F-11 | `test` runs doc tests | A doc example that fails makes `test` fail | Runnable examples: 0 → every public function of Contracts |
| F-01 | Property tests for the canonical form (round trip, idempotence, key order), the number writer against the RFC 8785 number corpus, the patterns of `instant`, `date` and language tags, base64url and hexadecimal round trip | ENG-5.6 cases named `eng_5_6_…`; each runs 10 000 cases per pull request | Property tests: 0 → 1 per parser and serializer of 0.1.0 and 0.2.0 |
| F-02 | One fuzz target per outside parser of 0.1.0 and 0.2.0 (cookie, IMF date, expiry, S3 XML, DER, PEM, JSON reader with limits, JWS and JWK, typeface, images); nightly `garbage` for 30 minutes; corpus under `fuzz/corpus/` | A planted panic in a fixture parser is found within the run; every crash becomes a test | Fuzz targets: 0 → 10; nightly hours of fuzzing: 0 → 0.5 |
| F-07 | The attack cases of the routes of 0.2.0 exist as conformance cases before C3, each failing first | The cases listed under "Attack cases" in `proposals.md` | Conformance cases: 0 → at least 14 |
| F-17 | `spec/architecture/threat-model.md` exists; every route of CON-26 of 0.2.0 has its threats, its rule and its case | `spec-structure` fails when a route of 0.2.0 has no row | Entry points mapped: 0 → every route of 0.2.0 |
| F-20 | A root README; CI follows its build and `ceyx check` steps on an empty runner | The job of ADM-9.3 on the README | Minutes from clone to `ceyx check`: unmeasured → measured, at most 5 |
| F-19 | `SECURITY.md`; `SHA256SUMS` attested; a secret scanner in `guards` | A planted fake key in a fixture branch fails `guards` | Scanned commits: 0 → every pull request |
| F-26, F-27, F-29 | The texts of SGN-3.3 and ADM-8.9 and the scope list corrected | Existing tests of SGN-3.3 and ADM-8.9 | — |
| F-30 | No change: `drafts/` stays, as its README explains | — | — |
| F-32 | The server closes a connection without a handshake after 10 s, holds at most 4 096, pauses 100 ms after a failed `accept` | Test case 30 of `contracts/http.md` | Connection limits: 0 → 3 |
| F-33 | `boundaries` checks markup from strings and design literals, as CIN-1.4 states | A fixture with `innerHTML` and one with a literal color fail | Promised checks run: 1 of 4 → 3 of 3 |
| F-34 | `lint` of TypeScript refuses `any` and non-null assertions; the literal check runs in `just check` and CI | Fixtures of each fail `lint` | Browser lints: 0 → 2 |

## 0.3.0: measure what the tests prove

| Finding | Acceptance criterion | Test that proves it | Metric before → after |
|---|---|---|---|
| F-05, F-23 | `cargo mutants` on the files a pull request changes, and on the whole core weekly; a floor of killed mutants per crate | The job fails on a commit that removes an assertion of a test of `roles` | Killed mutants of the sample: 96.9 %, 2 real survivors → each crate measured, floor at its measured value, 0 real survivors in `sign_in` |
| F-21 | One codec module; no other copy of hexadecimal, base64 or base64url | A check of `doors` that refuses a second alphabet constant of 16 or 64 bytes | Copies: 8 hexadecimal and 2 base64url → 1 each |
| F-10 | `deny.toml` lists the allowed crates; the browser check compares versions and licences of every locked package | Fixtures: an unlisted crate; a transitive package under an unlisted licence | Crates checked against a list: 0 of 228 → 228; npm licences checked: 3 direct → 242 |
| F-14 | The determinism job compares the digests of the canonical outputs of a corpus on the four platforms | A fixture output that differs on one platform | Outputs compared across platforms: 0 → the corpus |
| F-15 | Instruction counts of the canonical form and of the fingerprint, committed, checked by `speed-budgets` (PRF-7.2) | Chapter 26 case 35 (11 % above fails) | Budgeted server operations: 0 → 2 |
| F-24 | A model of announce, done and void steps over two servers explored exhaustively up to a bound; a write failure injected after each step | The model finds a planted lost update in a fixture | States explored: 0 → all up to the bound |
| F-22 | Every crate has code by the end of the version that created it, or the convention of empty crates is written in FLU-4 | `dependency-graph` refuses a crate with no item outside its module comment, unless listed | Empty crates: 2 → 0 |
| F-28 | Secrets cleared on drop; equality of secrets only in Crypto, in constant time | A test that a secret type has no `PartialEq` | — |
| F-35 | `overflow-checks = true` in the release profile, within the budgets; a rule: a panic in a request task fails that request with `CYX_INTERNAL` and the server keeps serving | A test that a panicking handler gives 500 and the next request succeeds | Release overflow checks: off → on |

## 0.4.0 to 0.8.0: the numbers and the screens

| Finding | Version | Acceptance criterion | Test that proves it | Metric |
|---|---|---|---|---|
| Numbers equal to Accipiter's (PRI-1 to PRI-3) | 0.4.0 | A property test: for random exact decimals, scales and both languages, the value shown parsed back equals the value delivered at its scale; the tooltip and the table show it exactly | `pri_3_…` and `eng_4_5_…` property cases, 10 000 each | Formats proven by property: 0 → every number format of DSG-4.5 |
| F-16 | 0.6.0 | Dashboards at 60 panels per tab and at 1 000 per dashboard are fixtures of PRF-2; each budget of PRF-1 is measured at 1x, 10x and the limit, with growth at most linear | `speed-absolute` on the new fixtures | Fixtures at the limit: 0 → 2 |
| F-16 | 0.6.0 | Budgets for layout shift, for the opening over a slow network and for the behavior offline | `speed-absolute` with throttled network | Budgeted vitals: 2 → 4 |
| Export equal to the screen | 0.7.0 | The exported file of a property-generated result holds the exact values Accipiter delivered, byte for byte with the receipt | Property cases of EXP | — |
| F-25 | 0.8.0 | Each crate's public items are a committed list compared in CI | A fixture that adds a public function fails | Crates with a recorded surface: 0 → all |

## Later, structural: migration notes

| Defect | Version | Change | Migration note |
|---|---|---|---|
| D-2 | 0.9.0 | The S3 client, XML reader and DER reader tested differentially: the S3 client against two S3-compatible stores in CI, DER against the parsing of the crypto library | No stored format changes; the tests are added, then any divergence is fixed with a test that fails first |
| D-3 | 0.3.0 onwards | Each wave ends with one consolidation issue, owned by the specification author, that moves duplicated helpers into their module | A refactor never shares a commit with a behavior change (ENG-6.3); no route, contract or stored byte changes |
| D-5 | 1.0.0 | The storage protocol written as a state machine in the specification, the model of F-24 generated from it | The stored format is frozen at 1.0.0 (CON-1.3); the model only adds tests |
| F-18 | 1.0.0 | Every target rebuilt on a second runner and compared | Release assets unchanged |
| F-31 | Each version | The process budget: no new FLU or CIN rule while a finding of the checks above is open | None |
