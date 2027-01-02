# Status

The plan of the version in course, that of the next one, and the state of each of its rows. The hand-over is
`.claude/handoff.md` and the recipe `.claude/lessons.md` (FLU-14).

## Plan of 0.5.0 (approved 2026-12-28: wave 1 is on `main`, wave 2 is being built since 2026-12-29)

Needs Accipiter 0.9.0 or later (RDM-4.4), released. Theme: First figure (RDM-2). 269 rules, with those its open branches bring
(`coverage/0.5.0.md`). At the end a person publishes an imported dashboard of KPI cards and opens it,
and every figure on it has a verified receipt.

Twenty issues, one for each area, medium or large (FLU-4.3). A screen starts after the maintainer's
yes to its sketch (FLU-6.6), so the sketches come first and hold no other area.
The text of each issue is in `drafts/issues-0.5.0/`, one file for each row, until the issue exists.
Wave 1: Shapes #884 (merged, #875; it replaced #859 and #870, whose "Files" missed paths), Laboratory of speed #872 (merged, #883; it replaced #860), CI #861 (merged, #871), Identity #868 (merged, #873; it replaced #862, whose "Files" missed four paths).
The two measures #858 are merged (#867) and `main` is green.
Wave 2: Accipiter client #907 (merged, #906; it replaced #888 and #876), Receipt check #895 (it replaces #877), Delivery #901 (it replaces #878 and #892), Overload #887 (it replaces #879), KPI card #880, Sign-in
that explains itself #881. All six started on 2026-12-29 and are merged but #880, whose card (#893) is built, green and approved by the maintainer on 2027-01-02: it merges after #924 repairs `main`.
Wave 3: Planner #910 (merged, #913; it replaced #897, which had no form for the several queries of a card), Viewing #922 (merged, #920; it replaced #921, #915 and #898, whose "Files" missed paths), Publishing #909 (it replaces #904 and #899, which had no contract for what it sends, receives and stores; its pull request is #912), The folder trees #900 (after #880). Each starts when what it depends on is merged. #914 repaired `main`, red after #913, and #924 repairs it again: the limit of the laboratory of speed.
Every rule of the coverage is in one of them, and those of one wave share no file (FLU-4.4).
On 2026-12-25 the maintainer approved, as the least each screen must reach, the sketch of the
dashboard with figures (the KPI card, its states, the receipt, the windows to publish and of the
history) and the one of the folder trees, and on 2026-12-29 that of the thumbnails; all ask for a finish
above the sketch (UXQ-6.4).

| Wave | Area | Rules, by chapter | Size | Depends on |
|---|---|---|---|---|
| 1 | Shapes: the contracts of a call and its answer, the new crates and browser modules with their doors, the keys of the configuration | CON-1, the fields of CON-9 and CON-10, CON-13, CON-32 (frames), CFG | Large | Release of 0.4.0 |
| 1 | Laboratory of speed: fixtures, the test implementation of Accipiter, the three kinds of test | PRF-2, PRF-7 | Large | Release of 0.4.0 |
| 1 | CI: every program from outside checked before it runs, `wrangler` first, by `npm ci` from its `package-lock.json`; the signature of the list of `ornis` that the SHA-256 in use came from, verified and written beside it; no check repeated on `main` for a tree that already passed; the checks an edit of a description starts again | ENG-7.5, REL-1.9, CIN-3.6, CIN-3.17 | Medium | Release of 0.4.0 |
| 1 | Identity of Ceyx: the logo and its files, the indigo and the grays, the chart palette, the logo that says "wait", every reference image drawn again | IDY, DSG-2.3, DSG-2.6, DSG-3.1, NAV-13.4, NAV-1.8 | Large | Release of 0.4.0 |
| 1 | The two measures 0.4.0 left above their bound: a start with 100 000 items that reads each body once, and the first press of the menu "More" | STO-12.7, PRF-8.5, TST-1.3 | Medium | Release of 0.4.0 |
| 2 | Accipiter client: calls, limits of time, retries, errors that keep their name, tickets | SGN-5.7, PRF-4, PRF-5, ERR-3, ADM-4, ADM-6 | Large | Shapes, Laboratory of speed |
| 2 | Receipt check: signature, fingerprint, the end of a stream | RCT-1, RCT-2, PRF-3 (server) | Large | Shapes, Laboratory of speed, CI |
| 2 | Delivery and the catalog of a person | ROL, SGN-6, CON-12, CON-16.15, CON-16.16, DSG-9 | Medium | Shapes |
| 2 | KPI card and its sheet | KPI, UXQ-3, DSG-4 | Large | Shapes, Identity |
| 2 | Sign-in that explains itself: why it was refused, for the person and for who runs the server | SGN-12 (asked by `ornis`, #614) | Medium | Release of 0.4.0 |
| 2 | Overload: what is refused first, and the queue of each person | ADM-5, PRF-6 (maximums, the queue of each person) | Medium | Shapes |
| 3 | Planner: from the asks of a screen to the fewest queries, and what Ceyx calculates | CON-9 (parts, dates), CON-10 (calculated), KPI (queries) | Large | Accipiter client, Delivery |
| 3 | Viewing: the opening, the call, readiness, new data | CON-9 (opening), CON-14, STO-7.9, SGN-5.2, SGN-5.6, PRF-6 (session), ADM-6.16 | Large | Accipiter client, Receipt check, Delivery, Overload |
| 3 | Publishing: the first stages of the check, versions, restore, the definition as a file | CON-16, ROL-5, EXP-7, CON-14 (events) | Large | Delivery |
| 3 | The folder trees of Folders and of Administration: an arrow that is easy to see and press, a level that opens softly, thin guide lines; Administration gets the arrow and one button to close or open all (its sketch was approved on 2026-12-25) | NAV-18.1, NAV-21.10, DSG-10.3 | Medium | Identity, KPI card |
| 4 | Dashboard screen: the eight states, the header of a panel, the receipt in plain words | DSH-5, DSH-6, RCT-3, ERR-5, NAV, PRF-3 (browser), SGN-4.11 | Large | Viewing, Planner, KPI card, its sketch |
| 4 | Library screens: publish, history, thumbnails, recents | NAV-12, CON-16, CON-19.5 | Medium | Publishing, The folder trees, its sketch |
| 4 | One form (#864): the code kept only for older versions deleted, `open_groups` out of `ceyx.person`, and the line of the file in each refused key (D-44) | CFG-1.10, RDM-8.14 | Medium | Viewing |
| 5 | Simple at first sight: the walk counts what a screen shows, and the screens that exist are counted and corrected | UXQ-7 | Medium | Dashboard screen, Library screens |
| 5 | The whole path against a real Accipiter, and its records | PRF-7.8, PRF-8, the walks (UXQ-1) | Medium | Every area before it |

## Plan of 0.4.0 (approved 2026-12-23, released 2026-12-27)

Needs `ornis-delivery` of `ornis` 0.2.0, released; no version of Accipiter beyond 0.2.0, released.
Theme: Delivery (RDM-2). Target date: 2026-12-29 (estimate), or five days after the approval of
this plan if that is earlier (RDM-8.2). 66 rules (`coverage/0.4.0.md`), most in chapters 28
(`behavior/delivery.md`) and 29 (`interface/excellence.md`), and the records and chaos of `engineering/records.md`.

What a person can do at the end: install, upgrade, back up and move Ceyx with `ornis`, every file
verified by its signature; sign in with the provider of either of two companies; know on every
screen when nothing can be saved. What the maintainer gets: published measurements that no version
may worsen, and a server broken on purpose every night.

Quality bar: `ornis-delivery check` with exit code 0 on every file; one attack case for each way of
mixing two issuers; the images of the Sign-in screen with 2 and 8 issuers, of the read-only line and of
every screen with its new finish (DSG-11), approved by the maintainer (FLU-6.5); every screen passes its walk (UXQ-1), from this version on; every bound of PRF-8.4 and PRF-8.5 measured.

Thirteen issues, one for each area, medium or large (FLU-4.3): one session, one pull request each.

| Wave | Area | Issue | Rules | Size | Paired branch | Depends on |
|---|---|---|---|---|---|---|
| 1 | Configuration | #816 (replaces #799) | REL-3 | Large | — | Release of 0.3.0 |
| 1 | Release | #773 | REL-1, REL-2.1 to REL-2.3, REL-2.5 | Large | — | Release of 0.3.0 |
| 1 | Records and chaos | #796 (replaces #777) | PRF-8, PRF-9, UXQ-5.3, UXQ-6.2 | Large | — | Release of 0.3.0 |
| 1 | Repairs of the chaos | #801 | STO-5.9, CON-15.4 | Medium | `spec/log-and-feeds` | Release of 0.3.0 |
| 1 | Checks of the code | #793 (replaces #778) | ENG-3.3, ENG-3.11, ENG-5.8 | Medium | `spec/browser-lint` | Release of 0.3.0 |
| 1 | Finish of the interface | #824 (replaces #809) | DSG-11, DSG-12, the finished screens, UXQ-5 and UXQ-6 but UXQ-5.3 and UXQ-6.2 | Large | `spec/depth` | Release of 0.3.0 |
| 2 | Commands and logs | #803 (replaces #774) | REL-4, REL-2.4, STO-5.17 | Medium | — | #816 |
| 2 | Sign-in | #819 (replaces #804) | REL-5 | Large | `spec/delivery-contracts` | #816 |
| 2 | Screens | #810 (replaces #776) | REL-6, UXQ | Large | `spec/delivery-contracts` | #816, #824 |
| 3 | Observability | #805 | ADM-6.4, ADM-6.8 to ADM-6.15, CON-33.4 | Medium | — | #803, #801 |
| 3 | Storage and library at size | #830 (replaces #806) | STO-3.13, STO-11.17, CON-17.9, PRF-8.4 | Medium | `spec/at-size` | #801, #803, #796 |
| 3 | CI and release | #846 (replaces #807) | CIN-3.19, CIN-4.2 | Medium | — | #773, #793, #796 |
| 3 | Every part fits on a tablet and a phone | #848 | UXQ-1.5, DSG-10.3, DSG-10.4, NAV-14.3, NAV-21.1 | Medium | — | #843 |
| 3 | Records on any runner | #832 | PRF-8.3 | Medium | — | #796, #830 |
| 3 | Fluidity | #843 (replaces #822 and #838) | PRF-8.5, UXQ-1.3, UXQ-5.3, UXQ-6.2 | Medium | — | #824, #810, #796 |

**The plan was approved on 2026-12-23**, with up to five sessions at once. The maintainer chose the
visual direction "Depth" (DSG-12) and asked for the finish to go beyond the sketch: UXQ-5 (how it
moves and feels) and UXQ-6 (how it is made). #772, #773, #777 and #778 started on
2026-12-23; #816, #796, #793, #824 and #810 replace #799, #777, #778, #809 and #776, with files
they needed.
#801 repairs four defects of 0.3.0 that the nights of chaos found.
#805 sends the metrics and the traces that no version ever sent, found while building #803.
#822 closes the open defects of PRF-8.6 in the browser.

**Sketches (FLU-6.6), all of kind Final, approved by the maintainer on 2026-12-23 as the least the
screens must be:** 25 on one page: every screen of 0.2.0 and 0.3.0 in the chosen direction (#779), the
Sign-in screen with several issuers and the read-only notice (#810). Their rules are on
`spec/depth`.

The numbers in `.github/approved-issues.txt` enter with the pull request of this plan (FLU-4.9);
#776 and #779 enter it with the pull request that says their final sketches were approved.

What costs a date: nothing. The records and chaos (#796) run beside the rest, from the first day,
and add at most 2 minutes to a pull request; the nightly run grows by about 90 minutes.

## Plan of 0.3.0 (presented 2026-12-19, released 2026-12-23)

Theme: the library (RDM-2). Target date: 2026-12-24, with the freeze on 2026-12-24 (RDM-8.2,
RDM-8.5). 311 rules (`coverage/0.3.0.md`), each named by exactly one row below; a script on a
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
| CI and tools, the rest | C3, C4, C6, R1 (C2 and C7 moved to 0.4.0) | #757 (replacing #700, which replaced #286, and adding CIN-3.13), once #782 is merged |
| Workspace | 1 | One issue: what every other line needs first (FLU-4.4) |
| Configuration | 2 | #610 |
| Text | 3 | #668 (it replaces #636): rows 7 and 12c need it first (FLU-4.4) |
| Signing keys and metrics | 4, 6 | Row 4 merged (#611); row 6 is #651, which the areas that record a metric need first (FLU-4.4) |
| Storage | 5a, 5b | #649 (it replaces #628) |
| Index and maintenance | 7, 8, 16 | #663 (merged as #682) holds 7 and 8, which rows 13, 14 and 16 need first (FLU-4.4); 16 is in #746 |
| Activity log | 9a, 9b, 9c | #708 (it replaces #708, #686, #678 and #662) |
| Roles and folders | 10, 10b, 13 | #712 (replacing #691) holds 10 and 13 (the roles and the folders); 10b is in #746 |
| Entries, the person and import | 14, 15, 18, 19 | #737 (replacing #732, #728, #714 and #696; with the paired branch `spec/library-trash`) |
| Web door and limits | 11, 11b, 12, 12c, 19 | #722 (replacing #713 and #692) holds 11, 11b and 12; 12c is in #708; 19 is in #737 |
| Administration routes, events and two versions | 16, 17, 20a, 20b, 21, 10b | #746 (replacing #744 and #716, which replaced #703), once #737 is merged, with the paired branch `spec/administration-schemas` |
| The index at its size, and its measurements | M1 | #765 (replacing #763), in parallel with #780 |
| Commands and composition | 22, 23, B9 | #780 (replacing #769, #762, #760, #756 and #699), once #746 and #752 are merged, beside #758, whose areas it mounts |
| The server and its store | (rules of 0.1.0) | #782 (it replaces #770 and #768), with the paired branch `spec/list-limits`: the hourly proof (STO-4.2), the read-only mode (ADM-6.6), and the lists and the trash bin at their limits |
| Browser components | B2, B5 | #680 (it replaces #669, #665 and #653), which every screen needs first (FLU-4.4) |
| Browser foundations | B0, B1, B3 | #726 (replacing #717, which replaced #671; with the return of the focus of `Dialog`; the calls of the paired contracts are in #716) |
| Browser screens | B4, B6, B7a, B7b, B8a, B8b, B8c | #752 (replacing #747, #738, #734, #731 and #698); the areas People, Activity and Health and the personal folders (B8c) are in #758 (replacing #749), in parallel with #780, which mounts them (B9) |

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
| 2 | C2 | Moved to 0.4.0 on 2026-12-22 (RDM-8.2): `typescript-eslint` 8.77.0 refuses `typescript` 7 and `svelte-check` 4.8.2 reads it only as an experiment. Issue #286: lint of the browser code and the component checker, when the checker reads the stable compiler; otherwise it moves to 0.4.0 (RDM-8.2) | ENG-3.11 (not a 0.3.0 rule) | As issue #286 lists | — |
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
| 4 | 13 | Library: folders: the document and what each person receives of it, the acts, `try`, personal folders (the move of an item in `try` mode, the deletion with content and the folder of a forgotten owner come with 15) | CON-17.4, CON-17.5, CON-17.6, CON-17.8, CON-17.9, CON-17.10, CON-17.11, ROL-10.1, ROL-10.2, ROL-10.3, ROL-10.4, ROL-10.5, CON-51.1, CON-51.2, CON-51.3 | `crates/library/src/folder/`, `coverage-floors.toml` | 5a, 7, 9a, 10, S3, S4, S11, S18 |
| 4 | B4 | Shell: the bars of 0.3.0: the search field of the top bar, the list of pinned items (the list of NAV-2.6; counted in B7a), More, the notice that a read was tried again after the limit (the browser part of ADM-5.2) | NAV-2.1 (a 0.2.0 rule), NAV-16.2, NAV-16.4, NAV-16.5 | `browser/src/shell/frame/` (but `screens.ts`) | B1, B3, S5, S14 |
| 5 | 15 | Library: entries: the document, addresses by `id`, names in a folder and between servers, the acts made on a state, lists, the trash bin, a folder deleted with its content, a folder in the trash bin in the tree (`trash` of CON-50.3, with a paired specification branch), the personal folder of a forgotten owner, moving between folders, the limits (of CON-16.12, the acts `publish`, `restore` and `download_definition` come with their rules in 0.5.0) | CON-16.1, CON-16.2, CON-16.3, CON-16.4, CON-16.8, CON-16.9, CON-16.10, CON-16.12, CON-16.14, CON-16.21, CON-16.22, CON-16.23, CON-17.7, ROL-10.6, ROL-3.5, ROL-5.4, ROL-8.1, CON-48.1, CON-48.2, CON-48.3, CON-48.4, CON-48.5, CON-16.24 | `crates/library/src/entry/`, `crates/library/src/trash/`, the acts of `crates/library/src/folder/` that move or delete entries | 13, S3, S4, S11, S18 |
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
| 10 | C7 | Moved to 0.4.0 on 2026-12-22 (RDM-8.2): `check_examples.py` over every crate finds 736 public functions without an example. An example in the documentation of every public item of every door, and the check that asks it | ENG-5.8 (not a 0.3.0 rule) | `scripts/ci/check_examples.py` and its test, the documentation comments of the doors | 22 |
| 11 | C6 | The map of checks brought up to date: the entries that name issues 386, 363, 364 and 382; `isolation`, `silence` and `upgrade` with their workflow, job and proving test | TST-1.8 (not a 0.3.0 rule) | `scripts/ci/enforcement.toml` | C3, C4, C7 |
| 11 | R1 | Release workflow of 0.3.0: in CI on every release a restore of the 0.2.0 backup | STO-11.11 (not a 0.3.0 rule) | `.github/workflows/release.yml`, `scripts/release/`, `scripts/ci/tests/test_workflows.py` | 22, C4 |

### Release rows

| # | Step | Who |
|---|---|---|
| R2 | The gates of CIN-4.2: `check_rule_coverage.py --version 0.3.0` passes; every check of CIN-1.4 from 0.3.0 green (`isolation`, `silence`, `upgrade`, `full-matrix` on the last commit) | Specification author |
| R3 | The reference images of 0.3.0 approved (FLU-6.5): approved on 2026-12-22 as functional and provisional (#779) | Maintainer |
| R4 | Moved to 0.4.0 on 2026-12-22, and said so in the release notes. The manual checklist TST-2.2 signed, in Spanish and English, for the paths of the library (folders and permissions; import and find), and the pass on real phones (TST-3.4) | Maintainer, or whoever they name |
| R5 | `spec/releases/0.3.0.md`: every change of contract, default and rule; first, the new required key `keys.signing` | Specification author |
| R6 | The tag `v0.3.0` and the release, as "How a version is closed" of `.claude/lessons.md` says | Maintainer |
