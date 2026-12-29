# 24. Testing and continuous integration

How Ceyx is proven and what CI enforces on every change. Same shape as Accipiter's, with
what a product with an interface adds: image tests, real browsers, accessibility, speed.

## TST-1 Rules of the tests

- **TST-1.1.** Every rule of this specification has at least one test whose name contains
  its identifier, or a conformance case that names it, written before the code and failing
  first. The only exemption is TST-1.7.
- **TST-1.2.** Every row of a "Test cases" table is a mandatory test.
- **TST-1.3.** No test is weakened, skipped, disabled or retried until it passes. A test
  that fails sometimes is a failure: an issue is opened and it is fixed.
- **TST-1.4.** A version is released only with every test green, and publishes its traceability table:
  each rule with the tests that cover it, and each exempt rule with its check.
- **TST-1.5.** Test data is invented. Model examples come from what Menura and Mergus
  publish; Accipiter's documents from Accipiter's own examples. Ceyx writes none of them.
- **TST-1.6.** Changes to sign-in, permissions, the activity log, receipt checks and the host are
  reviewed with special care by the specification author and named as such to the maintainer.
- **TST-1.7.** The rules of these prefixes say how Ceyx is built, not what it does, so they
  have no named test of their own. Each is enforced by the check this table names, and a rule of
  these prefixes that names a check in its own text is enforced by that check:

| Prefix | Enforced by |
|---|---|
| PRI | The rules each principle summarizes (its "Comes from" column), which have their own tests; `rule-coverage` fails when a principle cites no rule |
| CNV | `spec-structure` |
| ENG | The check each rule names: `lint`, `unsafe`, `size`, `types`, `doors`, `dependency-graph`, `boundaries`, `dependencies`, `texts`, `size-budget`, `platforms`; and the test cases of chapter 22, which are tests of those checks |
| TST, CFS | `rule-coverage`, `conformance`, and the test cases of this chapter |
| CIN | The workflow files themselves, owned by the maintainer (CIN-3.2), and the test cases of this chapter |
| FLU | `scope`, `co-author`, `issue-label`, `language`, the repository's protection settings, and the test cases of chapter 23 |
| RDM | `spec-structure` (every rule in exactly one version) and the release gate (CIN-4.2) |

- **TST-1.8.** Every check named by TST-1.7, by a rule of an exempt prefix or by a rule marked `exempt`
  in `coverage/sections.md` is listed in `scripts/ci/enforcement.toml` with the workflow and the job
  that run it and the test of its script that proves it fails on a violation. `spec-structure` fails
  when an exempt rule names a check with no entry, when an entry names a workflow or a job that does not
  exist, or when its test does not exist. A check of CIN-2.1 exists only when its workflow has a
  `schedule` trigger. A check that comes in a later version says so in its entry, with the version.
- **TST-1.9.** Coverage has a floor. `coverage` measures the lines and regions of the server and
  the lines and branches of the browser application, and fails when a crate or a browser module
  falls under its floor in `coverage-floors.toml`. A floor only rises. Sign-in, Crypto,
  Contracts and the receipt check have a floor of 100 % of lines; every other crate starts at
  the coverage it has when the check enters.

## TST-2 The kinds of test

- **TST-2.1.** Image tests are exact: a case passes only when no pixel differs from its
  reference image (FLU-6.5). That is possible because every image test runs in one pinned
  browser, with software rendering, one pinned set of typefaces and a fixed window, inside a
  pinned container; it runs nowhere else. There is no tolerance and no other rule on image
  comparison in this specification. A reference image changes only as FLU-6.5 says.
- **TST-2.2.** The manual part of accessibility cannot be automated and is never skipped. It is a
  checklist signed per version, in each interface language, over these paths: sign-in, home and search,
  opening a dashboard, filtering, selecting, drilling, a pivot table, a map, exporting, editing and
  publishing. It is done with these pairs of screen reader and browser: NVDA with Firefox and JAWS with
  Chrome, on Windows; VoiceOver with Safari, on macOS and on iOS; TalkBack with Chrome, on Android. The
  versions used are stated in the compatibility matrix (CIN-5.1).
- **TST-2.3.** The image, interaction and accessibility tests (kinds 9 to 11) run in every
  interface language and in a pseudo-language made from the English catalog (every text 40 %
  longer, with accented letters), and in the four appearances: light, dark, high contrast
  (DSG-1.6) and forced colors (DSG-1.7).
- **TST-2.4.** Kind 11 runs the automatic checker with its WCAG 2.2 AA rule set, without
  findings, and these scripted checks on every screen and state:
  1. at a window of 320 × 256 CSS pixels, no scrolling in two directions outside the parts
     LAY-1.11 exempts, and no control lost;
  2. with the style sheet of WCAG success criterion 1.4.12, no text clipped or overlapped
     (DSG-4.7);
  3. every target at least 24 × 24 CSS pixels, and 44 × 44 with a coarse pointer (DSG-5);
  4. after each press of Tab, the box of the focused element is not covered (DSG-5.7);
  5. the text sent to the live region equals the one the case expects (DSH-6.10);
  6. the accessibility tree of each chart type, of the pivot table and of the editor equals its
     approved snapshot: roles, names and counts (VIS-14.5, TBL-6.9, EDT-7.12);
  7. the reserved key combinations of NAV-10.3 are not bound;
  8. content shown on hover is also shown on focus, can be dismissed and stays while pointed
     (DSG-6.1);
  9. with reduced motion asked, no element moves (DSG-7.3).
- **TST-2.5.** The kinds of test are these:

| # | Kind | What it proves |
|---|---|---|
| 1 | By rule | TST-1.1 |
| 2 | Contracts | Every example meets its schema; every schema rejects each example made invalid field by field, with the error code the test kit states; round trip; older versions still read (CON-1) |
| 3 | Security | Sign-in attack cases (SGN); requests from other sites and every route without the header of 8.2 (CON-26); the content security policy compared byte for byte (ADM-8.4); hostile values in filters (CON-3.7); hostile files in exports (EXP-3), imports and images |
| 4 | Isolation | For every pair of people of the suite: neither receives a dashboard, a view, a draft, a list entry, a search match, a count, an event or an export of the other beyond their grants |
| 5 | Silence | "Someone else's" and "does not exist" answer the same, byte for byte except the request identifier (CON-13.4) |
| 6 | Receipt | No figure without a verified receipt (RCT) |
| 7 | Parity | Every editor function built from the definition alone; the same answers through the browser and the program door (PRI-24) |
| 8 | Determinism | Planner, canonical form, intent, check report, exports: identical bytes on the four platforms (ENG-4) |
| 9 | Image | Each reference image of 10.x drawn in the pinned browser and compared as TST-2.1, in the languages and appearances of TST-2.3, at each size class (LAY-1.12) |
| 10 | Interaction | Each function done by pointer, by touch and by keyboard in a real browser; the walk of each screen (UXQ-1); the budgets of the editor (UXQ-4) in kind 12 |
| 11 | Accessibility | TST-2.4; reading order and names for a screen reader |
| 12 | Speed | PRF-7: deterministic budgets, absolute budgets on the reference machine, and the soak of screen mode |
| 13 | Storage | STO-12, with the latency it injects into every storage request |
| 14 | Injected failures | One at a time: Accipiter, the identity provider, storage, a server among several, the connection of the browser, a lost graphics context. Ceyx reacts as 6.6, SC-12, PRF-4, PRF-5 and each rule say |
| 15 | Garbage | Random, malformed documents through every door: none stops the server, gives `CYX_INTERNAL` or returns anything but an error with a code. Every function that reads bytes from outside the process (a request, an answer of another server, a stored object, the configuration, a secret, an uploaded file) has a fuzz target under `fuzz/targets/`, named by the function, with its corpus committed under `fuzz/corpus/<target>/`; a crash adds its input to the corpus and a unit test that fails first |
| 16 | Upgrade | Version N+1 reads what N stored; N and N+1 serve together, browser files included (ADM-4.4) |

- **TST-2.6.** Observation with people. From 0.7.0, before each release, the maintainer watches three to
  five people of the audience of Ceyx (people who read or build dashboards) do tasks of that version,
  one person at a time, from a written guide that the specification author prepares: the task in plain
  words, what counts as done, nothing more. The maintainer helps only when a person gives up, and notes
  where each one hesitated, erred or gave up. Each note becomes an issue, or a change of the
  specification, before the next release; a note that stops a task gates the release as a failed check
  does. The guide and the notes, without names of people, go in the release notes of the version.
- **TST-2.7.** **A reference image is the one CI drew.** The exactness of TST-2.1 holds on the runner of
  CI and nowhere else: the same pinned container draws a few pixels differently on another machine. So
  when `image`, or the `end-to-end` job of the nightly `full-matrix`, fails, the workflow uploads one
  artifact, kept 7 days, with the images it drew, the references they were compared with and the
  differences, and a reference image is always taken from that artifact, never drawn on another machine.
  The artifact holds only images of invented data (TST-1.5); nothing else is uploaded, and a run that
  passes uploads nothing.

## TST-3 What tests run against

- **TST-3.1.** Accipiter: the real version each Ceyx version names (RDM-2), with DuckDB and
  a model from the published examples; and a test implementation of its contracts for the
  tests of the core and of speed (PRF-2.12).
- **TST-3.2.** Identity: Keycloak and Ory Hydra, at pinned versions, in containers.
- **TST-3.3.** Storage: a real S3-compatible object store in a container, and a local folder.
- **TST-3.4.** Browsers: Chromium, Firefox and WebKit through the pinned test runner;
  phone sizes and touch by emulation, plus a manual pass on real phones per version.
- **TST-3.5.** The reference machines and the fixtures of the speed budgets are those of
  PRF-2. A measurement made on anything else says so and gates nothing (PRF-2.1).

## CFS-1 The conformance suite

- **CFS-1.1.** Cases are data, not code. A case is one JSON file that meets the schema
  `conformance/case.schema.json`, with these fields; a runner executes it against the server,
  the browser application, or both:

| Field | Type | Required | Detail |
|---|---|---|---|
| `id` | text | Yes | The first rule in lower case with `_` for `-` and `.`, then `_` and two digits: `con_5_7_01`. Unique; equal to the file name without `.json` |
| `rules` | list of text | Yes | The rule identifiers the case proves; at least one |
| `title` | text | Yes | One sentence in English |
| `kind` | `server`, `browser`, `image` | Yes | What the runner drives: a door of the server; a real browser; a real browser whose result is an image |
| `given` | object | Yes | The world before: `clock` (an instant), `seed` (for the randomness port), `people` (names of the suite's people), `model` (the name of a published example), `storage` (documents by path) and `accipiter` (canned answers of the test implementation). Each is optional |
| `when` | list of steps | Yes | In order. A step is `request` (door `web` or `program`, the person, the route name of CON-26, a contract document) or `act` (a scripted act in the browser, by the accessible name of its target) |
| `then` | object | Yes | Exactly what must hold: `status`; and `document` (compared in canonical form, byte for byte) or `error` (a code of the registry) or `image` (the path of a reference image, TST-2.1); and optionally `storage` (documents that must or must not exist) and `announced` (live-region text) |

- **CFS-1.2.** The suite is published with each release, with the contracts' test kit
  (CON-1.16), so that anyone can prove an installation or a program.
- **CFS-1.3.** Every rule has a case or a named test (TST-1.1); `rule-coverage` fails when a
  rule has neither, or when a case names a rule that does not exist.
- **CFS-1.4.** Cases live in `conformance/cases/<prefix>/<id>.json`, where `<prefix>` is the
  prefix of the first rule in lower case; documents larger than 4 KiB and images are files
  beside the case, named by it. This is one complete case:

```json
{
  "id": "con_13_4_01",
  "rules": ["CON-13.4", "PRI-8"],
  "title": "A dashboard of someone else answers like one that does not exist",
  "kind": "server",
  "given": {
    "clock": "2027-01-11T09:00:00Z",
    "people": ["reader_north", "author_south"],
    "storage": {"from": "fixtures/library_two_folders"}
  },
  "when": [
    {"request": {"door": "web", "as": "reader_north", "route": "entry_read",
                 "document": {"entry": "0193e2a0-7c1e-7b7a-9f3e-5a1d2c3b4e5f"}}}
  ],
  "then": {"status": 404, "error": "CYX_LIB_NOT_FOUND"}
}
```

## CIN-1 On every pull request and every push to `main`

- **CIN-1.1.** Checks that need real servers and real browsers run on Linux x86-64, with
  them in containers of pinned versions.
- **CIN-1.2.** CI of a pull request ends in under 20 minutes. To fit, the checks `conformance`,
  `image`, `interaction` and `accessibility` run on a pull request only: the cases of the rules
  its issue names; the fixed smoke list `conformance/smoke.txt`; in Chromium; in English and the
  pseudo-language; in the four appearances. Every other check of CIN-1.4 runs whole. The full
  matrix (every case, three browsers, every language) runs nightly (`full-matrix`, CIN-2.1),
  and on a pull request beside CI, outside this budget (CIN-3.12).
- **CIN-1.3.** Workflows use only actions pinned by commit hash, with the least permissions.
- **CIN-1.4.** The checks are these; "from" names the first version in which a check has
  something to run, and before it the check passes empty:

| Check | What it does | Blocks |
|---|---|---|
| `format`, `lint` | Rust and browser code: format and lints as errors | Yes |
| `unsafe`, `size` | ENG-3.1, ENG-3.5 | Yes |
| `types` | TypeScript strict and the component checker (ENG-3.11) | Yes |
| `test` | Unit tests, server and browser | Yes |
| `dependencies` | Approved lists, licences, sources, advisories (`cargo deny` and `npm audit`), on every pull request; one cryptographic library; lock files (ENG-7) | Yes |
| `coverage` | TST-1.9 | Yes, from 0.2.0 |
| `fuzz` | On a pull request that changes a function with a fuzz target, that target for 5 minutes (TST-2.5 kind 15) | Yes, from 0.2.0 |
| `dependency-graph`, `doors` | The order of 8.7; every library only behind its door; framework out of the logic (ENG-1, ENG-2) | Yes |
| `boundaries` | Time and randomness only through the port (ENG-4.2); no markup from strings: no `{@html}`, `innerHTML`, `outerHTML`, `insertAdjacentHTML`, `document.write`, `eval` or `Function` in the browser application (ENG-3.12); styles only from design tokens: the literal check of DSG-1.3 (ENG-3.15). No result value to storage or logs (ENG-3.13) is proven by `silence` | Yes |
| `contracts` | Schemas valid; examples and test kit pass; generated types and tables equal to the schema; compatibility with the last release (CON-1.11, CON-1.15) | Yes |
| `conformance` | The suite, as CIN-1.2, against the real neighbors of TST-3 | Yes; identity from 0.2.0, Accipiter from 0.5.0 |
| `security` | TST-2.5 kind 3 | Yes, from 0.2.0 |
| `isolation`, `silence` | TST-2.5 kinds 4 and 5, as cases of the job `security` | Yes, from 0.3.0 |
| `receipt` | TST-2.5 kind 6 | Yes, from 0.5.0 |
| `parity` | TST-2.5 kind 7 | Yes, from 0.10.0 |
| `image`, `interaction`, `accessibility` | TST-2.5 kinds 9 to 11, as CIN-1.2 | Yes, from 0.2.0 |
| `palette` | The checks of DSG-3.5 on the values of the design tokens, in the four themes; this check is the authority on whether a color passes | Yes, from 0.2.0 |
| `size-budget` | ENG-7.4, PRF-3.16 to PRF-3.25 | Yes |
| `speed-budgets` | PRF-7.2 | Yes, from 0.4.0, and each count from the version of its target (PRF-1.2) |
| `platforms` | The server on the four platforms, same bytes (ENG-4.1) | Yes |
| `rule-coverage` | On a pull request: every rule its issue names has a test or a case that cites it and passes, every test cites a rule that exists, and no rule that had a test on `main` lost it. The whole scope of the version is checked at the release gate (CIN-4.2) | Yes |
| `spec-structure` | CIN-1.5 | Yes |
| `error-registry`, `texts` | No code outside the registry; every code has its message key; the text catalog as ENG-3.17 (ERR-1.2) | Yes |
| `scope`, `co-author`, `issue-label` | Branch name and linked issue against the files changed (CIN-3.5); session commits carry their trailer; the issue has one of `spec` or `impl` | Yes |
| `language` | Titles, bodies and commits not in English | Warns |

- **CIN-1.5.** `spec-structure` runs `scripts/build_index.py --check` and fails when: the index or a
  generated reference is out of date; an identifier is defined twice; a rule reference, a chapter
  reference ("8.5") or an error code cited anywhere in `spec/` does not exist; a reference to a rule of
  another module lacks the module's name; the rules of a section are not in numeric order; a rule is in
  no version or in more than one; a rule file lacks a part of the template of the README (purpose,
  rules, `## Errors`, `## Test cases`) or has them out of order; an Errors table lacks a column or holds
  a code of another form than CNV-2.2; a test case names no rule; a file has more than 500 lines.

## CIN-2 Scheduled

- **CIN-2.1.** These checks run on a schedule, against `main`:

| Check | When | Does |
|---|---|---|
| `advisories` | Daily | New security advisories against the locked dependencies of `main` (`cargo deny check advisories`, `npm audit`), the unmaintained and unsound ones included; one issue each, never two for one advisory: an advisory with an issue, open or closed, gets no other. A yanked version is printed and opens nothing. The run fails only when a tool's output cannot be read or a needed issue cannot be opened; an advisory never makes it fail, since its issue tracks it |
| `full-matrix` | Nightly, from 0.2.0; also on a pull request, from 0.3.0 (CIN-3.12) | Every case of `conformance`, `image`, `interaction` and `accessibility` in the three browsers, every language and the pseudo-language, the four appearances (TST-2.3); nightly also `platforms` on its two macOS targets, unless a push already passed them on that commit |
| `garbage` | Nightly | TST-2.5 kind 15: every fuzz target, for 30 minutes in all |
| `failures` | Nightly, from 0.5.0 | TST-2.5 kind 14 |
| `storage-load` | Nightly | STO-12 in full, with its injected latency |
| `speed-absolute` | Nightly, on the reference machines, each budget from the version of its target, the first in 0.5.0 | PRF-7.3 |
| `soak` | Nightly for 4 h, from 0.7.0; for 24 h on the commit to be released | PRF-7.4 |
| `upgrade` | Nightly, from 0.3.0, as a job of `storage-load` | TST-2.5 kind 16 |
| `upstream-watch` | Daily, from 0.5.0, the first version that consumes Accipiter's contracts | Opens a `cross-module` issue when Accipiter publishes a release or changes a contract Ceyx consumes |

## CIN-3 Rules of CI

- **CIN-3.1.** A check is added, removed or weakened only through a specification pull
  request approved by the maintainer.
- **CIN-3.2.** Workflow files belong to the maintainer (`CODEOWNERS`).
- **CIN-3.3.** Flaky tests: TST-1.3.
- **CIN-3.4.** CI secrets are not available to pull requests; tests use only credentials of
  servers created for that run.
- **CIN-3.5.** A pull request names its one issue (`Closes #<number>`); it fails when it
  changes a path its issue does not list under "Files". The check reads "Files" from the
  revision of the issue that was approved (FLU-4.9), never from its current body, and
  fails when the issue is not approved: its number is not in `.github/approved-issues.txt` of
  `main` (nor, until that check is taught the list, does it carry the label `approved`).
- **CIN-3.6.** Every pull request with visible work has a preview the maintainer can open (FLU-6.4). The
  pull request's own workflow builds it without any secret, as static files with a test implementation of
  the Server client and invented data, and uploads it as an artifact. A separate workflow, whose code is
  that of `main` and which runs nothing from the pull request, publishes the artifact. The preview is
  served from an origin that shares nothing with any Ceyx installation and requires sign-in. The end of
  each `ci` removes those of closed pull requests. The host is Cloudflare Pages, in the project
  `ceyx-preview`, with every deployment of the project behind Cloudflare Access, so that only the people
  its policy names can open it. The publishing workflow deploys the preview of pull request N as the
  branch `pr-N` (never the production branch of the project) with the command line of Cloudflare,
  `wrangler` 4.173.1 (MIT or Apache-2.0), installed by `npm ci` from a lock file of its own, with the
  hash of each package (ENG-7.5): it runs beside a secret, and no action of another repository is needed.
  It reads `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` from the GitHub environment `preview` and
  from nowhere else, writes the address of the preview in one comment on the pull request, updated on
  each run, and deletes the deployments of `pr-N` through the Cloudflare API when the pull request
  closes. Without the two secrets it publishes nothing and says so in its summary; the build of the pull
  request is unchanged. "Visible work" is every kind of `scripts/ci/changed_paths.py` but `text`: a pull
  request of kind `text` builds no preview, uploads no artifact and gets no comment. The preview is built
  from a folder outside the modules, `browser/preview/` (its document, its entry, which composes the
  application with the test implementation of the Server client, and its build configuration), and shows
  what the entry of the application mounts at the head of the pull request, with no page of its own:
  until the Shell mounts a screen it is an empty document.
- **CIN-3.7.** `main` is red when a check of CIN-1.4 fails on a push to it or a check of
  CIN-2.1 fails. The workflow then opens an issue with the label `red-main`, or adds to the
  open one. While that issue is open no implementation pull request is merged except the one
  that repairs it, and no new wave starts (FLU-12.2). The failed check is not run again until a
  change claims to repair it (TST-1.3).
- **CIN-3.8.** A push to the branch of a pull request cancels the runs of that branch's earlier
  commits that are still queued or running; the new commit runs every check in full. Nothing is
  cancelled on `main`, in a release or in the nightly runs of CIN-2.1.
- **CIN-3.9.** The checks of a pull request depend on the paths it changes; this is the one
  exception to CIN-1.4 running every check. Its first job reads the changed paths. When every one
  is a text path, only `scope`, `co-author`, `issue-label`, `language`, `rule-coverage-issue`,
  `spec-structure`, `rule-coverage` and `error-registry` run; otherwise every check of CIN-1.4
  runs. The text paths are `spec/` and `drafts/` except `spec/reference/error-codes.md`,
  `spec/contracts/` and `spec/architecture/`, which code or checks read; and `AGENTS.md`,
  `CLAUDE.md`, `LICENSE`, `.claude/`, `.github/CODEOWNERS`, `.github/ISSUE_TEMPLATE/`,
  `.github/PULL_REQUEST_TEMPLATE.md`, `.github/approved-issues.txt` and
  `.github/paired-branches.txt`: only `scope`, `issue-label` and `rule-coverage-issue` read
  those two lists, and they run on every pull request, so approving an issue or pairing a
  branch costs no build. `platforms` builds only the server, so it also does not
  run when every changed path is a text path, under `browser/` or `browser-dependencies.toml`;
  on a pull request it runs on Windows only. Its two macOS targets, whose runners are few and
  slow to come, run at night, in a release and on a push to `main` that runs its checks (CIN-3.17), and a
  failure there makes `main` red (CIN-3.7). A check that does not run reports as skipped, never as pending. Every check runs on `main`, in a release and at night (CIN-2.1). Code or a check
  that starts reading a text path takes it out of this list in the same pull request, and
  changing the list is changing a check (CIN-3.1).
- **CIN-3.10.** CI has a time budget, from the push to the last check of the commit, waiting
  in the queue included: 10 minutes for a pull request whose paths are all text paths
  (CIN-3.9), 30 minutes for any other. Every run writes to its summary how long each check
  waited and ran. Each night a job takes the median of the runs of the last 7 days for each of
  the two kinds; a median over its budget opens an issue with the label `spec-defect`, or adds
  to the open one, naming the slowest checks and their waits. A faster run never comes from a
  check removed or weakened (CIN-3.1).
- **CIN-3.11.** A paired pull request. When the code of an issue and a change of the
  specification can each pass CI only with the other, the specification author pairs them:
  a line `<issue number> spec/<topic>` in `.github/paired-branches.txt`, merged into `main` by
  the maintainer. The issue's branch then merges that `spec/` branch and carries its commits;
  `scope` accepts a path outside "Files" when it is in the specification scope and its content
  at the head of the pull request is the content at the head of the paired branch, and fails
  on any other. The paired branch's own pull request is merged first or closed, never changed
  after the pairing. A line is removed once its pull request is merged.
- **CIN-3.12.** **The full matrix before a merge.** From 0.3.0, `full-matrix` also runs on
  every push to the branch of a pull request whose kind of CIN-3.9 is not `text`, in its own
  workflow beside CI: the whole matrix takes about half an hour, so it is outside the budgets
  of CIN-1.2 and CIN-3.10, and CI waits for it in nothing. It blocks as the checks of CIN-1.4
  do: a pull request is merged only when `full-matrix` passed on its head. A push cancels the
  run of the branch's earlier commit (CIN-3.8). A failure on a pull request opens no `red-main`
  issue (CIN-3.7); a pull request of kind `text` reports `full-matrix` as skipped. The reason:
  in 0.2.0, cases that only the whole matrix runs passed every check of their pull requests
  and failed afterwards in the nightly run, which gates the release (CIN-4.2).

- **CIN-3.13.** **The full matrix after the browser checks.** On a pull request, `full-matrix`
  starts only when every check of CIN-1.4 has passed on the same commit, except the five that
  take longest and test nothing the matrix runs: `security`, `coverage`, `fuzz`, `test` and
  `platforms`, which run beside it. When a check it waits for fails, it does not start; when
  any check fails, the pull request cannot be merged (CIN-3.12). So the matrix is never spent on
  a commit a browser check or a quick check refuses, nor waits for the slowest (on #751, 8 min
  38 s for `security`; now about 3 min 19 s).
- **CIN-3.14.** **Caches.** Every job restores its build caches: the Cargo registry and target
  directory, the npm cache and the browsers of the end-to-end tests. Each cache is keyed by the
  lock files, the toolchain and the platform. A cache only saves time: a run with an empty
  cache gives the same result, and the nightly runs of CIN-2.1 start from empty caches once a
  week.
- **CIN-3.15.** **Time limits.** Every job has a time limit: 40 minutes for a check of CIN-1.4
  and for a leg of `full-matrix` on a pull request, 60 for a nightly leg. A job past its limit
  fails and frees its runner; it is repaired as any failure (TST-1.3), never retried in place.
- **CIN-3.16.** **Shared runners.** The modules of the platform share one pool of hosted
  runners, about 20 jobs at a time, 5 of them on macOS. The times of the nightly runs of CIN-2.1
  are told to `ornis` on #614, so that no two modules start their heaviest runs in the same
  hour, and a nightly run whose
  commit of `main` already passed in full the night before reports that result instead of
  running again. A job whose runner does not come within 60 minutes is an outage, not a
  failure: it is run again once.

- **CIN-3.17.** **One run at a time.** A commit of a pull request or of `main` runs its checks
  in one workflow, `ci`, whose jobs are the checks of CIN-1.4 and, after them, `full-matrix`
  (CIN-3.13). Every workflow of the repository, the nightly ones of CIN-2.1 included, is in one
  `concurrency` group for the whole repository, without cancelling the run in progress: one
  run at a time, and while it runs only the newest waiting run is kept. A run that GitHub drops
  from the wait in this way reports as cancelled, never as failed. The workflow `requeue`
  re-runs the dropped runs (CIN-3.19). A push to `main` whose tree is that of a pull request
  whose `ci` passed runs no check again: it reports as passed and names that run. A run that skipped checks by the
  kind of its paths (CIN-3.9) counts only when the commit before on `main` passed too. The gates of
  CIN-4.2 never use this. The release workflow (CIN-4) waits in the same group.
  Three exceptions: a run for a branch `spec/` has the group `specification`, so a run of a
  minute never waits behind one of half an hour; `storage-load` has the group `storage-load`, so
  a measurement of one to two hours never holds the checks of a pull request; `description`, which runs
  only when the description of a pull request is edited, and only the checks that read it, has a group
  for each pull request, so an edit never cancels nor delays a run of its commit.
- **CIN-3.18.** **The end-to-end matrix in eight parts.** The job `full-matrix end-to-end` runs
  its cases in eight parallel parts of the test runner (`--shard=1/8` to `8/8`), each on its own
  runner, and one last job of that name passes only when all eight passed, so the check a person
  and the merge rule see keeps its name. Every case still runs once, in the same browsers,
  languages and appearances (TST-2.3): only the wall time falls (on #785 four parts took 18, 20,
  21 and 31 minutes). A part that fails names its cases in the summary.

- **CIN-3.19.** **Dropped runs are queued again.** Two more workflows are outside the group of CIN-3.17,
  each with its own: `preview-publish`, which only uploads files for about a minute, and `requeue`,
  whose new run cancels its older one. `requeue` starts when a run of `ci` or of `release` ends,
  with the token of the workflow and only the permission `actions: write`, and does nothing while a
  run of either waits in that group. Otherwise it re-runs one dropped run (it reports cancelled and
  its jobs never started; for one commit, `ci` first): that of the last commit of `main` when it
  has no run that passed or that is in progress, else that of the head of the open pull request
  whose head was pushed first, among the heads with no other run. A head that is no longer one is
  never re-run. Its summary is one line: the run re-run, or `none`. It runs in under a minute and
  never on a fork.

## CIN-4 Releasing a version

- **CIN-4.1.** Only the maintainer releases, by publishing on the code host the release
  `vX.Y.Z` on a commit of `main`, which creates its tag. No workflow creates tags or releases.
- **CIN-4.2.** Before tagging: every gate of the version green on that commit (RDM-3), with
  `rule-coverage` over the whole scope of the version, the last `full-matrix`, `speed-absolute` and
  the 24-hour `soak` on that commit; its coverage scope closed; no known defect in
  `records/defects.json`; its reference images approved and committed (FLU-6.5); the manual
  checklist signed (TST-2.2); from 0.7.0, the observation with people done and its stopping notes
  closed (TST-2.6); the release notes written, with every change of contract, default or rule.
- **CIN-4.3.** The release workflow, triggered by the tag: checks the tag against `main` and the
  version; builds the server for the four platforms with the browser application inside,
  reproducibly, and the container image from the Linux ones (ADM-8.1); generates a bill of
  materials and a signed provenance attestation for each; attaches them, their checksums, every
  contract schema with its examples and test kit, the design tokens, the conformance suite, the
  traceability table and the compatibility matrix. Each of these from the version of CIN-4.5 that
  builds it; its body is the release notes, `spec/releases/<version>.md`.
- **CIN-4.4.** If a step fails, nothing partial is attached; it is corrected with a new
  patch version. A published tag is never moved or reused.
- **CIN-4.5.** What a release attaches, and from which version, until 0.3.0; from 0.4.0, REL-1.1:

| Asset | From |
|---|---|
| `ceyx-<version>-<target>` (`.exe` on Windows), the executable of the crate `ceyx` built with `cargo build --release --locked` for `x86_64-unknown-linux-gnu`, `x86_64-apple-darwin`, `aarch64-apple-darwin` and `x86_64-pc-windows-msvc`; the Linux one built twice in the workflow and byte-identical | 0.1.0 |
| `SHA256SUMS`: the SHA-256 of every other asset, one line each, sorted by file name | 0.1.0 |
| `<executable>.cdx.json`: its bill of materials in CycloneDX 1.5 JSON, each package of `Cargo.lock` it links with name, version and source, written by `scripts/release/bill_of_materials.py` (standard library only) | 0.1.0 |
| A signed build provenance attestation of each executable, by the attestations of the code host | 0.1.0 |
| `ceyx-contracts-<version>.tar.gz` (`contracts/`) and `ceyx-conformance-<version>.tar.gz` (`conformance/`) | 0.1.0 |
| `traceability-<version>.md`: each rule of `coverage/<version>.md` with the tests and cases that cite it, and each exempt rule with its check (TST-1.4), written by `scripts/release/traceability.py` from `rule_citations.py` | 0.1.0 |
| The browser application inside the executable, the container image (ADM-8.1) and the design tokens | 0.2.0 |
| `compatibility.json` (CIN-5.1) | 0.5.0, the version whose `ceyx check` first reads it (ADM-2.3) |

  On a pull request that changes the release workflow or `scripts/release/`, the workflow runs
  every step but the publication. The publication is one last step, after every other
  succeeded, that attaches all the assets at once to the release the maintainer published
  and sets its body to the release notes (CIN-4.4).

- **CIN-4.6.** The browser application and the container image of CIN-4.5:
  - The executable holds the files `npm run build` writes in `target/browser/`, each with its
    Brotli and gzip forms made by that build (ADM-8.12), embedded when the crate is built with
    `CEYX_APPLICATION` naming that folder. Without it the executable holds no browser
    application and serves an empty entry document; only the release workflow and the tests
    that need the application set it.
  - The container image is built for `x86_64-unknown-linux-gnu` only, from the executable of
    that target and a minimal base image pinned by digest that holds what the executable
    links. It runs `ceyx serve` as user and group 65532; its file system is read-only apart
    from its data folder `/data`. It is attached as an OCI image layout archive,
    `ceyx-<version>-x86_64-unknown-linux-gnu.oci.tar`, pushed to no registry, with its bill of
    materials `<archive>.cdx.json` (CycloneDX 1.5 JSON, the base image and the packages of the
    executable) and a signed build provenance attestation, as each executable has; that
    attestation is its signature (ADM-8.1).
- **CIN-4.7.** The restore of the previous version's archive (STO-11.11): the release workflow
  takes the executable of the previous release from that release, checked against its
  `SHA256SUMS`; with it, makes an empty folder store and `ceyx backup` of it; then, with the
  new executable, runs `ceyx restore` of that archive into an empty folder and
  `ceyx storage check` of the result, and fails unless both succeed.

## CIN-5 Compatibility matrix

- **CIN-5.1.** Each release publishes `compatibility.json`, which states the versions it was
  tested with. `ceyx check` reads it (ADM-2.3). It holds:

| Part | States |
|---|---|
| Accipiter | The lowest and the highest version tested (RDM-2) |
| Identity providers | Each provider of TST-3.2 and its version |
| Object stores | Each store of TST-3.3 and its version |
| Browsers | The versions of Chromium, Firefox and WebKit of the test runner, and the oldest version of each browser the release supports |
| Screen readers | The version of each pair of TST-2.2 used for the signed checklist |
| Unicode | The Unicode version of the door Text (9.3) |

  It is one JSON object at the root of the repository, built into the executable, with these
  members: `ceyx` (its version); `accipiter` (`lowest` and `highest`); `identity_providers`,
  `object_stores` and `screen_readers` (lists of `name` and `version`); `browsers` (a list of
  `name`, `tested` and `oldest`); and `unicode`. Each list is in the order of `name`; one with
  nothing tested yet is empty. A version of Accipiter is inside the matrix when its major and minor
  numbers are not under those of `lowest` nor over those of `highest`: a patch changes no contract.
  `oldest` is a version that was tested; while no older one is, it is that of `tested`.

## Errors

This chapter defines no error code.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A rule of a tested prefix with no test and no case | `rule-coverage` fails | TST-1.1, CFS-1.3 |
| 2 | A test that is skipped or retried in its code | `lint` fails | TST-1.3 |
| 3 | A chart drawn with one pixel different from its reference image | `image` fails | TST-2.1 |
| 4 | A button whose text overflows only in the pseudo-language | `image` fails | TST-2.3 |
| 5 | A screen that needs scrolling in two directions at 320 × 256 | `accessibility` fails | TST-2.4 |
| 6 | A focused control covered by a sticky header | `accessibility` fails | TST-2.4 |
| 7 | A chart whose accessibility tree lost a name | `accessibility` fails | TST-2.4 |
| 8 | A case file without `rules`, or whose `id` differs from its file name | `conformance` fails before running | CFS-1.1, CFS-1.4 |
| 9 | A case that names a rule that does not exist | `rule-coverage` fails | CFS-1.3 |
| 10 | The example case of CFS-1.4 | Passes against the schema | CFS-1.1 |
| 11 | A pull request whose issue names CON-5.7, with no test for it | `rule-coverage` fails | CIN-1.4 |
| 12 | A pull request that removes the only test of a rule already on `main` | `rule-coverage` fails | CIN-1.4 |
| 13 | A reference to a rule that does not exist; a file of 501 lines; rules out of order | `spec-structure` fails on each | CIN-1.5 |
| 14 | A pull request that changes a path added to "Files" after the approval | `scope` fails | CIN-3.5 |
| 15 | A pull request workflow that asks for a secret | Not given; the preview is still built and published | CIN-3.4, CIN-3.6 |
| 16 | A nightly check fails | An issue `red-main` is opened; the next merge of another pull request is blocked | CIN-3.7 |
| 17 | A release whose 24-hour soak did not run on its commit | The gate is not green | CIN-4.2 |
| 18 | `ceyx check` against an Accipiter older than the matrix states | Says so | CIN-5.1 |
| 19 | The maintainer publishes the release `v0.1.0` on a commit of `main` whose workspace version is 0.1.0 | Every asset of CIN-4.5 from 0.1.0 is attached to that release, once, `SHA256SUMS` matches them, and its body is `spec/releases/0.1.0.md` | CIN-4.1, CIN-4.3, CIN-4.5 |
| 20 | A tag whose version differs from the workspace version, or on a commit outside `main`; one build that fails | Nothing is published | CIN-4.3, CIN-4.4 |
| 21 | A pull request whose issue is in `.github/approved-issues.txt` of `main` and carries no label `approved` | `scope` reads "Files" from the revision current at the merge that listed it | CIN-3.5, FLU-4.9 |
| 22 | The issue edited after that merge to add a path the pull request changes | `scope` fails | CIN-3.5, FLU-4.9 |
| 23 | An issue neither listed nor labeled | `scope` fails: not approved | CIN-3.5 |
| 24 | An issue paired with `spec/a`; its branch carries `spec/a`'s change of `spec/x.md` | `scope` passes | CIN-3.11 |
| 25 | The same branch changes `spec/x.md` differently from `spec/a`, or changes `spec/y.md`, which `spec/a` does not | `scope` fails, naming the path | CIN-3.11 |
| 26 | An issue not paired whose branch changes a path of the specification scope | `scope` fails (FLU-5.1) | CIN-3.11, FLU-5.1 |
| 27 | A pull request that changes `crates/` | `platforms` runs on Windows only; on macOS after the merge, on `main` | CIN-3.9 |
| 28 | A pull request of kind `text`; one that changes `browser/src/` while the Shell mounts nothing | No preview, no artifact, no comment; a preview that is an empty document, published as `pr-N` | CIN-3.6 |
| 29 | A pull request whose `lint` fails | `full-matrix` does not start; the pull request cannot be merged | CIN-3.13 |
| 30 | A job that runs past its limit | It fails and its runner is freed | CIN-3.15 |
| 31 | The nightly run on a commit of `main` that passed in full the night before | It reports that result and runs no job | CIN-3.16 |
| 32 | Two pull requests pushed while a run is in progress | The first waits and is dropped when the second arrives; one run at a time; the dropped one reports as cancelled | CIN-3.17 |
| 33 | A pull request that changes only `spec/status.md` and `.github/approved-issues.txt` | Kind `text`: only the checks of CIN-3.9 run, `full-matrix` is skipped | CIN-3.9 |
| 34 | The end-to-end matrix of a pull request of kind `full` | Eight parts run at once; the check `full-matrix end-to-end` passes only when the eight passed, and fails when one fails | CIN-3.18 |
| 35 | A run of `ci` ends; the head of pull request A was dropped, then B was dropped; nothing waits | `requeue` re-runs the run of A only; when that one ends, the run of B | CIN-3.19 |
| 35a | The `ci` of a pull request passed and its `release` was dropped; `main` passed | `requeue` re-runs that `release` | CIN-3.19 |
| 36 | A run of `ci` ends while another waits; a dropped head that was pushed over since | `requeue` re-runs nothing; the old head is never re-run | CIN-3.19 |
| 37 | The last commit of `main` was dropped and a pull request head too | The run of `main` first | CIN-3.19 |
