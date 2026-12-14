# Proposals of the audit of 2026-12-14

Not normative, and nothing here is created. The rules are drafted with provisional identifiers
(`ENG-N1`, …) that take a real number in the specification pull request that adopts them. The
issues are drafted in the form of the issue template; they are created only after the
maintainer merges the audit and approves the plan that lists them (`status.md`, the rule of
2026-12-12).

## Drafted rules

### ENG-N1 Every exempt rule has a job (F-04, D-1)

> A rule of an exempt prefix, or a single rule marked `exempt` in `coverage/sections.md`, names
> in `coverage/enforcement.toml` the workflow and the job that enforce it and the test of that
> job's script that proves the job fails on a violation. `spec-structure` fails when an exempt
> rule has no entry, when an entry names a workflow or job that does not exist, or when its test
> does not exist. A rule enforced only by review says `review` and names the reviewer's
> checklist line. A scheduled check of CIN-2.1 counts as existing only when its workflow has a
> `schedule` trigger.

Placed in testing and CI, after TST-1.7. Test cases: an exempt rule without an entry; an entry
naming a job that does not exist; CIN-2.1 `garbage` without a scheduled workflow. Each fails
`spec-structure`.

### ENG-N2 Property tests have a check (F-01)

> ENG-5.6 is enforced by `rule-coverage`: each subject it lists (determinism, the planner, edits
> and their inverses, canonical form and round trip, the filter writer) has at least one test
> named `eng_5_6_<subject>_…` that uses the approved property library, from the version that
> builds the subject. A property test runs at least 10 000 cases on a pull request and 1 000 000
> nightly, with a seed printed on failure and kept as a regression case.

Needs, in the same pull request: one property library for Rust and one for TypeScript added to
9.1 with their four conditions and their door in 9.2 (both are test tools, imported by no
module).

### ENG-N3 Every outside input is fuzzed (F-02)

> Every function that reads bytes from outside the process (a request, an answer of another
> server, a stored object, a configuration file, a secret, an uploaded file) has a fuzz target
> under `fuzz/targets/`, named by the function, whose corpus is committed under
> `fuzz/corpus/<target>/`. `garbage` (CIN-2.1) runs every target nightly for 30 minutes in all;
> a pull request that changes a fuzzed function runs its target for 5 minutes. A crash is a
> failure (TST-1.3): its input is added to the corpus and to a unit test that fails first. The
> fuzzing engine is a test tool of 9.1.

Then, in the parsers listed in the target table: `clippy::indexing_slicing`, `string_slice` and
`arithmetic_side_effects` as errors, with a reason on each allowed line.

### ENG-N4 Examples that run (F-11)

> Every public function of the Contracts module and of the doors has an example in its
> documentation, and `test` runs the examples (`cargo test --doc`; in the browser, the examples of
> exported functions run under Vitest). A public item without an example fails `lint`.

### ENG-N5 Threat model (F-17)

> `spec/architecture/threat-model.md` lists the assets (sessions, tokens, results, definitions,
> the activity log, the keys), the trust boundaries (browser, Ceyx server, storage, Accipiter, the
> identity provider, hosted pieces, public visitors, programs), the attackers of each, and every
> entry point of CON-26 with: the threats, the rule that defends it and the case of `security`
> that attacks it. A route without a row fails `spec-structure`. A finding of a security review
> names the row it belongs to, or adds one.

### ENG-N6 One home for codecs (F-21, D-3)

> Hexadecimal, base64, base64url and percent-encoding are written once, in the module Text (8.5,
> number 5), which every module above it may use. Another constant alphabet of 16 or 64 symbols
> fails `doors`.

Placed in standards (ENG-1). Changes the responsibility of Text in 8.5, which
`architecture/order.toml` mirrors in its title only; no number changes.

### TST-N1 Mutation score (F-05, F-23, D-6)

> `mutation` runs the approved mutation tool on the files a pull request changes, and weekly on
> every crate. A surviving mutant in a changed file fails the pull request unless the line
> carries a reason; the weekly run fails when a crate's share of killed mutants falls under its
> floor in `mutation-floors.toml`, which only rises.

### TST-N2 Coverage floor (F-06)

> `coverage` measures line and region coverage of the server and line and branch coverage of the
> browser application on every pull request. It fails when a crate or a browser module falls
> under its floor in `coverage-floors.toml`; a floor only rises. Sign-in, Crypto, Contracts and
> the Receipt check have a floor of 100 % of lines. Branch coverage of the server enters when
> the pinned toolchain measures it on a stable release.

### CON-N1 Breaking changes and deprecation (F-13, replaces the second sentence of CON-1.15)

> Before 1.0.0 a change that rejects a document valid before, or changes its meaning, raises
> the major version of that contract and is announced in the roadmap row of the version before
> it (RDM-8.8); the old major version is still read for one minor version of Ceyx. From 1.0.0,
> a field or a value is first marked deprecated in the schema (`deprecated: true`) for at least
> one minor version, then removed only in a major version. The comparison of CON-1.15 reads
> both rules.

### PRF-N1 Server operations budgeted now (F-15)

> The instructions executed by the canonical form and by the fingerprint, on the fixtures of
> PRF-2, are counted and committed from the version that builds each operation, and checked by
> `speed-budgets` as PRF-7.2 says.

### PRF-N2 Growth instead of "not quadratic" (F-16, replaces PRF-1.15)

> Each budget of PRF-1 is also measured at ten times its fixture and at the limit of the
> contract (60 panels per tab, 1 000 per dashboard, the row and point limits of PRF-3). The
> time at ten times is at most twelve times the time at one; the limit is reported in the
> release notes and gates nothing until the version of its target.

## Attack cases for 0.2.0 (F-07)

Conformance cases of `kind: server` unless said, each failing first, written by the issue that
builds the route or by C3 when the route is already merged.

| # | Attack | Expected | Rule |
|---|---|---|---|
| 1 | `POST /signout` with the session cookie and no `Ceyx-Request` | Refused; the session lives | CON-29.8, SGN-4.5 |
| 2 | The same with `Origin` of another site; with `Sec-Fetch-Site: cross-site` | Refused | SGN-4.5 |
| 3 | A session identifier set by the attacker in the cookie before sign-in | A new identifier after sign-in; the planted one unknown | SGN-4.1 |
| 4 | A session identifier sent in the address, a header or a body | Ignored | SGN-4.1 |
| 5 | `GET /signin?…` with a kept place `//evil.example`, `/\evil.example`, `https://evil.example`, a place of 2 049 bytes | The place kept is `/` | SGN-3.3 |
| 6 | The return from the provider with a `state` of another attempt; replayed twice | Refused; the second without any call to the provider | SGN-3.2 |
| 7 | The return without the attempt cookie | Refused | SGN-3.2 |
| 8 | Every route of 0.2.0 loaded in a frame of another origin (kind `browser`) | Not drawn: `frame-ancestors 'none'` | ADM-8.9 |
| 9 | The headers of every route compared byte for byte | Those of ADM-8.4 and ADM-8.9 | ADM-8.4 |
| 10 | An inline script, a style element and an `on…` attribute in the entry document (kind `browser`) | Each blocked by the policy | ADM-8.10 |
| 11 | An ID token signed with `none`, with HS256 using the public key as secret, with a key of another issuer | Refused | SGN-3.6 to SGN-3.9 |
| 12 | 21 sign-in starts in a minute from one address | The 21st refused | SGN-3.19 |
| 13 | A preflight from another origin for any route | Never allowed | 8.2 |
| 14 | A request whose body is 1 byte over its limit, and one 10 times over | Refused before it is read whole | CON-1.13 |

## Drafted issues

Each in the form of the issue template; "Read" lists only what the session needs.

### Issue A: the compatibility of contracts with the last release (F-03, F-13)

- **Rules:** CON-1.15 (with CON-N1 adopted first).
- **Read:** `spec/contracts/README.md` (CON-1), `scripts/contracts/`.
- **Files:** `scripts/contracts/compatibility.py` (new) and its tests, `.github/workflows/contracts.yml`, `justfile`.
- **Acceptance:** the rows of F-03 and F-13 in `roadmap.md`; chapter 11 case 13 passes.

### Issue B: the check of the checks (F-04)

- **Rules:** ENG-N1.
- **Files:** `scripts/build_index.py`, `spec/coverage/enforcement.toml` (written by the specification author in the paired branch, CIN-3.11), `scripts/ci/tests/`.
- **Acceptance:** `spec-structure` fails on the three test cases of ENG-N1; passes on `main` once every missing job exists or its rule is moved to a version.

### Issue C: daily advisories (F-09)

- **Rules:** CIN-2.1 (`advisories`).
- **Files:** `.github/workflows/advisories.yml`, `scripts/ci/advisories.py` and its test.
- **Acceptance:** the row of F-09 in `roadmap.md`.

### Issue D: the limits of booleans and skipped tests (F-08, F-12)

- **Rules:** ENG-3.8, TST-1.3.
- **Files:** `clippy.toml`, `scripts/ci/check_skips.py` and its test, `justfile`, `ci.yml`.
- **Acceptance:** chapter 22 case 15 and chapter 24 case 2 pass as fixtures.

### Issue E: coverage and doc tests (F-06, F-11)

- **Rules:** TST-N2, ENG-N4 (the part "test runs the examples").
- **Files:** `coverage-floors.toml`, `scripts/ci/check_coverage.py` and its test, `ci.yml`, `justfile`; the approved coverage tools in `deny.toml` and `browser-dependencies.toml` (specification pull request first).
- **Acceptance:** the rows of F-06 and F-11 in `roadmap.md`.

### Issue F: property tests of 0.1.0 and 0.2.0 (F-01)

- **Rules:** ENG-5.6, ENG-N2.
- **Files:** the test folders of `crates/contracts/`, `crates/crypto/`, `crates/http_server/`, `crates/sign_in/`.
- **Acceptance:** the row of F-01 in `roadmap.md`; a planted error in the number writer (one exponent off) is found.

### Issue G: fuzz targets and `garbage` (F-02)

- **Rules:** TST-2.5 kind 15, CIN-2.1 (`garbage`), ENG-N3.
- **Files:** `fuzz/` (new), `.github/workflows/garbage.yml`, `justfile`.
- **Acceptance:** the row of F-02 in `roadmap.md`.

### Issue H: the threat model (F-17), written by the specification author

- **Rules:** ENG-N5.
- **Files:** `spec/architecture/threat-model.md`.
- **Acceptance:** every route of 0.2.0 has its row, its rule and its attack case of the table above.

### Issue I: the README and `SECURITY.md` (F-19, F-20)

- **Rules:** ADM-9.3 applied to the README.
- **Files:** `README.md`, `SECURITY.md` (the reporting address chosen by the maintainer), the job of ADM-9.3.
- **Acceptance:** the rows of F-19 and F-20 in `roadmap.md`.

### Issue J: the attack cases of 0.2.0 (F-07)

- **Rules:** those of the table "Attack cases for 0.2.0".
- **Files:** `conformance/cases/sgn/`, `conformance/cases/adm/`, `conformance/cases/con/`, `conformance/smoke.txt`.
- **Acceptance:** 14 cases, each failing first against a server without the defense.

### Issues of 0.3.0 and later

Mutation testing (TST-N1), the codec module (ENG-N6, a refactor issue), the dependency lists
(F-10), the determinism job (F-14), instruction counts (PRF-N1), the model of the storage
protocol (F-24), secrets cleared on drop (F-28), the public surface (F-25), the growth fixtures
(PRF-N2): drafted with the plan of their version, from the rows of `roadmap.md`.
