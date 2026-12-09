# 24. Testing and continuous integration

How Ceyx is proven and what CI enforces on every change. Same shape as Accipiter's, with
what a product with an interface adds: image tests, real browsers, accessibility, speed.

## TST-1 Rules of the tests

- **TST-1.1.** Every rule of this specification has at least one test whose name contains
  its identifier, written before the code and failing first.
- **TST-1.2.** Every row of a "Test cases" table is a mandatory test.
- **TST-1.3.** No test is weakened, skipped, disabled or retried until it passes. A test
  that fails sometimes is a failure: an issue is opened and it is fixed.
- **TST-1.4.** A version is released only with every test green, and publishes its
  traceability table: each rule with the tests that cover it.
- **TST-1.5.** Test data is invented. Model examples come from what Menura and Mergus
  publish; Accipiter's documents from Accipiter's own examples. Ceyx writes none of them.
- **TST-1.6.** Changes to sign-in, permissions, the activity log, receipt checks and the
  host are reviewed with special care by the specification author and named as such to the
  maintainer.

## TST-2 The kinds of test

| # | Kind | What it proves |
|---|---|---|
| 1 | By rule | TST-1.1 |
| 2 | Contracts | Every example meets its schema; every schema rejects each example made invalid field by field; round trip; older versions still read (CON-1) |
| 3 | Security | Sign-in attack cases (SGN), requests from other sites, the content security policy, hostile values in filters (CON-3.7), hostile files in exports (EXP-3) and imports |
| 4 | Isolation | For every pair of people of the suite: neither receives a dashboard, a view, a draft, a list entry, a count, an event or an export of the other beyond their grants |
| 5 | Silence | "Someone else's" and "does not exist" answer the same, byte for byte except the request identifier (CON-13.4) |
| 6 | Receipt | No figure without a verified receipt (RCT) |
| 7 | Parity | Every editor function built from the definition alone; the same answers through the browser and the program door (D-9) |
| 8 | Determinism | Planner, canonical form, intent, check report, exports: identical bytes on the four platforms (ENG-4) |
| 9 | Image | Each reference case of 10.x drawn in a real browser and compared with its approved image, in light, dark and high contrast, at each size class |
| 10 | Interaction | Each function done by pointer, by touch and by keyboard in a real browser |
| 11 | Accessibility | Automatic checks without findings on every screen and state; reading order and names for a screen reader; reduced motion |
| 12 | Speed | The targets of the scope on the reference machine; frames per second of the scripted scrolls (10.7, MAP-6.2); the size budget of each screen (ENG-7.4) |
| 13 | Storage | STO-12 |
| 14 | Injected failures | One at a time: Accipiter, the identity provider, storage, a server among several, the connection of the browser. Ceyx reacts as 6.6, SC-12 and each rule say |
| 15 | Garbage | Random, malformed documents through every door: none stops the server, gives `CYX_INTERNAL` or returns anything but an error with a code |
| 16 | Upgrade | Version N+1 reads what N stored; N and N+1 serve together (ADM-4.4) |

- **TST-2.1.** Image tests are exact about what matters and tolerant about what does not:
  they run in one pinned browser and one pinned set of typefaces, in containers, so that a
  difference is a real difference. An approved image changes only in a pull request that
  shows the old and the new side by side, and the maintainer approves it.
- **TST-2.2.** The manual part of accessibility (a screen reader used by a person on the
  main paths) is a checklist signed per version; it cannot be automated and is never skipped.

## TST-3 What tests run against

- **TST-3.1.** Accipiter: the real version each Ceyx version names (RDM-2), with DuckDB and
  a model from the published examples; and a test implementation of its contracts for the
  tests of the core.
- **TST-3.2.** Identity: Keycloak and Ory Hydra, at pinned versions, in containers.
- **TST-3.3.** Storage: a real S3-compatible object store in a container, and a local folder.
- **TST-3.4.** Browsers: Chromium, Firefox and WebKit through the pinned test runner;
  phone sizes and touch by emulation, plus a manual pass on real phones per version.
- **TST-3.5.** The reference machine of the speed targets is defined once, in the
  repository, and CI states when it measured on something else.

## CFS-1 The conformance suite

- **CFS-1.1.** Cases are data, not code: each has an identifier, the rules it proves, its
  input (documents of the contracts) and its expected output (documents, an error code, or
  an image). A runner executes them against the server and the browser application.
- **CFS-1.2.** The suite is published with each release, with the contracts' test kit
  (CON-1.16), so that anyone can prove an installation or a program.
- **CFS-1.3.** Every rule has a case or a named test (TST-1.1); a check fails when a rule has
  neither, or when a case names a rule that does not exist.

## CIN-1 On every pull request and every push to `main`

| Check | What it does | Blocks |
|---|---|---|
| `format`, `lint` | Rust and browser code: format and lints as errors (ENG-3) | Yes |
| `unsafe`, `size` | ENG-3.1, ENG-3.5 | Yes |
| `types` | TypeScript strict and the component checker (ENG-3.11) | Yes |
| `test` | Unit tests, server and browser | Yes |
| `dependencies` | Approved lists, licences, sources, advisories; one cryptographic library; lock files | Yes |
| `dependency-graph`, `doors` | Direction of 8.7; every library only behind its door; framework out of the logic (ENG-1, ENG-2) | Yes |
| `boundaries` | Time and randomness only through ports; no result value to storage or logs; no markup from strings; tokens only as design tokens (ENG-3, ENG-4) | Yes |
| `contracts` | Schemas valid; examples and test kit pass; generated types and tables equal to the schema; compatibility with the last release (CON-1.11, CON-1.15) | Yes |
| `conformance` | The suite against the real neighbors of TST-3 | Yes |
| `security`, `isolation`, `silence` | TST-2 kinds 3 to 5 | Yes |
| `receipt` | TST-2 kind 6 | Yes, from 0.4.0 |
| `parity` | TST-2 kind 7 | Yes, from 0.9.0 |
| `image`, `interaction`, `accessibility` | TST-2 kinds 9 to 11 | Yes, from 0.2.0 |
| `size-budget` | ENG-7.4 | Yes |
| `speed` | TST-2 kind 12; more than 10 % over the baseline fails | Reports until 0.17.0, then blocks |
| `platforms` | The server on the four platforms, same bytes (ENG-4.1) | Yes |
| `rule-coverage` | Every rule of the version's scope has a test that cites it, and the reverse | Yes |
| `spec-structure` | Index and generated references up to date; every rule reference exists; every rule in exactly one version | Yes |
| `error-registry`, `texts` | No code outside the registry; every code and every text key present in every language (ERR-1.2) | Yes |
| `scope`, `co-author`, `issue-label` | Branch name and linked issue against the files changed; agent commits carry their trailer; the issue has one of `spec` or `impl` | Yes |
| `language` | Titles, bodies and commits not in English | Warns |

- **CIN-1.1.** Checks that need real servers and real browsers run on Linux x86-64, with
  them in containers of pinned versions.
- **CIN-1.2.** CI of a pull request ends in under 20 minutes [Default]; what does not fit
  runs on a schedule.
- **CIN-1.3.** Workflows use only actions pinned by commit hash, with the least permissions.

## CIN-2 Scheduled

| Check | When | Does |
|---|---|---|
| `advisories` | Daily | New security advisories against the dependencies; one issue each |
| `garbage` | Nightly | TST-2 kind 15, for a fixed time |
| `failures` | Nightly, from 0.4.0 | TST-2 kind 14 |
| `storage-load` | Nightly | STO-12 in full |
| `upgrade` | Before each release, from 0.3.0 | TST-2 kind 16 |
| `upstream-watch` | Daily | Opens a `cross-module` issue when Accipiter publishes a release or changes a contract Ceyx consumes |

## CIN-3 Rules of CI

- **CIN-3.1.** A check is added, removed or weakened only through a specification pull
  request approved by the maintainer.
- **CIN-3.2.** Workflow files belong to the maintainer (`CODEOWNERS`).
- **CIN-3.3.** Flaky tests: TST-1.3.
- **CIN-3.4.** CI secrets are not available to pull requests; tests use only credentials of
  servers created for that run.
- **CIN-3.5.** A pull request names its one issue (`Closes #<number>`); it fails when it
  changes a path its issue does not list under "Files".
- **CIN-3.6.** Every pull request with visible work publishes a preview the maintainer can
  open (FLU-6.4), from invented data, removed when the pull request closes.

## CIN-4 Releasing a version

- **CIN-4.1.** Only the maintainer releases, by creating the tag `vX.Y.Z` on a commit of
  `main`. No workflow creates tags.
- **CIN-4.2.** Before tagging: every gate of the version green on that commit (RDM-3); its
  coverage scope closed; the reference mockups approved; the release notes written, with
  every change of contract, default and rule.
- **CIN-4.3.** The release workflow, triggered by the tag: checks the tag against `main`
  and the version; builds the server for the four platforms with the browser application
  inside, reproducibly, and the container image from the Linux ones (ADM-8.1); generates a
  bill of materials and a signed provenance attestation for each; attaches binaries, checksums, bills of materials, every contract schema with
  its examples and test kit, the design tokens, the conformance suite, the traceability
  table and the compatibility matrix.
- **CIN-4.4.** If a step fails, nothing partial is attached; it is corrected with a new
  patch version. A published tag is never moved or reused.

## CIN-5 Compatibility matrix

Each release states the versions it was tested with: Accipiter, the identity providers, the
object stores, the browsers. `ceyx check` reads it (ADM-2.3).
