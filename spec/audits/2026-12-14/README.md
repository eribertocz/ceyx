# Audit of 2026-12-14: Ceyx against the world-class bar

Not normative. An audit asked by the maintainer: the specification, the code against the
specification, and both against the best software of the category. No rule changes here; what
it proposes is drafted in [`proposals.md`](proposals.md) and enters the specification only
through later specification pull requests that the maintainer approves.

| File | Holds |
|---|---|
| This file | Method and limits, verdict, threshold table, scores, design-level defects, what to preserve |
| [`findings.md`](findings.md) | Every finding with its evidence, impact, root cause, fix and effort |
| [`roadmap.md`](roadmap.md) | Which finding is fixed in which version, with its acceptance criterion, test and metric |
| [`proposals.md`](proposals.md) | The rules and issues proposed, drafted and not created |

## Method and limits

- **Audited commit:** `ed0d7e9` of `main` (2026-12-13), after the release of 0.1.0 and during
  the waves of 0.2.0. Implementation branches of 0.2.0 were not read (FLU-8.2).
- **Read whole:** the principles, the engineering chapters (standards, technology, testing and
  CI, performance, workflow), the architecture, the README of the specification and of the
  contracts, the security parts of sign-in, administration and host, the coverage files, every
  workflow, every script of `scripts/ci/`, `deny.toml`, `browser-dependencies.toml`,
  `clippy.toml`, `Cargo.toml`, `justfile`. **Read by targeted search, not line by line:** the
  64 663 lines of Rust and the 8 578 lines of TypeScript; every parser that takes outside input
  was opened (cookies, IMF dates, instants and patterns, XML of S3, DER and PEM, base64, the
  number writer of the canonical form). Saying "all the code was read line by line" would be false.
- **Measured here** (Linux x86-64, toolchain 1.97.0 of `rust-toolchain.toml`):

| Measurement | Command | Result |
|---|---|---|
| Server tests | `cargo test --locked --all-targets` | 1 007 passed, 0 failed, 0 ignored; 2 min 19 s wall |
| Browser tests | `npx vitest run` | 153 passed in 17 files |
| Browser types | `npm run typecheck` | Passes |
| Server line coverage | `cargo llvm-cov --workspace --all-targets --summary-only`, test files excluded | Lines 95.38 %, functions 94.36 %, regions 92.86 % |
| Server branch coverage | `cargo llvm-cov --branch` | Not measurable on the stable toolchain: the option needs a nightly compiler |
| Lowest-covered files | Same report | `telemetry/src/sink.rs` 0 %, `sign_in/src/attempt/provider.rs` 44.19 %, `activity_log/src/chain/end.rs` 52.78 %, `sign_in/src/attempt/client.rs` 71.74 % |
| Browser coverage | `vitest --coverage` with `@vitest/coverage-v8` installed without saving | Lines 96.25 %, branches 91.81 % (of 1 174 lines) |
| Mutation testing, sample | `cargo mutants` on `ceyx-roles` and three files of `sign_in/src/attempt/` | See finding F-05 |
| Panic surface | `cargo clippy --lib --bins -W clippy::indexing_slicing -W clippy::string_slice -W clippy::arithmetic_side_effects` | 52 indexings, 33 slicings, 18 string indexings, 151 unchecked arithmetic operations outside tests |
| Rust advisories and licences | `cargo deny --log-level error check` (0.22.3) | advisories ok, bans ok, licences ok, sources ok; 5 duplicate versions (warning) |
| Browser advisories | `npm audit` | 0 vulnerabilities in 242 locked packages (CI never runs it: F-09) |
| Repository checks | `check_unsafe`, `check_size`, `check_dependency_graph`, `check_doors`, `check_boundaries`, `check_rule_coverage --tests`, `build_index.py --check`, the tests of `scripts/ci/` | All pass |
| Release gate | `check_rule_coverage.py --version 0.2.0` | Fails as expected mid-version (ROL-1.7, ROL-8.2, ROL-8.4 without tests yet) |
| Secrets in history | Regular expressions for cloud keys, tokens and private keys over every added line of the 252 commits | Only invented test keys and the documented example keys of the S3 signature; no dedicated scanner was available |

- **Not run, and why:** the end-to-end checks (`image`, `interaction`, `accessibility`) and
  the conformance suite (their container and identity providers are not in this environment;
  the suite has no case yet, F-07); `storage-load` (needs the S3-compatible store of CI); the
  macOS and Windows builds; Miri and sanitizers (no `unsafe` in Ceyx: they would test only the
  dependencies). The practices of reference projects below are cited from their published
  documentation as known to the author; AGENTS.md (section 3) forbids web searches in this
  session, so no source was re-read online today.

## Verdict

**Ceyx is not world-class today.** The specification is unusually rigorous and the code that
exists is careful: no `unsafe`, no `unwrap` outside tests, typed errors with registered codes,
95 % of lines covered, every size limit held with zero exceptions. What prevents the bar is not
the quality of what was written but what is promised and not enforced:

1. **Rules without a check.** The specification exempts every engineering, testing and CI rule
   from a named test because "a check enforces it", but nothing verifies that the named check
   exists. Property tests (ENG-5.6), the nightly `garbage` run, daily `advisories`, the
   compatibility check of contracts against the last release (CON-1.15), the browser lints of
   ENG-3.12 to ENG-3.15, the limit of boolean fields of ENG-3.8, and a skipped test failing
   `lint` (TST-1.3) are all stated and none is enforced (F-01 to F-04, F-08 to F-12).
2. **No adversarial testing at all.** Zero property tests, zero fuzz targets, zero mutation
   testing, zero conformance cases, on a server whose 0.1.0 already parses cookies, dates,
   S3 XML, DER, PEM, JSON and fonts by hand.
3. **Contracts released without the compatibility gate.** 0.1.0 is published; the check that
   compares a schema with the last release does not exist, and CON-1.15 contradicts RDM-1.1
   on breaking changes before 1.0.0 (F-03, F-13).
4. **Design costs that grow.** A storage engine, an S3 client with its signature, an XML
   reader, a DER reader and four copies of the same codecs are written inside Ceyx; the process
   that cuts issues into disjoint files produces the copies (D-1 to D-5 below).
5. **Nothing a person can run yet** and no README: the operability bar fails by construction
   at 0.1.0, which is acceptable only if the roadmap fixes it (F-20).

## Threshold table

`pass`: meets the bar with evidence. `fail`: does not. `n/m`: not measurable at 0.1.0 (the
part does not exist yet); the column "Spec" says whether the specification already demands it.

| Bar | Result | Spec | Evidence |
|---|---|---|---|
| Invalid states unrepresentable | partial | yes | Newtypes and enums throughout; ENG-3.8 "more than two booleans" is enforced as "more than three" (F-08) |
| No panic reachable from external input | not proven | yes | 103 index and slice sites outside tests, each guarded by hand; no fuzzing proves it (F-02) |
| Every error typed, coded, actionable | pass | yes | `error-registry` passes; codes `CYX_*` with class and message (ERR-1) |
| Line and branch coverage measured in CI with a floor | fail | no | 95.38 % measured here only; no CI job, no floor; branch coverage not measurable on stable (F-06) |
| Critical logic at 100 % branch coverage | fail | no | `sign_in/src/attempt/provider.rs` at 44.19 % lines (F-06) |
| Property tests on parsers, serializers, planner, invariants | fail | yes (ENG-5.6) | No property-testing library in `Cargo.lock` or `package-lock.json` (F-01) |
| Fuzzing on every external input, scheduled, corpus versioned | fail | yes (TST-2.5 kind 15, CIN-2.1) | No fuzz target, no `garbage` workflow (F-02) |
| Mutation testing with a floor | fail | no | No tool in CI (F-05) |
| Miri, sanitizers, loom where unsafe, FFI or shared state | partial | no | `unsafe_code = "forbid"`; FFI only inside `aws-lc-sys`; 56 locks and 11 spawned tasks without a model checker (F-24) |
| Reproducible benchmarks, regression budget in CI | fail | yes (PRF-7.2) | No `benches/`; `speed-budgets` does not exist yet (F-15) |
| Documented complexity of hot paths; 10x and 100x load | fail | partial | PRF-1.15 forbids quadratic algorithms with no way to test it; fixtures stop at 25 panels while a tab allows 60 and a dashboard 1 000 (F-16) |
| Bounded memory | n/m | yes (PRF-3) | Bounds specified; nothing serves results yet |
| Same bytes on every platform | partial | yes (ENG-4.1) | `platforms` runs the tests on three systems; it never compares outputs; the RFC 8785 number writer has no reference corpus (F-14) |
| Written threat model, findings mapped to it | fail | no | No threat model anywhere in `spec/` (F-17) |
| No secret in repository or history | pass (crude) | yes | Regular-expression scan of all history; no scanner in CI (F-19) |
| No dependency with a known advisory | pass today, not enforced | yes | `cargo deny` per pull request; no daily run; `npm audit` never run in CI (F-09) |
| Reproducible builds | partial | yes | Linux built twice and compared byte for byte; the other three targets are not (F-18) |
| Signed releases, checksums, SBOM, provenance | partial | yes | Provenance attestation, `SHA256SUMS`, CycloneDX; the checksums file itself is not signed; no `SECURITY.md` (F-19) |
| Minimal public surface | partial | no | Every crate is `pub` to the workspace; no check of what each crate exports (F-25) |
| Automated detection of breaking changes | fail | yes (CON-1.15) | `contracts.yml` line 3: "comes in a later issue", after 0.1.0 was released (F-03) |
| Written deprecation policy | fail | no | The word does not occur in `spec/` outside a roadmap sentence (F-13) |
| Compatibility tests against every released version | fail | yes (CON-1.15, TST-2.5 kind 16) | Not built; `upgrade` starts at 0.3.0 (F-03) |
| Size and responsibility targets, zero exceptions | pass | yes | `size-exceptions.toml` is empty; `check_size` passes |
| No duplicated logic | fail | yes (ENG-1.1) | Hexadecimal written 8 times, base64url twice, the poison-tolerant lock 3 times (F-21) |
| No dead code | partial | yes (ENG-3.7) | Crates `events` (5 lines) and `maintenance` (1 line) are empty shells (F-22) |
| Every dependency justified | partial | yes | Browser list justified per package; `deny.toml` has no list of allowed crates, so any crate with an allowed licence passes (F-10) |
| Install and first result in 5 minutes from the README | fail | yes (ADM-9) | No README at the root; no `docs/` (F-20) |
| Structured logs, metrics, traces on critical paths | partial | yes | Telemetry door on OpenTelemetry exists; the sink that writes logs is at 0 % coverage (F-06) |
| Automated, reversible releases | partial | yes | Release workflow automated and gated; no documented rollback of a release (F-20) |
| Public items documented with examples that run as tests | fail | partial | `missing_docs = "deny"`; 0 examples in doc comments; `--all-targets` does not run doc tests (F-11) |
| Strict CSP; XSS, CSRF, fixation, clickjacking, open redirect, public links as attack cases | spec pass, tests fail | yes | ADM-8.9, SGN-3.3, SGN-4.1, 8.2; 0 executable attack cases (F-07, F-17) |
| Isolation of hosted screens proven | n/m | yes (CON-20) | 0.16.0; specified well (opaque origin, `sandbox="allow-scripts"`); no prototype yet |
| WCAG 2.2 AA automatic on every screen, manual pass documented | n/m | yes (TST-2.2, TST-2.4) | Harness runs the checker on one test page; no screen exists |
| Bundle size, Core Web Vitals, time to first chart, 10x and 100x widgets in CI | partial | partial | `size-budget` per chunk enforced; the vitals are named in other words, not all budgeted (F-15, F-16) |
| Visual regression, phone and desktop, offline, slow network | n/m | yes | Exact image tests in a pinned container (TST-2.1); no screen yet; offline and slow network not budgeted (F-16) |
| Every number shown equals the one Accipiter delivered | n/m | yes (PRI-1 to PRI-3) | 0.4.0 onwards; no property test is planned for it (F-01) |
| Browser supply chain justified, pinned, audited | partial | yes | Every package justified and pinned exactly; transitive packages not licence-checked; never audited (F-09, F-10) |

## Scores

1 to 10; 7 is a good professional project, 10 the best in the world. A score counts what
exists and is enforced at the audited commit, not what the specification promises.

| Dimension | Score | Why |
|---|---|---|
| Specification | 7 | Rules with identifiers, a generated index, one owner per rule, test cases per file; but untestable rules (PRF-1.15), contradictions (CON-1.15 against RDM-1.1), exemption without enforcement, and 2 184 rules for a product with no screen yet (F-01, F-13, F-16, D-4) |
| Correctness | 7 | Typed errors and forbidden panics are real; panic-freedom on hostile input is argued by hand, never tested (F-02, F-08) |
| Test coverage | 5 | 95 % of lines is excellent, but it is measured nowhere in CI and no floor protects it; branch coverage is unknown; rule coverage counts test names, not assertions (F-06, F-23) |
| Property, fuzz and mutation testing | 1 | None exists (F-01, F-02, F-05) |
| Concurrency and undefined behavior | 6 | No `unsafe`; locks tolerate poisoning on purpose; multi-server storage measured against a real store (STO-12); no model checking of the feed and index logic (F-24) |
| Performance | 4 | The best-specified part of the project, with machines, fixtures and statistics; nothing but chunk sizes and the storage load is measured yet (F-15, F-16) |
| Determinism | 6 | Golden bytes in tests, three platforms in CI, a reproducible Linux build; no cross-platform comparison of outputs (F-14, F-18) |
| Security | 5 | The design (backend for frontend, `__Host-` cookies, strict CSP, sandboxed pieces, closed by default) is at the bar; nothing attacks it yet, there is no threat model and no disclosure policy (F-07, F-17, F-19) |
| Contracts | 5 | One schema source, generated types, test kits; the compatibility gate is missing after a release (F-03, F-13) |
| Maintainability | 6 | Sizes, doors and the order of modules are enforced by tested checks; copies of the same logic and hand-written protocol code grow with every wave (F-21, D-1 to D-3) |
| Operability | 3 | No README, no installation guide, nothing to start; telemetry exists but is barely tested (F-20) |
| Documentation | 5 | Every public item documented and enforced; no example runs as a test (F-11) |
| Browser (accessibility, visual, web security in practice) | n/m | Harnesses exist; no screen to measure. The specification for it scores 8 |

## Design-level defects

Defects of structure, not of a line. They cost the least to fix now and more with each
version. Each has a finding and a version in the roadmap.

- **D-1 Exempt is not enforced (F-01, F-04).** CNV-1.3 and TST-1.7 exempt ENG, TST, CFS, CIN
  and FLU from named tests because "the check each rule names" enforces them, and
  `coverage/sections.md` requires an exempt entry to name a check. No check verifies that the
  named check exists, runs, or covers the rule. Root cause of six critical findings. Fix: a
  check of the checks (proposal ENG-N1), and every exempt rule mapped to a job of a workflow.
- **D-2 Hand-written protocol and format code (F-02, F-21).** Ceyx writes its own S3 client
  with Signature Version 4, web identity and instance metadata (3 826 lines in
  `storage/src/store/`), an XML reader, an IMF-fixdate parser, a DER and PEM reader outside
  Crypto, the JSON patterns of the schemas, base64 and hexadecimal. Each was chosen for good
  reasons (`deny.toml` lines 46-50: `object_store` brings unmaintained crates; decimals need 38
  digits). The defect is not writing them but writing them without the defenses such code needs:
  fuzzing, differential tests against a reference, and one home per codec.
- **D-3 Disjoint-file waves produce copies (F-21, F-22).** FLU-4.4 to FLU-4.6 cut every wave so
  that no two issues touch one file, and issue 1 of each version creates every crate and empty
  file in advance. Each parallel session therefore writes its own helper rather than share one:
  hexadecimal in `cookie.rs`, `hmac.rs`, `temporary_name.rs`, `signature.rs`, `encoding.rs`,
  `session/names.rs`, `backup/names.rs`, `check/names.rs`. Empty crates wait for later versions
  (`events`, `maintenance`). Fix: a consolidation issue at the end of each wave, owned by the
  specification author, and a home for shared codecs in the order of 8.5 (proposal ENG-N6).
- **D-4 Process weight against product (FLU, CIN).** 25 907 lines of specification, CI and
  rules govern 70 506 lines of code; 2 184 rules for a product that has no screen; ten workflows
  and seven guard checks. Several rules govern the sessions rather than the product (FLU-13).
  This is over-engineering by the standard of the mandate: the cost is paid every pull request,
  while the protections that matter most (fuzzing, compatibility, attack cases) are absent. Fix:
  spend the next process budget on enforcement, not on new process; adopt no new FLU rule until
  D-1 is closed.
- **D-5 Storage without a database (STO).** Announced steps, void steps, feeds per server, an
  index that follows them and a snapshot: a small distributed database written inside Ceyx
  (`storage` is 28 % of the server code). STO-12 measures it against a real store, which is
  the right first defense. Missing: a model of the protocol (states and transitions) checked
  exhaustively, and fault injection of partial writes at every step. Without them, the design
  rests on tests of the paths someone thought of (F-24).
- **D-6 Rule coverage counts names (F-23).** `rule-coverage` passes when a test's name contains
  the identifier; it cannot tell a test that proves the rule from one that only mentions it.
  Mutation testing on the code a rule covers is the measurable form of "this test proves it".

## What already meets the bar and must be preserved

- `unsafe_code = "forbid"`, `missing_docs = "deny"`, `clippy::pedantic` as errors, and
  `unwrap_used`, `expect_used`, `panic` denied (`Cargo.toml` lines 50-59).
- Size limits held with zero exceptions; the order of modules and the doors checked by tested
  scripts (`scripts/ci/tests/`, all passing).
- Time and randomness only through one port, with a test implementation (ENG-4.2, `boundaries`);
  it makes every time-dependent test deterministic.
- The security design: the server as the only OAuth client, `__Host-Http-` session cookie,
  `SameSite=Strict`, the custom header against cross-site requests, the return page instead of a
  redirect, a closed set of exempt routes, the exact CSP compared byte for byte, the kept place
  validated (`sign_in/src/attempt/place.rs`), secrets that print as `(..)`.
- Hosted pieces in an opaque origin with `sandbox="allow-scripts"` only and a CSP sandbox on
  their files (CON-20.2, CON-20.9, CON-20.10).
- Exact decimal arithmetic in one rule (ENG-4.5) and "every aggregated number comes from
  Accipiter" (PRI-2).
- Actions pinned by commit hash, least permissions, `persist-credentials: false`.
- Release with provenance, CycloneDX bill of materials, `SHA256SUMS`, and a Linux build checked
  byte-identical (CIN-4.5).
- Performance specified with machines, fixtures, statistics and the version of each target
  (PRF-1, PRF-2, PRF-7): the shape the best projects use.
- Exact image tests in one pinned container, the four appearances and the pseudo-language
  (TST-2.1, TST-2.3).
- 95 % line coverage reached without a floor: the floor proposed must start there, not lower.
