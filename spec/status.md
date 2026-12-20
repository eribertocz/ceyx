# Status

The handover of the specification author (FLU-14). Kept current; read first in a new session.

## How the maintainer works

- The maintainer writes in Spanish, usually from a phone, without a terminal. Answer in Spanish, short
  and plain, the answer first, one question or step at a time (FLU-1.2).
- Only the maintainer merges, tags, releases and changes repository settings. If a command is denied,
  stop and say so; never look for another way (FLU-5.3).
- Technical decisions are the specification author's. The maintainer is asked only about product, scope,
  risk and cost, always with options and a recommendation (FLU-11).
- No pull request unless the maintainer asks. Requests to other modules are files the
  maintainer sends.
- The maintainer approves by merging the specification and each milestone's plan; issues are then
  created, approved and followed by the specification author without asking again (D-37). Quality is
  never traded for speed (D-7); every part is always complete.

## Where the work stands (2026-12-19)

- 0.1.0 was released on 2026-12-12 and 0.2.0 on 2026-12-18. The notes of 0.2.0 are
  `spec/releases/0.2.0.md`.
- The lessons of 2026-12-18 are merged (pull request #592): `full-matrix` on every pull request
  that is not text before it merges (CIN-3.12, from 0.3.0); a red nightly `full-matrix` stops
  new work, and every round reads `full-matrix` (FLU-12.2). Until row C1 of the plan is merged,
  the specification author has `full-matrix` run on the head of every pull request that is not
  text before giving its link.
- Issue #577 (`red-main`) is closed: every red run of 2026-12-18 was repaired.
- The neighbors were read on 2026-12-19 (RDM-9.1): Accipiter 0.4.0, Menura 1.5.0, Mergus 0.7.0.
  Ceyx talks to Accipiter alone (platform 6.3). Ceyx 0.3.0 calls no Accipiter. Ceyx 0.5.0 needs
  Accipiter 0.7.0, "Discover", on 2027-01-02 by the board of the platform (ornis#28, read on
  2026-12-20).
- Ceyx 0.4.0 "Delivery" was approved by the maintainer on 2026-12-19, at the request of `ornis`
  (#614, the red row DEP-8 of the board eribertocz/ornis#28): releases under C6 1.0, target
  2027-01-22. Every later version moved up by one: the first figure is 0.5.0. Its chapter is
  written during 0.3.0 and its plan presented before 0.3.0 is released (RDM-2.2); its code merges
  after 0.3.0 is tagged (RDM-8.4, RDM-8.5). The route versions in the code move with a code issue
  paired with the branch of this change (CIN-3.11), after #616.
- The plan of 0.3.0 below was approved on 2026-12-19 (pull request #593). Now: the
  specification work S1 to S23, then the issues, wave by wave. S1 is merged (#594): one new
  dependency, `icu_casemap`, for the case folding of CNV-4; signing (`aws-lc-rs`), the archive
  (`zip`) and long lists in the browser (`@tanstack/virtual-core`) need nothing new. S8 and S20
  are merged (#596).
- Row C1 is issue #595; its implementation session `Ceyx #595` started on 2026-12-19. Row 1 is
  issue #607 (merged, #609), which replaced #603. Rows 2 and 4 are #610 and #611; row 2 also
  takes CFG-5.15, which S8 added after the plan.
- Row 3 is issue #668 (it replaces #636, which replaced #627). Rows 5a and 5b are one issue, #649 (it replaces #628): fewer and larger issues, because CI
  runs one pull request at a time.
- S2 is merged (#605, issue #599). S3 is merged with issue #625 (#635): the requests and answers of
  the library (`spec/contracts/library-requests.md`).
- The change of the roadmap for 0.4.0 "Delivery" (#614) is the branch `spec/version-delivery`,
  paired with issue #620 (CIN-3.11), which moves the route versions in the code after #625.
- S6 is the branch `spec/administration-0-3-0`: the routes of Administration and their
  answers (CON-67, `contracts/administration-routes.md`), the screens of its five areas and of
  one's own activity with their texts (NAV-15, `interface/navigation-administration.md`), and the
  budget of its chunk (PRF-3.24). The schemas of CON-67 come with row 20a on a paired branch.
- S5 is the branch `spec/library-screens-0-3-0`, on top of S6: the addresses and the bars of
  0.3.0, the place of an entry while no dashboard opens, the notice of a read tried again after
  the limit, Home and its search results (NAV-16, NAV-17, `interface/navigation-library.md`),
  Folders, the menu of an item, its dialogs and the Trash bin (NAV-18 to NAV-20,
  `interface/navigation-folders.md`), with their texts in English and Spanish.
- S18 is the branch `spec/test-cases-0-3-0`: each test case of a rule of 0.3.0 that needed a
  later version (the program door, public links, exports, publishing, the editor, the catalog,
  `ceyx install`) is split: the part of 0.3.0 with an act of 0.3.0, and the rest as a row that
  starts with the version that brings it. The two rows numbered 34 and 35 of `storage-upkeep.md`
  are now 39 and 40.
- S17 is the branch `spec/two-versions-0-3-0`, `behavior/administration-upgrade.md`: a hashed
  file of another version, the header `Ceyx-Version` and the reload offer with its texts, the
  configuration during an upgrade, the check `upgrade` and the comparison of the contracts
  (ADM-11). Row 17 takes ADM-11.1 and ADM-11.2; row 20b ADM-11.3; row C4 ADM-11.4 and ADM-11.5.
- S15 is the branch `spec/measurements-0-3-0`: the program and job of the measurements of 0.3.0,
  the reference item, the data of 100 000 entries in 10 000 folders, how memory is measured and
  the stop points of STO-12.10 (STO-12.19 to STO-12.23).
- S12 and S22 are the branch `spec/cleaning-commands-0-3-0`: the steps, options and lines of
  `ceyx activity verify`, `ceyx storage clean`, `ceyx storage check` in 0.3.0 and the layout
  line of `ceyx check` (ADM-7.15 to ADM-7.18), and what cleaning removes in 0.3.0 (STO-9.10).
- S19 is the branch `spec/threat-model-0-3-0`: the assets, the boundary between two people and
  the rows of the routes of 0.3.0 in `architecture/threat-model.md`, each with its attack case
  (row C3).
- CI runs one pull request or commit at a time, at the maintainer's request of 2026-12-19: the
  specification author pauses and re-runs runs by hand until #622 builds CIN-3.13 to CIN-3.17;
  #622 goes first in the queue.
- The specification defects #525, #506, #505, #472, #375, #317, #304, #303 and #281 were closed
  on 2026-12-19: each was settled in a merged pull request. To check before closing: #521,
  #345. #373 and #386 close with rows B0 and C6 of the plan; #286 is row C2.

## Plan of 0.3.0 (presented 2026-12-19)

Theme: the library (RDM-2). Target date: 2026-12-24, with the freeze on 2026-12-24 (RDM-8.2,
RDM-8.5). 310 rules (`coverage/0.3.0.md`), each named by exactly one row below; a script on a
copy checks it before each change of this plan. Each issue is one session; the issues of a wave
touch disjoint files and run at once (FLU-4.4, FLU-4.5); no issue uses what an issue of its own
wave delivers. The files of a row include the tests that mirror them (`crates/*/tests/`,
`browser/tests/<module>/`, `browser/tests/end-to-end/<module>/` with its reference images); a
screen is drawn end to end in a harness of its own, as `shell/preferences/` does, not through
the shared test page. Issue 1 creates every crate and browser module of 0.3.0 and makes the door
of each module re-export the folders the rows name, so a row changes only its own folders. The
shared files have one owner per wave, named in its row: the manifests and lock files of the
workspace (1, then 22 and B9 for the version), `coverage-floors.toml` (the first row of each new
crate or module: 11, 13, B7a, 16), `crates/ceyx/src/server/handlers.rs` (a row that changes a
handler already wired changes only its own lines there: 17, 9c, 21, 14, 10b, one per wave),
`scripts/ci/tests/test_workflows.py`. Ceyx 0.3.0 calls no Accipiter (RDM-4.4).

The version of the server stays 0.2.0 until row 22: a route of 0.3.0 answers
`CYX_NOT_YET_AVAILABLE` on `main` until every route has its handler, and each handler is tested
through the door before. Row 22 wires them and changes the version in one pull request, so
every row after it (C3, C4, B9, R1) runs against a server of 0.3.0.

What a person can do at the end: organize folders and share them with groups, seeing the effect
before confirming; import a dashboard file as a draft; rename, tag, move, delete and recover
entries, and mark them as reviewed; find them by name and text; keep favorites and pinned
items; read the activity log, whose days are closed with a signed digest. An administrator has
the areas Folders, People, Library, Activity and Health. What 0.3.0 does not do, and why:
nothing is published and no reader sees a dashboard, because publishing needs the check of the
dashboard against the model (CON-6), which needs Accipiter's catalog, and handing a definition
to a reader needs Delivery (ROL-4). Publish, history and restore, the definition as a file,
thumbnails, recents, "Shared with me" and search by the names of the model complete in 0.5.0.

Which rules are of 0.3.0 follows the one convention of `coverage/sections.md`. A rule is
listed in the first version that delivers its own statement. What it names of a later version
(an act, a kind, a field, a section of a screen, a row of its table, a route, a record: the
check report in EXP-7.2, the names of the model in CON-16.5, "Recent" and "Shared with me" in
NAV-12.1, panel calls and exports in ADM-5.1 and CON-14.6, the acts of CON-15.8 and CON-16.12)
is built and tested with the rule of that thing, and the row says so. A rule of which 0.3.0
delivers nothing of its own is listed later: publishing (CON-16.7), history (CON-16.6), the
definition as a file (EXP-7.1), thumbnails (NAV-12.4), what the catalog decides (CON-16.15,
CON-16.16), the events (CON-14.3, CON-14.9). S18 splits the test cases the same way.

For whoever operates an installation: 0.3.0 requires the new key `keys.signing` (CFG-3.23).
A server of 0.3.0 does not start without it; S17 says how an installation of 0.2.0 moves to it,
and the release notes say so first.

### Specification work first (the specification author, on `spec/` branches)

| # | Work | Before |
|---|---|---|
| S1 | The new dependencies, if any is missing after `cargo deny`: for signing with `EdDSA` and `ES256`, for the body of an import, for long lists in the browser (`deny.toml`, `browser-dependencies.toml`) | 1 |
| S2 | The stored forms of the library: the names of the sequences (STO-2.3) and a contract, with schema, examples and test kit, for the stored entry, the step of the folder tree and the whole tree, the grants of a folder, the claim and release steps, the work steps, the snapshot, the condemned list, the joined days, the bundles step, and the last steps `removed` and `forgotten`; the form of the `id` of an entry and of a folder; the layout number. Whether accents are folded in a name that must be unique (CON-16.3 says folded, CNV-4.2 says significant): it decides the name of a claim | 3, 5a, 5b |
| S3 | The contracts of the requests and answers: an act on an entry, an act on a folder, the creation by import, the answer of `try`, the page of a list with its parameters, the answer of search in 0.3.0; how a folder deleted with its content is recovered as one (CON-17.7). The table of routes: what a route of 0.3.0 answers to a way or an act of a later version (`empty`, `from_pattern`, `duplicate`, `publish`, `restore`, `download_definition`, the parameter `broken`); the "From" of the routes of versions and of the draft, which move to 0.5.0 with Delivery, and that of `/.well-known/ceyx-keys`, which moves from 0.8.0 to 0.3.0. A test reads these tables against the code, so each change of a "From" is paired with row 12 (CIN-3.11) | B3, 12, 13, 15, 19 |
| S4 | The rule of `may`: which actions are of the item and which of the folder; the top level; items in the trash bin; the administrator. The personal folder: when it is created, its name and parent, whether it counts toward the depth, "unused" and "last used", what reassigning does when the new owner has one, what happens to it when its owner is forgotten. In `ceyx.capabilities` of 0.3.0: the names of `may`, a field for the areas of ADM-3.1, the contracts served (CON-12.12), and `design_defaults`, whose sets are of 0.7.0 | B3, 10, 13, 15, 20a, 10b |
| S5 | The screens of the library, one file each in the manner of NAV-13 and NAV-14: the address of every screen of 0.3.0 (NAV-1.7 gives only those of 0.2.0) and the bars of 0.3.0; Home; Folders; the menu of an item; the dialogs; search results; the Trash bin. Each with its layout, its loading, empty and error states, its phone form, its keyboard and every text as a key in English and Spanish. What an entry of a list, a favorite or a pinned dashboard leads to in 0.3.0, when no dashboard can be opened (RDM-4.1): its place in Folders and its menu, never a screen that does not exist. The words that say a read was tried again after the limit (ADM-5.2) | B0, B1, B4, B6, B7a, B7b |
| S6 | Administration: the closed list of its routes, with their bodies and answers; the contracts of the list of people (the source of "role, groups used, last sign-in"), of the sessions of another person, of the personal folders unused, of Health (the source of each item, per server); which acts are "administration acts" and which of the three codes refuses each (`CYX_ADM_NOT_ADMINISTRATOR`, `CYX_ACT_NOT_ALLOWED`, `CYX_LIB_NOT_ALLOWED`); how the chains are verified from the screen and how a range of the activity log is downloaded; the five areas as screens, with their texts; where a person reads their own activity; the budget of the chunk of Administration (PRF-3.24) | B0, B3, 12, 20a, 20b, B8a, B8b |
| S7 | The base components of 0.3.0 in DSG-10.3 (text field, search field, tree, list with columns, card, breadcrumb, "load more", file chooser, and those of the table already named that 0.3.0 uses) and every icon by name (DSG-8); the rule the segmented control breaks on the phone | B2 |
| S8 | Configuration: the display name of each group of `roles.shareable_groups` and how the browser receives the groups (ROL-1.5, CFG-3.8); a key for each "[Default]" of 0.3.0 that has none (the interval of cleaning, STO-9.9); what the hash of the configuration covers (CFG-1.5 against ADM-2.4 and STO-7.5); the keys of the overload (CFG-2.5 to CFG-2.8) stay in 0.5.0 with ADM-5.4 | 2, B3, 20b |
| S9 | The activity log: the forms of the parameters of `GET /activity`; `before` and `after` per act; which acts of CON-15.8 exist in 0.3.0; the name of each act where CON-15.8 and CON-16.12 differ (`delete_library_panel`); "whole chains" (CON-15.5) against "whole days" (STO-8.5); the field that says Maintenance closed a chain (CON-15.11); the line of the digest in the technical log (CON-15.12); the case that proves CON-15.13. Cursors: the key of their check value (CON-31.2) and the collation of the order `name`, which depends on the language of the person (CNV-4.3) | 9a, 12c, 9b, 20a |
| S10 | Events: who receives `capabilities_changed` after a change of grants or of the tree, and what carries it between servers; how an open list learns that it is old; the test case of CON-14.4 written with an act of 0.3.0 | 21, B6, B7a |
| S11 | Error codes: an act on an entry in the wrong state, an invalid value of a list parameter, the personal folder, the list of people; one code for too many tags (`CYX_LIB_TOO_MANY` against `CYX_CON_LIMIT`); one answer for two folder moves that would form a cycle (`CYX_LIB_FOLDER_CYCLE` against `CYX_STO_CONFLICT`). Each new code with its class, message and texts | B0, 13, 15 |
| S12 | Commands: the steps, options, lines and exit codes of `ceyx activity verify` and `ceyx storage clean`; what `ceyx storage check` adds; the step of `ceyx check` that says whether the new version changes the layout (ADM-4.4) | 23 |
| S13 | The dashboard file: the names of the members of the ZIP; how the file is sent (the body of `POST /entries` against the 4 MiB of CON-26.3 and the 20 MB of EXP-7.4); the folder the draft is created in (EXP-7.2 against CON-16.11); what the import checks in 0.3.0, before the check of CON-6 exists: the contract of the document and its own references, and nothing of the model; what it answers | B3, 18, B7b, 19 |
| S14 | The person: `PATCH /me` never erases the favorites and pins the person can no longer see; how the `id` of a favorite becomes an item; `recent` stays empty until 0.5.0; the test kit of `ceyx.person_change` | B3, B4, B6, B7a, 14 |
| S15 | The measurements STO-12.5 to STO-12.16 of this plan: the reference item, the data of 100 000 items and 10 000 folders, how memory is measured, the stop points of STO-12.10, which program and job run each; the "To verify" of STO-12.6 and STO-12.7 | M1 |
| S16 | The metrics of 0.3.0, by name: refusals by the limit, the activity log, each maintenance turn, the memory of the index, imports | 6 |
| S17 | Two versions at once: the bundles sequence and how a hashed file of another version is served; how the browser learns that the server has another version, and the component and the text that offer the reload (ADM-8.13); what the check `upgrade` runs; the comparison of the contracts with the last release (CON-1.15). The configuration during an upgrade: a server of 0.2.0 refuses the new keys of 0.3.0 (CFG-1.2), so for a while the servers differ (CFG-1.5): what the operator does, in which order, and what Health shows meanwhile | B3, 17, C4 |
| S18 | The test cases of the rules of 0.3.0 that need a later version (the program door, public links, exports, the editor, the catalog, `ceyx install`, publishing): each such row is split, the part of 0.3.0 as a row of its own with an act of 0.3.0, the rest marked with the version that brings it; the rows of the rules that moved follow them; the two rows numbered 34 and the two numbered 35 of `storage-upkeep.md` | 9a, 13, 15, 19 |
| S19 | The threat model: the rows of the routes of 0.3.0 (ENG-5.9) and the attack cases they name | C3 |
| S20 | The keys of Ceyx: the form of a key of `keys.signing` and which algorithm it selects, how its `kid` is made, the error at start, the header and the bytes signed in the digest of a day (CON-15.12), the members of the key set, when an old key may leave the list (SGN-11.2) | 2, 4, 12, 9b |
| S21 | The limit of requests: its place in the order of the checks of a request (CON-26.8), which requests count (the event stream, the files of the application, refused requests), how the seconds to wait are computed | 11, 11b |
| S22 | What cleaning removes in 0.3.0 (STO-9.1 lists it and is of 0.7.0): an item past its time in the trash bin with its name claim, its place in the index and its record; records past their keeping time; a forgotten person; feeds after a snapshot; browser files of versions no longer alive | 16 |
| S23 | The "To verify" that 0.3.0 touches: which stores honor a conditional "create" after a time-out (STO-3.16); the group paths of Keycloak against `roles.shareable_groups`; the stale date of the event streams through proxies | Release |

### Issues

The rows below are the work, not the issues: they are cut finer than FLU-4.3 asks. The issues
are cut by area, as this table says: one issue for each line, its rows together, one pull
request and one run of CI. A line starts when the rows it needs are merged. No other issue is
opened for 0.3.0; a fix, a text, a check or a tool found later joins the open issue of its area.

| Area | Rows | Issue |
|---|---|---|
| CI and tools | C1, #622, #643 | Merged or in review: #622, #643 |
| CI and tools, the rest | C2, C3, C4, C6, C7, R1 | #700 (it replaces #286), once #699 is merged |
| Workspace | 1 | One issue: what every other line needs first (FLU-4.4) |
| Configuration | 2 | #610 |
| Text | 3 | #668 (it replaces #636): rows 7 and 12c need it first (FLU-4.4) |
| Signing keys and metrics | 4, 6 | Row 4 merged (#611); row 6 is #651, which the areas that record a metric need first (FLU-4.4) |
| Storage | 5a, 5b | #649 (it replaces #628) |
| Index and maintenance | 7, 8, 16 | #663 (merged as #682) holds 7 and 8, which rows 13, 14 and 16 need first (FLU-4.4); 16 is in #697 |
| Activity log | 9a, 9b, 9c | #693 (it replaces #686, #678 and #662) |
| Roles and folders | 10, 10b, 13 | #691 holds 10 and 13 (the roles and the folders), once #693 is merged; 10b is in #697 |
| Entries, the person and import | 14, 15, 18, 19 | #696, once #691, #692 and #693 are merged |
| Web door and limits | 11, 11b, 12, 12c, 19 | #692 holds 11, 11b and 12, once #689 and #693 are merged; 12c is in #693; 19 is in #696 |
| Administration routes, events and two versions | 16, 17, 20a, 20b, 21, 10b | #697, once #696 is merged, with the paired branch `spec/administration-schemas` |
| Commands, composition and measurements | 22, 23, M1, B9 | #699, once #696, #697 and #698 are merged |
| Browser components | B2, B5 | #680 (it replaces #669, #665 and #653), which every screen needs first (FLU-4.4) |
| Browser foundations | B0, B1, B3 | #671, once #680 is merged |
| Browser screens | B4, B6, B7a, B7b, B8a, B8b | #698, once #671 is merged; B9 is in #699 |

| Wave | # | Issue | Rules | Files | Depends on |
|---|---|---|---|---|---|
| 1 | C1 | `full-matrix` on every push of a pull request that is not text, in its own workflow, blocking the merge | CIN-3.12 (a check; not a 0.3.0 rule) | `.github/workflows/full-matrix.yml`, `scripts/ci/tests/test_workflows.py` | — |
| 1 | 1 | The workspace of 0.3.0: the crates `library` and `limits`; the browser module Administration; their dependencies; in the door of each module, the re-export of every folder the rows below name | ENG-2.1 (not a 0.3.0 rule) | Manifests, lock files, `crates/*/src/lib.rs`, `browser/package.json`, `browser/src/*/index.ts` | S1 |
| 2 | 2 | Configuration: the groups that can be shared with and their display names, the signing keys, the keeping times and the limits the library uses | CFG-3.8, CFG-3.23, CFG-6.1, CFG-6.2, CFG-6.7, CFG-6.8, CFG-6.10, CFG-7.1, CFG-7.7, CFG-7.10, CFG-7.14, ROL-1.5, CFG-5.15 | `crates/configuration/src/` | 1, S8, S20 |
| 2 | 3 | Text: the folding and the collation of CNV-4 | CNV-4 (not a 0.3.0 rule) | `crates/text/src/` | 1, S2 |
| 2 | 4 | Crypto: signing with `EdDSA` and `ES256`, the key set with a `kid` per key | SGN-11.1 | `crates/crypto/src/` | 1, S20 |
| 2 | 5a | Storage: name claims, the folder tree, the sequence that decides each rule over several items, the order of an act and its abandonment | STO-3.12, STO-3.13, STO-3.14, STO-3.15, STO-3.16, CON-49.1, CON-49.2, CON-49.3, CON-49.4, CON-49.5, CON-50.1, CON-50.2, CON-50.3, CON-50.4, CON-52.1, CON-52.2, CON-52.3 | `crates/storage/src/claim/`, `crates/storage/src/tree/`, `crates/storage/src/act/` | 1, S2 |
| 2 | 5b | Storage: work that one server does at a time, condemned content never named, the removal of a whole sequence, the last step of a forgotten person | STO-7.4, STO-9.6, STO-9.8, CON-53.1, CON-53.2, CON-53.3, CON-53.4, CON-53.5, CON-61.1, CON-61.2, CON-61.3 | `crates/storage/src/work/`, `crates/storage/src/removal/`, `crates/storage/src/person/forgotten.rs` | 1, S2 |
| 2 | 6 | Telemetry: the metrics of 0.3.0 (ADM-6.11, rows "From" 0.3.0) | ADM-6.4 (not a 0.3.0 rule) | `crates/telemetry/src/` | 1, S16 |
| 2 | B0 | Texts: one catalog file per screen of 0.3.0 in English and Spanish; the catalog passes `texts` (issue #373) | ENG-3.14, ENG-3.17 (not 0.3.0 rules) | `browser/src/texts/` | 1, S5, S6, S11 |
| 2 | B2 | Base components and icons of 0.3.0; the segmented control no longer crowds its labels on the phone | DSG-10.6, DSG-10.7; DSG-8, DSG-10.3 (not 0.3.0 rules) | `browser/src/base_components/`, `browser/src/icons/`, `browser/tests/end-to-end/page/` | 1, S7 |
| 2 | B3 | Server client: the calls of 0.3.0; the version of the server that answers; the test server answers folders, entries, search, activity, Administration and writes | CON-13.6 (not a 0.3.0 rule) | `browser/src/server_client/` | 1, S3, S4, S6, S8, S13, S14, S17 |
| 2 | C2 | Issue #286: lint of the browser code and the component checker, when the checker reads the stable compiler; otherwise it moves to 0.4.0 (RDM-8.2) | ENG-3.11 (not a 0.3.0 rule) | As issue #286 lists | — |
| 3 | 7 | Index: entries, folders and grants from the feeds, the texts for search and its trigrams, what the index may answer and what reads storage | STO-5.2, STO-5.4, STO-5.12 | `crates/index/src/library/` | 3, 5a |
| 3 | 9a | Activity log: the records of 0.3.0, record first, the derived outcome, refusals, reading and its filters, the limits | CON-15.1, CON-15.2, CON-15.3, CON-15.4, CON-15.5, CON-15.7, CON-15.8, CON-15.9, CON-15.10, CON-15.14, CON-15.15, CON-15.16, CON-15.17 | `crates/activity_log/src/record/`, `crates/activity_log/src/read/` | 2, 5a, S9, S18 |
| 3 | 10 | Roles: the three levels, grants that only add, the role as ceiling, the closed list of actions and `may` of a folder and of an entry, the top level, the trash bin, the administrator | ROL-2.5, ROL-3.1, ROL-3.2, ROL-3.3, ROL-3.4, ROL-3.6, ROL-9.1, ROL-9.2, ROL-9.3, ROL-9.4, ROL-9.5, ROL-9.6, CON-17.1, CON-17.2, CON-17.3 | `crates/roles/src/` | 2, 5a, S4 |
| 3 | 12 | Web door: the table of routes as CON-27 gives it for 0.3.0 and the check of each exempt route; the published contracts and tokens; the key set of Ceyx and the replacement of a key | CON-27.4, SGN-11.2 | `crates/web_door/src/routes.rs`, `crates/web_door/src/route_check.rs`, `crates/web_door/src/published/` | 2, 4, S3, S6, S20 |
| 3 | 12c | Web door: cursors and pages | CON-31.1, CON-31.2, CON-31.3, CON-31.5 | `crates/web_door/src/cursor/` | 2, 3, S9 |
| 3 | 17 | Two versions at once: each document written in the oldest version every server alive reads; the browser files of every version alive stored and served; the component that offers a reload (the step of `ceyx check` of ADM-4.4 comes with 23) | STO-11.7, ADM-8.13, ADM-4.4, CON-59.1, CON-59.2, CON-59.3, CON-60.1, CON-60.2, CON-60.3, ADM-11.1, ADM-11.2 | `crates/storage/src/bundle/`, `crates/web_door/src/application.rs`, its lines of `crates/ceyx/src/server/handlers.rs`, `browser/src/shell/reload/` | 5b, B0, B2, B3, S17 |
| 3 | B1 | Router: addresses and the History API, navigation without loading the page, "Not found" and "no permission" as one screen | NAV-1.3, NAV-16.1, NAV-16.3 | `browser/src/router/`, `browser/src/shell/Root.svelte`, `browser/src/shell/start.ts`, `browser/src/shell/properties.ts`, `browser/src/shell/notices/` | B0, B2, S5 |
| 3 | B5 | Preferences on the phone: the icons of the sessions are drawn | NAV-14 (0.2.0 rules; a defect) | `browser/src/shell/preferences/` | B2 |
| 3 | 11 | Limits: requests per person, which requests count, the wait, and the share of each server; the coverage floor of the crate | ADM-5.1, ADM-5.3, ADM-5.6, ADM-5.7 | `crates/limits/src/`, `coverage-floors.toml` | 2, 6, S21 |
| 4 | 8 | Index: snapshots, and the start without one | STO-5.5, STO-5.16, CON-54.1, CON-54.2, CON-54.3, CON-54.4, CON-54.5, CON-55.1, CON-55.2, CON-55.3, CON-55.4 | `crates/index/src/snapshot/` | 5b, 7 |
| 4 | 9b | Activity log: chains closed, days joined, the day close with its signed digest, what proves the chain, removal by whole days | CON-15.11, CON-15.12, CON-15.13, STO-8.2, STO-8.3, STO-8.4, STO-8.5, CON-57.1, CON-57.2, CON-57.3, CON-58.1, CON-58.2, CON-58.3, CON-58.4 | `crates/activity_log/src/day/`, `crates/activity_log/src/verify/` | 4, 5b, 9a, S9, S20 |
| 4 | 9c | Sign-in, sign-out and ended sessions are recorded; refusals without a session are counted | ROL-7.1 | `crates/sign_in/src/`, `crates/web_door/src/sign_in/`, `crates/web_door/src/sign_out/`, `crates/web_door/src/me/ending.rs`, its lines of `crates/ceyx/src/server/handlers.rs` | 6, 9a |
| 4 | 11b | Web door: the limit of requests applied at its place among the checks of a request, and the answer over the limit | ADM-5.2 | `crates/web_door/src/door.rs` | 11, 12, S21 |
| 4 | 13 | Library: folders: the document and what each person receives of it, the acts, `try`, personal folders (the move of an item in `try` mode and the deletion with content come with 15) | CON-17.4, CON-17.5, CON-17.6, CON-17.8, CON-17.9, CON-17.10, CON-17.11, ROL-10.1, ROL-10.2, ROL-10.3, ROL-10.4, ROL-10.5, ROL-10.6, CON-51.1, CON-51.2, CON-51.3 | `crates/library/src/folder/`, `coverage-floors.toml` | 5a, 7, 9a, 10, S3, S4, S11, S18 |
| 4 | B4 | Shell: the bars of 0.3.0: the search field of the top bar, the list of pinned items (the list of NAV-2.6; counted in B7a), More, the notice that a read was tried again after the limit (the browser part of ADM-5.2) | NAV-2.1 (a 0.2.0 rule), NAV-16.2, NAV-16.4, NAV-16.5 | `browser/src/shell/frame/` (but `screens.ts`) | B1, B3, S5, S14 |
| 5 | 15 | Library: entries: the document, addresses by `id`, names in a folder and between servers, the acts made on a state, lists, the trash bin, a folder deleted with its content, moving between folders, the limits (of CON-16.12, the acts `publish`, `restore` and `download_definition` come with their rules in 0.5.0) | CON-16.1, CON-16.2, CON-16.3, CON-16.4, CON-16.8, CON-16.9, CON-16.10, CON-16.12, CON-16.14, CON-16.21, CON-16.22, CON-16.23, CON-17.7, ROL-3.5, ROL-5.4, ROL-8.1, CON-48.1, CON-48.2, CON-48.3, CON-48.4, CON-48.5, CON-16.24 | `crates/library/src/entry/`, `crates/library/src/trash/`, the acts of `crates/library/src/folder/` that move or delete entries | 13, S3, S4, S11, S18 |
| 5 | 21 | Events: an event born in one server reaches the streams of the others; `capabilities_changed` after a change of grants or of the tree; the streams of a session ended by an administrator are closed | CON-14.4, CON-14.6, CON-14.13 | `crates/events/src/`, `crates/web_door/src/events.rs`, its lines of `crates/ceyx/src/server/handlers.rs`; the event `library_changed` and its `about` in `contracts/schemas/ceyx.event.schema.json`, its example and its test kit come on a paired specification branch (CIN-3.11), since the generated types cannot change without the code that fills them | 13, S10 |
| 5 | B6 | Home: the search field and its results, Favorites, each section with its empty line ("Recent", "Shared with me" and "To repair" come with their rules) | NAV-12.1, NAV-12.2, NAV-12.6, NAV-17.1 to NAV-17.4 | `browser/src/shell/Home.svelte`, `browser/src/shell/home/` | B4, S5, S10, S14 |
| 5 | B7a | Administration module: the view of folders: the tree, the list of the open folder in pages, the menu of an item with its pin and its favorite, the Trash bin | NAV-2.6, NAV-12.3, NAV-18.1 to NAV-18.7, NAV-20.1 to NAV-20.4 | `browser/src/administration/folders/` (but `dialogs/`), `coverage-floors.toml` | B0, B2, B3, S5, S10, S14 |
| 6 | 14 | The person: favorites and pinned items; those the person can no longer see are kept and left out (of CON-19.5, the fields `favorites` and `pinned`) | CON-19.2, CON-19.4, CON-19.11, CON-46.6, CON-46.7, CON-46.8 | `crates/storage/src/person/` (but `forgotten.rs`), `crates/web_door/src/me/`, its lines of `crates/ceyx/src/server/handlers.rs` | 7, 9c, 10, S14 |
| 6 | 16 | Maintenance: the turns of snapshots, day close, cleaning in its two phases and the monthly verification; what cleaning removes in 0.3.0 | STO-9.3, STO-9.5, STO-9.7, STO-9.9, STO-9.10, STO-11.6, CON-56.1, CON-56.2, CON-56.3 | `crates/maintenance/src/`, `coverage-floors.toml` | 5b, 8, 9b, 15, 17, S22 |
| 6 | 18 | Library: the import of a dashboard file as a draft: the file checked whole before anything is written, the limits, new identifiers, text as text, own references checked, creation all or nothing (of CON-16.11, the way `import`; the check report of EXP-7.2 comes with CON-6) | EXP-7.2, EXP-7.3, EXP-7.4, EXP-7.5, CON-1.7, CON-1.14, CON-16.13, EXP-7.7, EXP-7.8, EXP-7.9, EXP-7.10 | `crates/library/src/import/`, `fuzz/` (the target of the archive reader, its corpus, and the manifests of `fuzz/`, which are outside the workspace) | 2, 15, S13 |
| 6 | 20a | Web door: the routes of the activity log and of Administration: people, sessions of another person, personal folders unused, forgetting a person, the library and the Trash bin of everyone | ADM-1.2, ADM-3.1, ADM-3.7, ADM-3.8, ADM-3.11, ROL-8.3, CON-19.3, STO-9.4, CON-67.1, CON-67.2, CON-67.3, CON-67.4, CON-67.6, CON-67.7, CON-67.8, CON-67.9, CON-67.10 | `crates/web_door/src/activity/`, `crates/web_door/src/admin/` (but `health/`) | 5b, 9b, 9c, 10, 12, 12c, 13, 15, 21, S4, S6, S9 |
| 6 | B7b | Administration module: the dialogs of folders and entries: new folder, rename, tags, move and grants with see before doing, who can view, edit and manage, delete, recover, import | ROL-3.7, NAV-19.1 to NAV-19.10 | `browser/src/administration/folders/dialogs/` | B7a, S5, S13 |
| 7 | 10b | Capabilities of 0.3.0: `may`, the areas of Administration (`administration`), the contracts served, `design_defaults` moved to 0.7.0 | CON-12.9, CON-12.12 (not 0.3.0 rules) | `crates/web_door/src/capabilities/`, its lines of `crates/ceyx/src/server/handlers.rs`; the names of `may` and the property `administration` of `contracts/schemas/ceyx.capabilities.schema.json` come on a paired specification branch (CIN-3.11), since the generated types cannot change without the code that fills them | 10, S4 |
| 7 | 19 | Web door: the routes of folders, entries, lists and search: `on` and `try` in the body, the same answer for what does not exist and what belongs to someone else (search by the names of the model comes with CON-16.15) | CON-26.6, CON-13.4, ERR-1.5, CON-16.5 | `crates/web_door/src/library/`, the body limit of `crates/http_server/src/` if S13 needs it | 11b, 12c, 13, 15, 18, S3, S13, S18 |
| 7 | 20b | Web door: Health: the servers alive and their configurations, the size of the index, damage found | ADM-2.4, ADM-3.12, CFG-1.5, STO-5.7, CON-67.5, ADM-11.3 | `crates/web_door/src/admin/health/` | 8, 12, 16, S6, S8 |
| 7 | 23 | Commands: `ceyx activity verify`, `ceyx storage clean`, what `ceyx storage check` adds, the step of `ceyx check` of ADM-4.4 | ADM-7.1 (not a 0.3.0 rule), ADM-7.15 to ADM-7.18 | `crates/commands/src/` (but `serve.rs` and `serve/`) | 9b, 16, S12 |
| 7 | B8a | Administration module: the areas Folders and People; see before doing | ADM-1.3, ADM-1.4, ADM-3.5, NAV-15.1, NAV-15.2, NAV-15.3, NAV-15.4, NAV-15.9, NAV-15.10 | `browser/src/administration/areas/`, `browser/src/administration/people/` | B7b, S6 |
| 8 | M1 | The measurements of the library and of the index | STO-12.5, STO-12.6, STO-12.7, STO-12.9, STO-12.10, STO-12.15, STO-12.16, STO-12.19 to STO-12.23 | The measuring programs under `crates/*/examples/`, `.github/workflows/storage-load.yml`, `scripts/ci/tests/test_workflows.py`, `justfile` | 8, 15, 16, 23, S15 |
| 8 | 22 | The composition root and the version: the library, the limits, the maintenance turns, the bundles and every route of 0.3.0 wired into `ceyx serve`; in the same pull request the version becomes 0.3.0, with the tests that pin "not yet available in 0.3.0" | CON-26.7 (not a 0.3.0 rule) | `crates/ceyx/src/`, `crates/commands/src/serve.rs`, `crates/commands/src/serve/`, `crates/http_server/src/version.rs`, manifests, lock files, the tests that name the version | 9c, 10b, 11b, 12, 14, 17, 19, 20a, 20b, 21, 23 |
| 8 | B8b | Administration module: the areas Library, Activity and Health; the view of a person's own activity | NAV-15.5, NAV-15.6, NAV-15.7, NAV-15.8 (the screens of rules counted in 20a and 20b) | `browser/src/administration/activity/`, `browser/src/administration/health/`, `browser/src/administration/library/` | B8a, S6 |
| 9 | C3 | The checks `isolation` and `silence` (TST-2.5 kinds 4 and 5) and the attack cases of the routes of 0.3.0 (kind 3), on the server of 22 | TST-2.5, ENG-5.9 (checks; not 0.3.0 rules) | `.github/workflows/security.yml`, `conformance/security/`, `scripts/ci/tests/test_workflows.py` | 22, S19 |
| 9 | B9 | Shell: Folders, the Trash bin, Administration, a person's own activity and the reload offer mounted, each at its address; the items of the bars; the version of the browser package; the list of reference images of 0.3.0; the size budget of the Administration chunk | NAV-1.2, NAV-1.7, NAV-2.7 | `browser/src/shell/Root.svelte`, `browser/src/shell/frame/screens.ts`, `browser/src/shell/frame/bars.ts`, `browser/package.json`, `browser/tests/end-to-end/image/`, the size budgets | 17, 22, B4, B6, B7b, B8b |
| 10 | C4 | The check `upgrade` (TST-2.5 kind 16): 0.3.0 reads what 0.2.0 stored; both serve together, browser files included | TST-2.5 (a check; not a 0.3.0 rule), ADM-11.4, ADM-11.5 | `.github/workflows/release.yml`, `scripts/release/`, `scripts/contracts/check_contracts.py`, `scripts/ci/tests/test_workflows.py` | 22, B9, C3, S17 |
| 10 | C7 | An example in the documentation of every public item of every door, and the check that asks it | ENG-5.8 (not a 0.3.0 rule) | `scripts/ci/check_examples.py` and its test, the documentation comments of the doors | 22 |
| 11 | C6 | The map of checks brought up to date: the entries that name issues 386, 363, 364 and 382; `isolation`, `silence` and `upgrade` with their workflow, job and proving test | TST-1.8 (not a 0.3.0 rule) | `scripts/ci/enforcement.toml` | C3, C4, C7 |
| 11 | R1 | Release workflow of 0.3.0: in CI on every release a restore of the 0.2.0 backup | STO-11.11 (not a 0.3.0 rule) | `.github/workflows/release.yml`, `scripts/release/`, `scripts/ci/tests/test_workflows.py` | 22, C4 |

### Release rows

| # | Step | Who |
|---|---|---|
| R2 | The gates of CIN-4.2: `check_rule_coverage.py --version 0.3.0` passes; every check of CIN-1.4 from 0.3.0 green (`isolation`, `silence`, `upgrade`, `full-matrix` on the last commit) | Specification author |
| R3 | The reference images of 0.3.0 approved (FLU-6.5) | Maintainer |
| R4 | The manual checklist TST-2.2 signed, in Spanish and English, for the paths of the library (folders and permissions; import and find), and the pass on real phones (TST-3.4) | Maintainer, or whoever they name |
| R5 | `spec/releases/0.3.0.md`: every change of contract, default and rule; first, the new required key `keys.signing` | Specification author |
| R6 | The tag `v0.3.0` and the release, as "How a version is closed" says | Maintainer |

### When the maintainer is needed

- Each pull request: merging it, from its page (about 75 in all: this plan, some 23 of
  specification, 50 of code and the release notes; one or two minutes each).
- S1: new dependencies, if any, are in a specification pull request; merging it approves them.
- S5 and S6: the screens of the library and of Administration are new. They are written from
  the rules and the design system; the maintainer sees them as reference images in R3, and
  earlier in the preview of each pull request of a screen. Each screen issue adds its
  reference images; row B9 lists them for the check.
- R3, after row B9 (wave 9): the reference images of the screens of 0.3.0, approved together.
- R4, after wave 10: the checklist of TST-2.2 and the pass on real phones; about two hours.
- R6: the tag and the release.
- Still open from 0.2.0: its checklist of TST-2.2 for sign-in, its pass on real phones, and
  the approval of its reference images (the list of approved images is still empty).

### Open points of the specification author

- Before the plan of 0.5.0: split the check (CON-6, CON-36) by stage, so that 0.5.0 can publish
  a dashboard of KPI cards (the form of the document, then the model through Accipiter's
  catalog; the rest with the editor, 0.10.0). Until that is written, CON-16.7 and EXP-7.2 in
  0.5.0 rest on rules listed in 0.10.0. In the same plan: how the definition as a file is
  handed over in 0.5.0 (EXP-7.1), since the file routes of CON-34 are of 0.8.0; and that the
  history of 0.5.0 has no summary of changes until CON-7 enters (0.10.0).
- The measurements of row M1 confirm bounds that were designed and never measured (STO-12.6,
  STO-12.7). M1 is in wave 8 so that a miss is known before the freeze; a miss is a defect
  that the specification author brings to the maintainer with options (RDM-8.2).
- Ceyx 0.5.0 needs Accipiter 0.7.0, on 2027-01-02. Before the plan of 0.5.0 the neighbors
  are read again (RDM-9.2); if Accipiter 0.7.0 is late, the specification author
  brings the maintainer the options, with a recommendation.
- Request P-6 to Accipiter (the model editor, 0.19.0) is written and not sent. It is not
  urgent: nothing before 0.19.0 waits for it.
- The open points of WSP-1.12, before 0.19.0.
- C2 (issue #286) waits for a tool outside Ceyx; if it is not ready at the freeze it moves to
  0.4.0 without moving the date.

## How a version is closed (from the release of 0.2.0)

1. Every pull request of the version merged with every check of its head green, `full-matrix`
   included.
2. The release notes `spec/releases/X.Y.Z.md` merged on `main`.
3. `full-matrix` run on `main` at that commit, and every check of `main` green.
4. Nothing else merged; the maintainer publishes the release `vX.Y.Z` on `main` from the page
   `releases/new?tag=vX.Y.Z&target=main&title=Ceyx%20X.Y.Z`, with no description: the job
   `publish` writes the title and the notes.
5. The specification author follows the release workflow until `publish` passes.

## How the specification author works

- Subscribe at once to every open pull request, the implementers' included; every round lists the
  open pull requests first.
- Give the maintainer a link to merge only when every check of the head is green (success or
  skipped), none queued or in progress, and read its state again right before.
- After each merge: archive the session of the merged pull request, launch the sessions it
  unblocks, merge `main` into the specification branches that conflict, check the CI of `main`.
- Before asking the maintainer for any action, verify everything it needs, so it works the first
  time; give a direct link, prefilled where the page allows it.
- An outage gets one re-run of the failed jobs; a second failure is a defect.
- Run `python3 scripts/build_index.py --check` and read its exit code, never through a pipe.
- An implementation session starts with `create_session`: source
  `https://github.com/eribertocz/ceyx`, title `Ceyx #N`, the issue's branch as revision when it
  exists, and this first message: "Implement issue #N of eribertocz/ceyx with the implement-issue
  skill. Do it now. Check CI yourself after each push and do not stop until every check is green or
  you post a blocker on the issue. An outage of a runner is not a blocker: re-run the failed jobs
  once. If you need `full-matrix`, post one comment on #N with the branch name. Write no text in
  this chat, only tool calls and the final line."

## How a specification session starts

The maintainer opens a session on this repository with one message: "You are the specification
author of Ceyx. Read AGENTS.md and spec/status.md, and continue." Everything else is in this file.
Before any other work, the session reads the last release, the release notes and the roadmap of
Accipiter, Menura and Mergus, and brings RDM-9.1 and the line on the neighbors above up to date
(RDM-9.2). It then reads every comment of the `ornis` request issue #614 and answers there, reads
the dependency board eribertocz/ornis#28 and acts on every yellow or red row in which others wait
for Ceyx, keeps RDM-5 up to date, and says on #614 the same day when a promised version or date
changes (RDM-9.3).

The specification author keeps every session moving:
- Before an issue is approved, it checks its "Files" against everything the change must touch:
  the code, the generator of any generated code, the tests that mirror it, the closed lists of
  names on both sides, the coverage floors and the manifests. A path that is missing stops the
  session and costs a replacement issue (FLU-4.9).
- It approves in one pull request every issue that is ready, and it pushes to an open pull
  request of its own only to fix it, never while that pull request's checks run.
- It answers every blocker at the check-in in which it reads it, every 10 minutes at most, and
  starts the replacement session at once.

## Waiting for the maintainer

- The pull request of `spec/approve-610-611` (approves rows 2 and 4 and #613), once its checks are
  green.
- The checklist of TST-2.2 for sign-in and the pass on real phones (release row R4 of 0.2.0),
  by the maintainer or someone they name.

## Requests to other modules (in `drafts/`, sent only by the maintainer)

| Request | To | State |
|---|---|---|
| P-1 How a metric adds, in the catalog (RDM-5.3) | Accipiter | Written, not sent |
| P-2 Window calculations, member groups, statement rows, irregular hierarchies (RDM-5.7) | Menura, through Accipiter | Written, not sent; to rewrite first: windows are released (Menura 1.5.0) and statement rows are planned (Menura 1.9.0); member groups and irregular hierarchies remain |
| P-3 Structured filters (RDM-5.8) | Menura | Written, not sent; the escape in `LIKE` is no longer asked (Ceyx uses `CONTAINS`, CON-3.23) |
| P-4 Host contracts: sandboxed frame, request relay, signed statement (RDM-5.11) | Mergus | Written, not sent; to be brought in line with CON-22.3 and CON-22.11 before sending, and to add that the host chooses the language and that pieces use Ceyx's token names |
| P-5 The needs of RDM-5.17 to RDM-5.30 that are still open (RDM-5.21 and RDM-5.24 are answered) | Accipiter | Not written |
| P-6 The model editor: validate and compare a draft model without registering it; the tables and columns a person may use; the administration acts with the person's token (RDM-5.32, RDM-5.33) | Accipiter | Written, not sent; for Ceyx 0.19.0 |

## Review mockups (the maintainer's, outside the repository)

Linked at the end of each file of `spec/interface/`.
