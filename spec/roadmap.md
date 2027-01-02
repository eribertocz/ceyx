# 21. Roadmap

The order in which Ceyx is built, from 0.1.0 to 1.0.0: what enters each version, what it needs
from Accipiter, and the gates a version must pass. It applies D-6 (complex features have
their own versions), D-7 (premium everywhere), D-8 (the maintainer approves each milestone
and each issue before work starts) and D-27 (hosting is part of 1.0).

## RDM-1 Principles

- **RDM-1.1.** Semantic versioning (RDM-8). Before 1.0.0 a minor version may change the contracts
  (RDM-8.14); at 1.0.0 they are frozen (CON-1.3).
- **RDM-1.2.** A version is released only when all its gates pass in CI (RDM-3).
- **RDM-1.3.** Every version leaves something a person can use end to end. No version
  delivers half a function; what does not exist yet answers "not yet available" with the
  version that brings it.
- **RDM-1.4.** Security and the receipt are never postponed: from the first version that
  shows a figure (0.5.0), every figure has a verified receipt (RCT-1.1), and no version
  relaxes a rule of sign-in, isolation or silence to arrive sooner.
- **RDM-1.5.** Quality is never postponed either (D-7): a version closes with its quality
  bar met, not with a list of things to polish later.
- **RDM-1.6.** One version, one theme. A complex feature never shares a version with
  unrelated work (D-6).
- **RDM-1.7.** Ceyx is built against what Accipiter has published and tested with a test
  implementation of its contracts; a version is released only after its tests pass against
  the real Accipiter version it names (4.5).
- **RDM-1.8.** The order of the versions does not change without the maintainer's approval.
- **RDM-1.9.** A version that turns out to need more work than one theme is split into two
  versions before it starts; it is never delivered in part.

## RDM-2 Path to 1.0.0

| Version | Theme | What enters | Specification | Needs Accipiter | At the end a person can | Target date |
|---|---|---|---|---|---|---|
| 0.1.0 | Foundations | Repository, CI, architecture rules and doors, contracts with schemas, examples and test kit, configuration and `ceyx check`, storage and its measurement (STO-12) | 8, 9, 11.1, 11.8, 13, 19 (part), 22 to 24, 26 (deterministic budgets), 27 (part) | — | Validate contracts and a configuration; storage proven under load | Released 2026-12-12 |
| 0.2.0 | Sign-in and frame | Sign-in, sessions, roles, sign-out; the application frame, the design system and its tokens, languages, light and dark, error screens, health checks | 12, 10.1, 10.4 (frame), 20 | — | Sign in and move around an empty Ceyx | Released 2026-12-18 |
| 0.3.0 | Library | Folders and grants, personal folders, entries and their drafts, the import of a dashboard file as a draft, the trash bin, search by name and text, favorites and pinned items, the activity log with its signed daily digest, the Administration screen for them, the limit of requests, maintenance | 2, 11.6, 11.5 (activity), 19 (part) | 0.2.0 | Organize folders, share them with groups, import dashboards as drafts and find them | Released 2026-12-23 |
| 0.4.0 | Delivery | Releases under the delivery contract C6 1.0 of `ornis` (#614): archives, the image also in a registry, checksums, signature bundles, bills of materials with licenses, the release sheet and its check by `ornis-delivery`; a program that runs on Linux systems from glibc 2.34; the commands `version`, `probe` and `backup verify`; every line of the server a JSON log line; the configuration keys that C6 binds, with several issuers in `identity.issuers`, a change of the configuration announced here (RDM-8.8); several identity providers at once; the read-only notice on every screen; published records that never get worse, and nightly chaos | 28 (`behavior/delivery.md`), 26 (`engineering/records.md`) | 0.2.0 | Install, upgrade and back up Ceyx with `ornis`, every file verified by its signature, and sign in with either of two companies' providers | Released 2026-12-27 |
| 0.5.0 | First figure | Accipiter client, planner for values, panel request and result, receipt checks, KPI card, the eight panel states, the receipt in plain words; Delivery, the first stages of the check, publish, history and restore, the definition as a file, thumbnails, recents; the identity of Ceyx: logo, indigo scale and the logo that says "wait" (chapter 30) | 8.3, 8.4, 11.4, 17 (part), 10.3, 10.5 (states, receipt), 2 (part) | 0.8.0 | Publish an imported dashboard of KPI cards and open it with verified receipts | 2027-01-03 (estimate) |
| 0.6.0 | Chart engine | Own engine; bar, line, area, pie, table view; every quality rule and motion rule with image tests | 14 (part), 10.6 | 0.7.0 | Read dashboards with the core charts at full quality | 2027-01-08 (estimate) |
| 0.7.0 | The dashboard | Layout and sizes, the four navigation layouts, groups, the single-page rules, sessions and "new data", "see as of", view state in the address, command palette, screen mode, print | 10.2, 10.4, 11.4 (view state) | 0.7.0 | Use a complete dashboard as a reader | 2027-01-13 (estimate) |
| 0.8.0 | Receipt and export | Verify online, compare, receipt of the dashboard; "What changed"; CSV and Excel export | 17, 18 (part), 25 | 0.7.0 | Prove and take away any figure | 2027-01-18 (estimate) |
| 0.9.0 | Filters | Every control, the four scopes, chips, reach in view, cascades, personal views | 10.5 (filters), 11.2 (filters) | 0.7.0 | Filter any dashboard and save views | 2027-01-23 (estimate) |
| 0.10.0 | Editor I | Catalog, building a panel, suggestion, canvas, properties, structure, edit operations, undo, draft safety, the complete check; read-only model explorer | 10.8 (part), 10.10, 11.2, 11.3, 11.9, 11.10, 14 (suggestion) | 0.7.0 | Build and publish a dashboard | 2027-01-28 (estimate) |
| 0.11.0 | Pivot table | The whole of the pivot table: structure, totals, blocks, order, format, selection, Excel with structure | 10.7 (table), 15 (PVT-1 to PVT-5, PVT-7) | 0.11.0 | Analyze very large tables | 2027-02-02 (estimate) |
| 0.12.0 | Drill and cross-filter | Drill in its three ways, path, "break down by", linked panels, breakdown tree; cross-filter; exploration without saving | 10.7 (drill), 10.9, 15 (PVT-6) | 0.11.0 | Go from a figure to its detail anywhere | 2027-02-07 (estimate) |
| 0.13.0 | Chart catalog II | Combined, scatter, waterfall, bullet, slope, rank over time, heatmap, calendar, treemap, funnel, flow, radar, small multiples; notes on charts | 14 | 0.11.0 | Use the whole chart catalog | 2027-02-12 (estimate) |
| 0.14.0 | Maps | Regions, points, density, flows; base map and boundaries; starter pack | 16 | 0.11.0 | See data on maps | 2027-02-17 (estimate) |
| 0.15.0 | Editor II and programs | Library of panels, choices for the reader, conditions, buttons, detail window by the author, "see the states", speed, patterns, the chart palettes (DSG-3.10, DSG-3.11), add by typing; the program door, intents and proposals; Parquet export | 10.8 (rest), 11.2 (intent), 11.3 (propose), 12 (programs), 18 (rest) | 0.11.0 | Build advanced dashboards, by hand or through a program | 2027-02-22 (estimate) |
| 0.16.0 | Public and phone | Public links end to end; the phone experience of every screen | 2.6, 11.6 (links), 12 (public), 10.x (phone) | 0.11.0 | Share with the public; read on a phone | 2027-02-27 (estimate) |
| 0.17.0 | Host | Pieces of other modules mounted in the frame: manifest, messages, tokens, search, references, the signed statement | 11.7 | 0.11.0 | Use Mergus's screens inside Ceyx | 2027-03-04 (estimate) |
| 0.18.0 | Alerts and subscriptions | Alerts on a KPI value under the person's own filters and scheduled subscriptions to a dashboard or a personal view, by email through the company's mail service; every figure sent with its verified receipt and only to the person whose identity ran it; the screen to pause and delete them; the mail service in Administration and `ceyx check`. No image or PDF of the dashboard (4.2) | Its own chapter, written before it starts (RDM-2.2) | 0.11.0 | Be told when a figure crosses a threshold; get a dashboard by email on a schedule | 2027-03-09 (estimate) |
| 0.19.0 | Workspace and model | The workspace (10.11), the one screen where a project is written: its explorer, editors in tabs, problems and status bar; the model editor (6.9): OSSIE drafts on the drafts and history of the library, as text and as a diagram, validated by Menura through Accipiter, reviewed and published through Accipiter | 6.9, 10.11 | The version that answers RDM-5.32 | Write the model without editing YAML by hand, beside the dashboards and the transformations | 2027-03-14 (estimate) |
| 0.20.0 | Assistant | What a person and an assistant do together on one screen, open to any hosted module (#828): point at a mark and ask, with marks in return; a live chart of Ceyx inside the answer of a piece, after the trial that decides how it is drawn; the signals of a module beside a figure; the assistant present in a draft, its changes seen as they arrive, stopped at once and undone together | Its own chapter, written before it starts (RDM-2.2) | 0.11.0 | Ask about what one points at, and work with an assistant on the same dashboard | 2027-03-19 (estimate) |
| 0.21.0 | Whole platform | The acts that only a person decides, done by a program with the signature of that person, off until the administrator turns it on (#828); reading Administration by program; the screens to operate Accipiter; the tray "For you" with what waits for the person in every module | Its own chapter, written before it starts (RDM-2.2) | 0.12.0 | Operate the platform from one place, and sign what another did for one | 2027-03-24 (estimate) |
| 0.22.0 | Hardening | Every speed target measured, full accessibility review, injected failures, upgrade from every earlier version, security review | 4 (speed), 24, 26, 27 | 0.11.0 | Release candidate | 2027-03-29 (estimate) |
| **1.0.0** | — | Nothing new. Every gate; contracts frozen | — | 1.0.0 | **Ceyx 1.0** | 2027-04-03 (estimate) |

- **RDM-2.1.** Exactly which rules enter each version is its coverage scope
  (`spec/coverage/<version>.md`), which is the authority: every rule enters exactly one
  version.
- **RDM-2.2.** Before each version starts, the specification author presents it to the
  maintainer: what it delivers, its quality bar (reference images to approve, FLU-6.5), its issues
  (D-8). Its first line names the version of each module it depends on that it needs, and
  whether that version is released, as read by RDM-9.2 on that day (for example: "needs
  Accipiter 0.8.0, not released"). Work starts only after approval.

## RDM-3 Gates

| Gate | Checkable criterion | Since |
|---|---|---|
| Conformance | Every rule in the version's scope has a passing test that names it; every row of the "Test cases" tables is a passing test | 0.1.0 |
| Contracts | Every example meets its schema; the test kit passes; a changed schema raised its version; every example of earlier versions is still read (CON-1.15) | 0.1.0 |
| Security | Sign-in attack cases, requests from other sites, isolation between people, silence ("not found" equals "someone else's"), nothing secret in logs | 0.2.0 |
| Receipt | No figure reaches a screen or a file without a verified receipt; tested with a wrong signature, a changed value and Accipiter's keys unreachable | 0.5.0 |
| Quality bar | The reference images of the version approved by the maintainer (FLU-6.5); image tests against them; every rule of 10.x in scope has its test | 0.2.0 |
| Excellence | Every screen of the version passes its walk (UXQ-1): nothing jumps, every press answers in time, one look, few presses; from 0.5.0 every screen is simple at first sight (UXQ-7) and every component passes its sheet (UXQ-3), and from 0.10.0 the editor its budgets (UXQ-4) | 0.4.0 |
| Accessibility | Automatic checks without findings; keyboard tests of every function; the manual checklist of WCAG 2.2 AA signed for the version | 0.2.0 |
| Speed | The budgets of PRF-1 that apply, tested in the three kinds of PRF-7 on the reference machines of PRF-2 | 0.5.0 |
| Parity | Every editor function has a case that builds the same result from the definition alone; browser and program door give the same answers | 0.10.0; doors from 0.15.0 |
| Real neighbors | The suite passes against the real Accipiter version named, Keycloak and Ory Hydra, and a real object store | 0.2.0 |
| Compatibility | Version N+1 reads the storage and the documents of N; N and N+1 serve together | 0.3.0 |
| Platforms | The server builds and passes on the four platforms; the browser application passes on the last two versions of Chromium, Firefox and Safari | 0.1.0; browsers from 0.2.0 |

## RDM-4 What a version leaves out

- **RDM-4.1.** Before 1.0.0, a function that does not exist yet answers
  `CYX_NOT_YET_AVAILABLE` with its version in `available_in` (CON-13.9; over HTTP the route
  names the function, CON-26.7), and the interface does not offer it.
- **RDM-4.2.** A function is delivered in a smaller form only if that form meets every rule
  that applies to it. Never a looser rule.
- **RDM-4.3.** Until the Accipiter version that brings a call is adopted, Ceyx uses the form
  below. Each form obeys every rule; it is only slower or says less. The planner hides the
  difference behind one interface (8.3), so adopting the call changes no dashboard.

| Call of Accipiter (its version) | Form until then |
|---|---|
| Batch (0.11.0) | The queries of a screen go one by one, within the person's limits as capabilities state them, each with its receipt |
| Check and estimate (0.11.0) | Validity from the catalog and "what can be combined"; the cost is shown as "not known", never invented |
| Pages (0.11.0) | A table asks only what one query answers within Accipiter's limits; above them it refuses with the limit and offers a filter (PRI-1). The pivot table enters with pages |
| Background jobs (0.11.0) | An export is built from one query within the limits; a larger one is refused with the limit until background jobs exist. Alerts and subscriptions (0.18.0) are not offered: they require Accipiter 0.11.0 or later |
| Idempotency key (0.11.0) | A request whose answer was lost is asked again as a new request |

- **RDM-4.4.** From Ceyx 0.5.0, the first version that shows a figure, Ceyx needs Accipiter
  0.9.0 or later, the first with the query form of Menura 1.7.0, the only one Ceyx writes: sessions, the cache, the catalog, values, freshness and capabilities all
  exist, so Delivery, the session and the receipt are never applied in a looser form. Ceyx
  0.2.0 calls no Accipiter: it asks the identity provider for tokens whose audience names
  Accipiter (SGN-5.1), and they are first checked against Accipiter in 0.5.0 (SGN-5.2). Ceyx
  0.3.0 needs only Accipiter's identity (0.2.0): it shows no data. Public links
  (0.16.0) need Accipiter's external lane (0.9.0). Alerts and subscriptions (0.18.0) need
  Accipiter's jobs (0.11.0) and the scope `accipiter:background` (RDM-5.38 to RDM-5.41). The
  model editor (0.19.0) needs the Accipiter version that answers RDM-5.32, and the scope
  `accipiter:admin` for whoever publishes a model (RDM-5.33).
- **RDM-4.5.** Before a person's token exists, the Accipiter version Ceyx expects comes from
  the configuration and Accipiter's readiness answer proves only that it can be reached.
  Capabilities are read with the first valid token of a person, and per person for what
  depends on the person (functions, limits).

## RDM-5 What Ceyx needs from others

| # | From | What | For | Until then |
|---|---|---|---|---|
| RDM-5.1 | Accipiter | The version of each row of RDM-2; 1.0.0 for Ceyx 1.0.0 | Everything that shows data | RDM-4.3 |
| RDM-5.2 | Menura, through Accipiter | Stable `id` and `business` data of items (Menura 1.5.0, released; in the catalog from Accipiter 0.7.0, "Discover", as the board of the platform (ornis#28) gives it) | Renames without breaks; unit, owner, certification | Matched by name; values absent |
| RDM-5.3 | Menura, through Accipiter | How a metric adds, in the catalog (planned for Menura 1.9.0, 2026-12-31; in Accipiter 0.10.0 only if that release comes before it) | Part-of-whole charts that state it | Totals are their own query; a part-of-whole chart warns (CHT-1.4) |
| RDM-5.4 | Menura, through Accipiter | Subtotals of several levels in one request (Menura 1.8.0, released on 2026-12-26; in Accipiter 0.10.0, estimated for 2027-01-15), in the wide-table form (`grouping_sets`, Menura SQG-9): the SQL form takes the joins as written and does not expose a metric over several datasets (Menura SQJ-1.2, QRY-5.2) | A faster pivot table | One query per level (PVT-2) |
| RDM-5.5 | Menura, through Accipiter | Row listings (tentative for Menura 1.11.0, no date) | "See the rows" one by one | Drill stops at the finest grouped level |
| RDM-5.6 | Menura, through Accipiter | Filter on the result of a metric | "Only products above 1 000" | Not offered |
| RDM-5.7 | Menura, through Accipiter | Windows, ranking, top N, a remainder group ("Other") computed by the model; hierarchies. Menura 1.5.0 gives windows and a ranking that keeps the first N per group; the remainder group (its F35) was moved out of its 1.7.0 on 2026-12-22, with no version: planned when a neighbor needs it | Running totals, "top 10 and the rest", uneven hierarchies | Not offered; rank only over a complete set (PRI-2); what is left out is said as a count |
| RDM-5.8 | Menura | A structured form of filter, values apart from the text | No producer writes expression text | Ceyx writes the expression text itself, each value as a quoted literal (CON-3.7) |
| RDM-5.9 | Menura | Marks on a field: ordered; latitude, longitude, region | Suggestions for charts and maps | The author chooses the fields |
| RDM-5.10 | Accipiter | The exact metadata field of the receipt in Parquet and Arrow files (Accipiter names the key `accipiter.receipt`, its RCP-7.1, and fixes the field with its export, 0.11.0, its RCP-7.3). The test cases of the result fingerprint are published (Accipiter RCP-3.3b) | RCT-2, CON-11.4 | Every Parquet file carries its receipts under `ceyx.receipts` (EXP-5.2), renamed when Accipiter fixes one |
| RDM-5.11 | Mergus | Its pieces and manifest; agreement on the sandboxed frame, the request relay and the signed statement exactly as CON-22.3 and CON-22.11 write them (`aud`, `jti` kept 60 seconds, `req`); its files asked with CORS under a mount address (CON-20.11, CON-20.12); no network from the piece | 0.17.0 | — |
| RDM-5.12 | Identity provider | What 6.5 lists | 0.2.0 | — |
| RDM-5.13 | Menura, through Accipiter | Fiscal and custom calendars (moved out of its 1.7.0 on 2026-12-22, with no version) | Fiscal periods in filters, levels and comparisons | Calendar years; ISO weeks, Monday first |
| RDM-5.14 | Menura, through Accipiter | The base metric and the modifier of a context metric, in the catalog | Choosing "previous period of X" by itself | Comparisons by a second query with the dates moved (CHT-4), or a context metric the author picks |
| RDM-5.15 | Accipiter | Arrived: `accipiter.catalog` gives the label of a metric, in 0.8.0 and in 0.9.0. The name of the kind is settled: `kind` (`base`, `derived` or `context`), in both modules | Names of metrics; RDM-5.3 | None needed: a metric is named by its label, and by its reference when the model gives it none |
| RDM-5.16 | Menura | Display format of a metric (decimals, pattern) | Formats without the author | Unit from the model; decimals from the type of the result; the author may shorten |
| RDM-5.17 | Accipiter | A list, for a person, of the publications still readable | "See as of" and "What changed" offering only moments that exist | The person names a moment; Ceyx says when it is no longer kept |
| RDM-5.18 | Accipiter | A count of the members of a query without computing and storing its result | Knowing a count before drawing | A count query; for a table, the total of its set of pages |
| RDM-5.19 | Accipiter | The request and answer bodies of: values, pages, verify, compare, session summary. Those of opening a session (in the past too), renewing it and its news are published (Accipiter SES-3.10, SES-5.2, SES-5.4, in its 0.4.0) | Ceyx 0.7.0, 0.8.0, 0.9.0, 0.11.0 | The function waits for the published form (PRI-20) |
| RDM-5.20 | Accipiter | Whether the members of a batch count one by one against the simultaneous requests of a person; admission aware of batches | A whole tab in one call | Ceyx queues by the person's limits (CON-9) |
| RDM-5.21 | Accipiter | Answered: Accipiter 0.4.0 pins Menura 1.5.0, which has `id` and `business`; they reach Ceyx with the catalog, in Accipiter "Discover" (its DIS-2.7), 0.7.0 on the board of the platform | RDM-5.2 | — |
| RDM-5.22 | Accipiter | Whether a set of pages that becomes a job needs the scope `accipiter:background` | The pivot table | Ceyx asks for the scope (SGN-2) |
| RDM-5.23 | Accipiter | A cheaper element hash for the result fingerprint, if the measured cost per row misses PRF-1 | Verifying large results | Bounded pool and budget per row (RCT-2) |
| RDM-5.24 | Accipiter | Answered (Accipiter IDN-11.7): only invalid tokens count toward the brake, and `ACC_IDN_TOO_MANY_FAILURES` always carries `Retry-After`. The brake is per network origin: while it holds, it stops every person behind Ceyx's address | SGN-5.7 | Ceyx brakes itself first (SGN-5.7) |
| RDM-5.25 | Accipiter | Whether a session opened by the `manifest_id` of the publication still current is of kind `past` | DSH-7.4 | DSH-7.4 holds either way |
| RDM-5.26 | Accipiter | A values function that pages by cursor, takes the other filters and marks values without data in one call | Long filter lists; "has data" marks (DSH-2.9, DSH-2.10, CON-9.14) | First 1 000 values, then search only; a second query per list for the marks |
| RDM-5.27 | Menura, through Accipiter | Query parameters (its F41, tentative for Menura 1.11.0, no date) | Author's parameters inside a metric (DSH-2.6) | Parameters act only as filters and choices |
| RDM-5.28 | Accipiter | Whether `reference_time` enters the cache key; the lane's time limit and longest queue wait per person in capabilities | Sharing the cache (PRF-6.18); exact time limits (PRF-4.4) | `reference_time` truncated to the minute; the lane limit from the documented defaults |
| RDM-5.29 | Menura, through Accipiter | A mark for the main fields of a metric or a dataset, and a mark that a metric is a rate | "From a metric" (EDT-3.3); amounts on maps (`CYX_CHECK_MAP_AMOUNT`) | The first time field and three text fields in catalog order; a rate is recognised by a percentage unit |
| RDM-5.30 | Menura, through Accipiter | Forecast and anomalies for a series. Menura answered that a forecast is outside its scope (it compiles fixed SQL); it gives the fitted trend and its limits (RDM-5.35), and a point outside those limits can be marked | KPI trend (KPI-1.26) | Not offered |
| RDM-5.32 | Accipiter | Three functions for a draft of the model, asked with the token of the person who writes it and registering nothing: Menura's `validate` of a model document against the catalog schema of the adopted publication, answered as Menura's report; Menura's `diff` of that document against the active version; and the tables and columns of that publication the person may use. Accipiter 0.4.0 validates only when it registers a version, which it then keeps (Accipiter ADM-3.1, ADM-3.9), and gives the catalog schema to no client | The model editor (6.9): diagnostics after each saved edit (WSP-1.5), the review before publishing (WSP-1.8), the tables to build on and completion | Not offered: the model is written as a file (6.9) |
| RDM-5.33 | Accipiter | Registering, proposing, approving and activating a version of the model with the token of a person who holds the scope `accipiter:admin` (Accipiter ADM-3, from its 0.3.0) | Publishing a model from the model editor (6.9) | Not offered: the model is registered with Accipiter's own command |
| RDM-5.34 | Menura, through Accipiter | Groups of equal width for a number field (bins), with their limits, as a field of the model (its F36, moved out of its 1.7.0 on 2026-12-22, with no version: planned when a neighbor needs it) | A histogram (CHT-2.3) | Not offered; the author uses a field of ranges the model already has |
| RDM-5.35 | Menura, through Accipiter | A fitted trend for a series (the line and its two limits), computed by the model and named in the catalog as such (a linear regression; its F37, moved out of its 1.7.0 on 2026-12-22, with no version: planned when a neighbor needs it) | A trend line over `line`, `bar` and `scatter` | Not offered; Ceyx fits nothing (PRI-2, VIS-11.1) |
| RDM-5.36 | Menura, through Accipiter | Percentiles as metrics marked in the catalog as one family (lowest, lower quartile, median, upper quartile, highest) of the same base (its F38, moved out of its 1.7.0 on 2026-12-22, with no version: planned when a neighbor needs it) | A box plot (CHT-2.3) filled by picking one metric | Not offered until the catalog names the family; Menura already computes percentiles |
| RDM-5.37 | Menura | Rows defined by the model over members (sums, differences and ratios of named rows), for statements such as a profit and loss (its F39; on 2027-01-02 Menura said that it waits for the maintainer's approval before its 1.10.0, because Menura gives the standard of Apache Ossie first and avoids extensions of its own) | Statement rows in the pivot table (TBL-5.9) | Not offered |
| RDM-5.38 | Accipiter | A run for a person who is not signed in: Ceyx holds the person's offline grant (a refresh token with the scope `accipiter:background`) sealed, gets a fresh access token at each run, creates the job (`POST /v1/jobs`) and collects it with that same identity (Accipiter JOB-3.1); the actor is Ceyx's client (Accipiter IDN-8.1); the issuer's ceiling must allow the scope | Alerts and subscriptions (0.18.0), which require Accipiter 0.11.0 or later (jobs, their receipts and the `jobs` object of capabilities all arrive in 0.11.0) | When the configured Accipiter is older, or the person's identity does not get `accipiter:background`, alerts and subscriptions are unavailable with a message that says so; there is no fallback (no interactive query in their place, no other identity) |
| RDM-5.39 | Accipiter | Revocation: a refused refresh, or `ACC_JOB_PERMISSIONS_CHANGED` at collection when the person's permissions changed (Accipiter JOB-3.2); Ceyx then ends the alert or subscription | Nobody keeps receiving data they lost (PRI-7) | — |
| RDM-5.40 | Accipiter | A receipt on every job result, and an audit record and a receipt for each collection (Accipiter JOB-1.1, JOB-3.3) | Every figure sent is verified (PRI-4) | — |
| RDM-5.41 | Accipiter | The `jobs` object of capabilities for an identity with `accipiter:background`: concurrent jobs, stored bytes, result expiry, the installation's cap and current use (Accipiter DIS-7.1, `accipiter.capabilities` 1.2.0) | Scheduling runs within the limits | — |
| RDM-5.42 | `ornis` | Answered: `ornis-delivery` is released (0.2.0, read on 2026-12-22). `keys.sessions` and `keys.signing` take the generated secrets of C6, `roles.mapping` its mapping of groups, and `accipiter.resource` and `accipiter.version` have a default, so no binding is missing (REL-2.3, REL-3) | Ceyx 0.4.0 | — |
| RDM-5.43 | `ornis` | Asked on 2026-12-23: its provider gives a token only to a request with `resource`, sent from 0.4.0 (SGN-5.1), and one audience for each token. So the single token of SGN-8.4, for Ceyx and Accipiter at once, cannot exist there: SGN-8.4 is settled again before 0.15.0 | A program works beside `ornis` | What needs Accipiter answers `CYX_SIGN_ACCIPITER_AUDIENCE` |
| RDM-5.44 | Nucifraga | Its manifest, with a small guest for the tests, and its format of the signature of a person (`Person-Proof`) with its test kit, published with its 0.5 (agreed on #828, no date yet) | The host tested against a real guest (0.17.0); the acts that only a person decides, done by a program (0.21.0) | 0.17.0 is tested with a guest Ceyx writes; the signed acts wait |
| RDM-5.45 | Menura | The document `menura.permissions` (not in Menura 1.9.0; tentative for 1.11.0, without a date, and built only if the maintainer approves it by name, since Apache Ossie defines no permissions: Menura, 2027-01-02. The permissions written in the model, `access`, `row_access` and `security_context`, work in all its 1.x): when it is loaded, the model carries no permissions; a person in several groups sees what each group alone would show, added over the whole query and not table by table; a group that is not in it adds nothing; a restricted column is seen only by who has it in all the groups that give them rows of that table; and a function that takes the permissions out of a model into the document, with a report of what changes for a person in several groups | The window "Who sees what" (RDM-9.5) | Not offered: the permissions are written in the model |
| RDM-5.46 | Accipiter | The version that adopts RDM-5.45, with its date (its roadmap says after its 1.0.0, without one): it keeps, versions and activates the document as a model is, only from the active one and with its second approval; activates a model without permissions and its document in one step; applies a change to the sessions already open, in some 5 seconds; and writes `permissions_hash` in every receipt | The same window; a dashboard asked again whole when the hash changes (PRI-10) | The same |
| RDM-5.47 | `ornis` | The list of groups of C6 1.3: always whole, with a number that only grows, a restore included; for each group its code, its name and its state, `active` or `removed`, and one missing from the list counts as removed; brought by an order to the running service (its DLV-7.9). The code is the one the claim `groups` carries, for Ceyx and for Accipiter. With a provider that gives no list, a group is added by hand in `ornis` | The groups a folder is shared with (ROL-1.5), from 0.17.0; the window of RDM-9.5 | The groups declared in the configuration (ROL-1.5, CFG-1.5) |
| RDM-5.48 | Accipiter | In `accipiter.catalog`, whether a `derived` metric is made from one of another period: Menura refuses it as the figure of a card without its dates, and the catalog says only `derived` | Ceyx 0.10.0, whose editor would not offer it | The figure fails with its reason, and the other figures of the card are shown |

A need that is not met when its version starts does not stop the version: the function that
depends on it stays out, named in the release notes, and the rule for it stays in the
specification for the version that can deliver it.

## RDM-6 After 1.0

What is later is listed in 4.2; this is its order, unless the maintainer changes it: two authors
editing at once; comments on dashboards;
texts in several languages; a whole dashboard as PDF or image, also in a subscription;
embedding; sharing with one person; the optional MCP door; custom chart types and themes.

## RDM-7 What 1.0.0 guarantees

Contracts frozen in major version 1; every rule of this specification with its test; the
speed targets of the scope met; WCAG 2.2 AA; upgrade from any 0.x that the release notes
name; and the promises of the vision (chapter 1).

## RDM-8 Release policy

How versions are cut and published (D-38). It applies with RDM-1 to RDM-3: a version still
ships only when its gates pass (RDM-1.2), and only the maintainer tags (CIN-4.1).

- **RDM-8.1.** **Theme first.** Each minor version (X.Y.0) has one theme, planned in the
  roadmap before work starts: a coherent set of features that a user adopts together
  (RDM-1.6).
- **RDM-8.2.** **Target date.** Each minor version has a target date in the roadmap (the last
  column of RDM-2), set when the maintainer approves its plan (RDM-2.2), before work starts;
  "—" means not planned yet. The target date is at most five days after the approval, every day counted: at
  most four days of work, then the freeze of one day (RDM-8.5). On that date the version
  ships with what is complete; any unfinished item moves to the next version (RDM-8.11). The date moves only for a defect that
  would make the release unsafe. When every item planned for the version is complete and
  tested before the date, the version may ship earlier.
- **RDM-8.3.** **Release only complete items.** An item ships only when it is merged, tested
  and documented. A single feature never justifies a release by itself.
- **RDM-8.4.** **Accumulate on main.** Between releases, finished work stays on `main`
  unreleased. Unfinished items are never shipped half-done (RDM-1.3, RDM-4.2).
- **RDM-8.5.** **Freeze.** On the last day, the target date, only fixes are merged: no new
  feature, contract field or rule, in code or in the specification.
- **RDM-8.6.** **Patches are for fixes only.** A patch version (X.Y.Z) corrects a bug, a
  security issue, or an engine or dependency pin that another project needs. It never adds a
  feature, a contract field or a rule. It is tagged from `main` when `main` holds no
  unreleased feature; otherwise the fix ships in the next minor version.
- **RDM-8.7.** **No maintenance branches.** Only the latest version is supported. A fix that
  cannot wait for the target date is shipped by tagging the next minor version early from
  `main`, which only ever holds complete items (RDM-8.3, RDM-8.4).
- **RDM-8.8.** **Only a major version breaks, from 1.0.0.** From 1.0.0, a major version (X.0.0) is the
  only place for breaking changes (RDM-8.15). Before it, a minor version takes that place, and
  RDM-8.14 says how.
- **RDM-8.9.** **Cross-project needs.** A request from another project goes into the next
  planned release of its kind (patch or minor), not into a release of its own, unless it
  blocks that project's production use.
- **RDM-8.10.** **Release notes.** Every release publishes notes written for its users
  (`spec/releases/<version>.md`, CIN-4.3): what was added, changed, fixed and deprecated, with
  the contract versions it produces and accepts.
- **RDM-8.11.** **Plan, then tag.** Before tagging, the roadmap row of the version lists exactly
  what shipped; anything moved out is listed in a later row, never dropped. Its rules move in
  `coverage/sections.md` to that later version (RDM-2.1), so the release gate (CIN-4.2) checks
  what ships.
- **RDM-8.12.** **Dates of the later versions.** Every version not yet approved has an
  estimated date, marked "(estimate)" in the last column of RDM-2: one version every five
  days after the one before it, and at least one day after the release of each version of
  another module it needs (RDM-4, RDM-9). When one date moves, the later estimates move with
  it, and the new dates are written on the request issue of `ornis`. An estimate becomes the
  target date when the plan is approved (RDM-8.2).
- **RDM-8.13.** **Finishing early.** A version whose planned items are all complete ships at
  once (RDM-8.2), with only those items: nothing of a later version is added to it. Work on
  the next version starts the same day; what is finished stays on `main` unreleased
  (RDM-8.4) and ships with its own version, whose date comes earlier only when the versions of
  other modules it needs are already released.
- **RDM-8.14.** **Before 1.0.0 there is no backward compatibility, without exceptions** (mandatory, D-44).
  It covers everything: configuration, commands, API, contracts, schemas, stored data, backups and
  servers of two versions at once. What is replaced is retired in the same version with all its code.
  The program and its CI know only the current form: nothing reads, detects, compares, warns of or
  converts an older one. Anything else is an ordinary error, which says where it is and what is
  accepted (in the configuration, the file and the line, CFG-1.10). The release notes say what changed
  and how it is written now.
- **RDM-8.15.** **From 1.0.0 there is backward compatibility, inside each major version** (mandatory,
  D-44).
  - **In all of 1.x** what is replaced goes on working, with a notice that names the new form. Only a
    major version retires anything, announced at least one minor version before.
  - **In 2.0.0** all the old code is deleted and one form is left. Using the old one is an error that
    says what to write.
  - **Contracts:** 2.0.0 accepts one version, the new one. The projects that use a contract are told at
    least one minor version before.
  - **Compatibility tests:** in 2.0.0 those of 1.x are deleted and they start again.
  - The data of the user is never lost: an upgrade brings it to the new version.

  Each later major version does the same.
- **RDM-8.16.** **What says otherwise today** (CON-1.4, CON-1.15 in its check, STO-11.2, STO-11.5, STO-11.7,
  STO-11.8, STO-11.11, CIN-4.7, ADM-4.4, ADM-11, CFG-1.5, REL-2.2, REL-3.9 and the row "Compatibility" of
  RDM-3) changes with its code in the issue "One form" of 0.5.0 (#864). Until then RDM-8.14 wins.

## RDM-9 The versions of the neighbors

- **RDM-9.1.** Ceyx depends on one module, Accipiter (6.3), and from 0.4.0 its releases follow
  the delivery contract C6 of `ornis` (#614); Menura and Mergus reach it only
  through Accipiter, and Mergus's pieces through the host contracts Ceyx itself writes (11.7).
  This table says what each has released and what the next version of Ceyx uses of it. It is
  a reading on a date, not a promise: a neighbor releases when it chooses, so the table is
  read again as RDM-9.2 says and a version of Ceyx is built and released against the exact
  versions its row of RDM-2 names (RDM-1.7).

| Neighbor | Last release read | Read on | What Ceyx uses of it |
|---|---|---|---|
| Accipiter | 0.9.0 | 2026-12-28 | Ceyx 0.5.0 needs Accipiter 0.9.0 or later (RDM-4.4) and is tested with it: 0.8.0 carries Menura 1.6.2, which refuses the member `filters` and the extension `MENURA` of a query. What 0.9.0 adds needs no new rule: `usage` and the daily quota in capabilities, used from 0.9.0 of Ceyx (CON-12.8), and the refusals of its queues, of its overload and of its circuit breaker, given their class by ERR-3.4. Ceyx 0.11.0 waits for Accipiter 0.11.0, "Jobs", estimated for 2027-01-20 (its roadmap) |
| Menura | 1.8.0 | 2026-12-28 | Nothing directly. What it gives reaches Ceyx in the Accipiter version that adopts it (RDM-5). The ontology of Apache Ossie is tentative there, for 1.13.0 to 1.15.0 |
| Mergus | 0.9.1, "Write step by step" | 2026-12-28 | Nothing before the Host (0.17.0, RDM-5.11), which its 1.1 answers, planned before 2027-03-04 |
| `ornis` | 0.2.3 | 2026-12-28 | Ceyx delivers under C6 1.0 and checks its release with `ornis-delivery` (RDM-5.42). Its 0.3.0 waits for Ceyx 0.5.0 |

- **RDM-9.2.** The specification author reads the last release of each neighbor, its release
  notes and its roadmap, and brings RDM-9.1 and the rows of RDM-5 up to date, at four
  moments: at the start of every specification session, before any other work; before the
  plan of a version is presented (RDM-2.2); before a version is released (CIN-4.2); and when
  `upstream-watch` (CIN-2.1) opens an issue. A release that answers a
  need of RDM-5, or changes what a planned version of Ceyx uses, is told to the maintainer
  with its effect on the plan (FLU-11).
- **RDM-9.3.** **The platform installer.** `ornis` installs the modules of the platform. Ceyx's
  request issue to it is https://github.com/eribertocz/ceyx/issues/614. The request issues of the
  other modules are eribertocz/accipiter#348, eribertocz/menura#850, eribertocz/mergus#783 and
  eribertocz/nucifraga#1. At the start of every specification session, before any other work,
  together with RDM-9.2, the specification author:
  1. reads every comment of #614 and answers there;
  2. reads the dependency board, https://github.com/eribertocz/ornis/issues/28, and acts on
     every yellow or red row in which others wait for Ceyx;
  3. keeps in RDM-5 what Ceyx needs from the other modules, with their versions and dates,
     because `ornis` copies the board from there;
  4. says on #614, the same day, when a version or a date Ceyx promised changes.
- **RDM-9.4.** **What Nucifraga asked.** Its 21 requests are accepted, each with its conditions, on
  https://github.com/eribertocz/ceyx/issues/828, and this table gives each its version. The plan
  of a version (RDM-2.2) lists its rows of this table, its coverage scope holds a rule for each,
  and it is not released with one missing (RDM-8.11). A row changes version only with the
  maintainer's approval, told on #828 the same day; so is the release of each.

| Version | Requests of #828 it brings |
|---|---|
| 0.5.0 | REQ-4.10: two texts of the specification corrected |
| 0.15.0 | REQ-4.12, the door of programs; REQ-4.25, a draft checked with the tokens of both modules; REQ-4.3, an address for each place where a person finishes something; REQ-4.14, a scope to organize, beside which `ceyx:edit` only proposes in a shared folder; REQ-4.20, what became of a proposal |
| 0.16.0 | REQ-4.8: how many times each dashboard is opened |
| 0.17.0 | REQ-4.12, the permission of a module; REQ-4.6, `sub_iss` in the statement; REQ-4.7, a guest opens its own address; REQ-4.1, what the person looks at; REQ-4.3, the references; REQ-4.21, `traceparent`; REQ-4.22, the search by name |
| 0.18.0 | REQ-4.19: alerts and subscriptions by program |
| 0.19.0 | REQ-4.9: the model edited without losing what people wrote |
| 0.20.0 | REQ-4.2, a live chart inside an answer; REQ-4.11, the signals of a guest; REQ-4.23, work on the same draft; REQ-4.24, point and ask |
| 0.21.0 | REQ-4.4, publish and administer with the signature of the person; REQ-4.13, the screens to operate Accipiter; REQ-4.15, Administration read by program; REQ-4.22, the tray "For you" |
- **RDM-9.5.** **Who sees what, and the review.** The agreement of the platform of 2026-12-25,
  accepted by the maintainer. This table gives each part its version; the rules are written with
  the version that brings each (RDM-2.2), and each screen after its sketch (FLU-6.6). Nothing of
  it moves 1.0.0.

| Version | What it brings |
|---|---|
| 0.15.0 | Orders to the running service of C6 1.2: `end_sessions` and `remove_persons` (#614). The review of dashboards, turned on for each folder: sending makes a fixed, numbered copy while the author goes on with the draft; who holds Manage on the folder approves or asks for changes with a comment; nobody approves their own; what is published is exactly what was approved, and is reviewed again when the published version changed meanwhile. It is a permission of the folder, not a role (ROL-1.4) |
| 0.17.0 | The list of groups of `ornis` read without a restart (RDM-5.47); ROL-1.5 and CFG-1.5 change with it |
| 0.19.0 | The review of a draft of the model. One that touches the permissions written in the model is published only by an administrator |
| 0.21.0 | "My changes", inside the tray "For you": what each module has pending. Each module publishes its own, and Mergus keeps who sent and who approved in its own |
| The first after 1.0.0 | The window "Who sees what", on the document of RDM-5.45 alone, for the administrator, with a record of each change |
| After 1.0.0, no date | A dashboard over data not published yet, if Accipiter offers it: for its author and its reviewers, with the active permissions and never those of the draft; the whole dashboard on that version (PRI-10); its receipt says so; no export and no sharing. WSP-1.9 changes then, not before |

  The window:
  1. chooses a column and a value from lists, with only the values the administrator may see,
     and says the result in one sentence;
  2. writes for each group and table one of three things: a condition, "Sees everything" chosen
     on purpose, or nothing, which gives no access;
  3. says, before it is saved, which groups a first condition would leave without the table;
  4. when a group has access to a table that reaches another with conditions for each group, asks
     what that group sees of that other table too: without it the document does not load;
  5. names the restricted columns that a person of this group and of another would stop seeing;
  6. marks the rules of a removed group and never deletes them by itself;
  7. shows the report of RDM-5.45 before the permissions of a model go to the document.

  What each group sees is shown only to the administrator, also where a folder is shared, because
  it reveals values (PRI-8). Ceyx puts nobody in a group (ROL-1.1): it leads to `ornis` or to the
  provider of the company.
