# Decisions log

## D-1 Chart drawing (2026-12-07, maintainer)
- Ceyx stores every chart in its own chart format, independent of any library (inspired by the
  grammar of Vega-Lite, without its client-side computations: PRI-2).
- One Ceyx design layer for every chart: colors, typography, number format, labels, animation,
  light and dark mode, interaction (cross-filter, drill), table view, WCAG 2.2 AA.
- Drawing engines behind one interface:
  - Own engine on D3 (D3 for scales, shapes, layouts and formatting; drawing in SVG for few points
    and Canvas for many) for the most used types: KPI card, bar, line, area, pie and donut,
    scatter, table, waterfall.
  - Apache ECharts for the specialized types of its 2D family.
  - A type moves from ECharts to the own engine only when the own version passes measured
    quality, speed and accessibility checks. Dashboards never change when it moves.
- No 3D charts. Highcharts only after 1.0 and only if Highsoft confirms the license in writing.
- deck.gl over MapLibre draws maps with very many points or lines (chapter "Maps"; confirmed in
  the chapter "Technology", 2026-12-07).
- Visual quality is defined by the quality bar of the chapter "Interface": a reference mockup per
  chart type approved by the maintainer, checkable quality rules, and automatic screenshot
  comparison in CI.

## D-2 Browser framework and libraries (2026-12-07, maintainer)
- Svelte 5 draws the screen, in runes mode forced by the compiler, without SvelteKit.
- The logic of Ceyx is plain TypeScript and never depends on the framework.
- Every library sits behind its own door (one Ceyx module); a CI check rejects imports outside
  it; replacing a library changes only its door.
- Libraries are chosen framework-agnostic.
- Ark UI is the first choice for base components, not a fixed dependency; Zag.js directly is the
  fallback.
- Dependency rule: no risk of abandonment first; a company, foundation or team is preferred.

## D-3 Exports are built by the server (2026-12-07, maintainer)
- The Ceyx server builds CSV, Excel and Parquet exports and streams them to the browser; it never
  stores them.
- It runs the plan of what is shown again in the same Accipiter session, so the rows are exactly
  the ones shown.
- Reasons: exact values with no conversion in the browser; no limit of the browser's memory; one
  path for the three formats; no browser Excel library meets rule 9.1.

## D-4 Context calculations on the server (2026-12-08, maintainer)
- The difference, the percentage difference and the rank of PRI-2 are computed only by the Ceyx
  server, in exact decimal arithmetic, and sent to the browser marked "calculated in Ceyx" with
  their formula.
- Reason: one calculation for the screen and for exports, so both always agree; the browser only
  draws.

## D-5 Drill (2026-12-08, maintainer)
- Kinds: drill down on one member, drill up, expand all to the next level, drill to another
  dashboard. Charts with levels: bar, column, line, area, pie, donut, region map, pivot table.
- One click selects (cross-filter). Double click, or the down arrow shown on hover, drills down;
  on a phone, a tap shows an action bar with "Drill down". A chart without cross-filter MAY drill
  on one click, if its author chooses.
- Levels: dates use only the levels the Menura model allows (fiscal calendars included when the
  model has them); for other fields the author defines the path in the editor.
- Every level is its own Accipiter query with its own receipt; totals are their own queries;
  Ceyx never splits or adds numbers. No "Others" member until Menura's top N (1.4.0) gives it.
- Before drilling, Ceyx asks Accipiter how many members the level has; above a limit it warns
  and offers a scrolling table.
- Levels already seen stay in the memory of the window for the life of the session (the session
  pins the data time); drilling up does not query again. The browser's back button drills up.
- A member keeps the same color at every level and in every chart of the dashboard.
- The author MAY make a drill filter the whole dashboard.
- Drill to another dashboard: the target declares the filters it accepts, matched by the stable
  field identifier; hidden when the person cannot see the target; inside the same dashboard only
  on public links.
- Pivot table: expanding one node or a whole level is one query; each level's subtotals are their
  own queries, sent in one batch.
- An export exports the level shown, with its receipt.
- The drill path and the selection are shown as chips and kept in the address; the drill state is
  part of the pure TypeScript dashboard state.
- Accessibility: breadcrumbs are buttons; a level change is announced; Enter drills down, Escape
  drills up; no animation under reduced motion.
- Listing rows one by one waits for Menura's row listings (F4).

## D-6 Milestones for complex features (2026-12-08, maintainer)
- The most complex features each get their own milestone, or more than one when needed: the
  pivot table, the chart engine and the chart catalog, custom charts, drill, filters, dashboard
  navigation layouts, maps, animation. They never share a milestone with unrelated work.
- The chapter "Roadmap" sets the milestones; each closes only when its quality bar and
  conformance cases pass.

## D-7 Premium quality everywhere (2026-12-08, maintainer)
- Ceyx is the platform's showcase: every screen, chart, interaction and animation meets the
  highest quality bar, with no exception for "secondary" parts.
- The pivot table, drill and filters are the most advanced part of the product: their design and
  implementation set the reference for the field.
- Quality is never a feeling: each milestone states its quality bar as reference mockups approved
  by the maintainer, checkable rules, measured speed, accessibility checks and screenshot
  comparison in CI.
- Quality has priority over dates: a milestone that needs more work is split into more milestones.
- Dashboard navigation is one of the parts where Ceyx shines: custom, advanced and modern, never a
  basic tab bar. Its direction, to be designed with mockups in the chapter "Interface":
  - several layouts the reader can switch between, remembered per person;
  - a command palette (search and jump to any dashboard, tab or chart from the keyboard);
  - smooth transitions between tabs and levels (the browser's View Transitions), still under
    reduced motion;
  - a side bar that collapses to icons and expands, with groups of tabs and pinned items;
  - tab previews on hover, and graceful handling of many tabs (overflow, search);
  - on one long page: an outline that follows the scroll and jumps to a section;
  - on a phone: a bottom navigation and sheets made for the thumb;
  - keyboard shortcuts for everything, shown in a help panel.
- Code quality is of the highest level: the engineering standards (chapter "Engineering"),
  tests written first, conformance cases per rule, automatic checks in CI, and review of every
  pull request against the specification.

## D-8 The maintainer reviews every milestone and every issue before work starts (2026-12-08; issues: replaced by D-37)
- Before a milestone starts, the specification author presents to the maintainer, in plain
  language, what it delivers, its quality bar and its issues; work starts only after approval.
- Before an issue is given to an implementer, the specification author presents it to the
  maintainer, who may change or improve it; it is assigned only after approval.

## D-9 Ceyx ready for an assistant that builds dashboards and analyzes data (2026-12-08, maintainer)
- Principles: (1) parity: whatever an author can build, a program can build; (2) no number
  without a receipt, including numbers an assistant writes; (3) an assistant builds, a person
  publishes; (4) Ceyx never depends on Nucifraga: any program uses the same door.
- In 1.0: the public, versioned dashboard definition; a machine-readable list of capabilities;
  two levels of detail (intent completed by Ceyx, deterministically); the editor's edit
  operations, applied all or none; a check in three levels (form, catalog, quality) with code,
  place and suggested fix, plus the number of queries and their estimated cost; professional
  dashboard patterns; a program door with the person's identity, permissions and limits; what a
  program builds enters as a draft, in the personal folder by default.
- A parity test in CI: for every editor function, a case builds the same result from the
  definition alone; an editor function the definition cannot express is rejected.
- A number typed as plain text by a program is flagged by the check; numbers in texts and notes
  are live values asked from Accipiter, with their receipt.
- Publishing, sharing, permissions and public links always need the person's own confirmation.
  No assistant on public links. Everything a program does is in the activity log.
- When Nucifraga exists: the panel's context and actions, proposed changes shown one by one, the
  assistant's part visible in the history. Nucifraga asks Accipiter directly for data, with the
  person's identity; its charts use Ceyx's chart format and can be pinned to a dashboard.

## D-10 Cross-filter (2026-12-08, maintainer)
- Sources: every mark of every chart (bars, points, legend entries, map regions and points, rows
  of a ranking) and the cells and headers of tables and pivot tables.
- Selection: one click; several with Ctrl; a range dragged on a date axis; a lasso on scatter
  charts and maps; "all except". While Ctrl is held the screen marks the selection at once and
  Ceyx queries once on release; superseded requests are cancelled. A very large selection is
  refused with its limit, and a range is offered.
- Combination: values of one field add (or); different fields intersect (and); the same field
  chosen in two charts is one chip. A pivot cell selects its row and its column members as one
  action, undone together. "No value" is a selectable member with a clear name.
- Three modes, chosen by the reader: Filter (other charts show only the selection), Highlight
  (other charts show the total, dimmed, and the selection as two compared marks), Compare (two
  selections side by side). Every figure in every mode is its own Accipiter query with its
  receipt; Ceyx never splits or estimates.
- Highlight never draws the selection as a portion of the total unless the model says the metric
  is additive; that drawing waits for Accipiter to expose additivity.
- A legend click selects, like a mark. Hiding a series is a separate eye control, visual only.
- The source chart keeps all its members and emphasizes the selected ones. The author MAY mark a
  chart as not reacting. Between charts of different models the selection applies where the same
  field exists, matched by Menura's stable identifier (by name before Menura 1.4.0).
- The editor shows a visual map of interactions; defaults are automatic and the author overrides.
- Chips: one per selection; pointing at a chip lights the charts it affects, and a chart it does
  not affect says so. A selection that a filter makes impossible is marked "no longer applies"
  and offered for removal; a chart left empty by a selection says so and offers to remove it.
- Pinning a selection turns it into a dashboard filter (all tabs, saved views).
- The screen reacts in under 100 ms; only affected charts query again, in one batch; combinations
  already seen stay in the memory of the window for the life of the session.
- Undo with Ctrl+Z and the browser's back button, selection by selection. Selections travel to
  the address, saved views, exports and print, and appear in the receipt of each number.
- Never by color alone: an outline on the selection, a pattern on the rest. Keyboard: arrows and
  Space, announced. Phone: long press starts multiple selection; an action bar offers Filter,
  Highlight, Compare, Exclude, Drill down.
- Public links: the server accepts selections only on fields of the pinned dashboard.
- Waiting: selection by a range of values (Menura's filter on results, F2).

## D-11 Layout of a dashboard (2026-12-08, maintainer)
A fine grid of 24 columns and 16 px rows for every panel, never a free pixel canvas; three height
modes; panels that adapt to their own size; automatic rearrangement for tablet and phone.
Specified in 10.2.

## D-12 KPI card (2026-12-08, maintainer)
Only the value is required; every other part is optional. Specified in 10.3. PRI-2 widened: the
percentage of one shown value over another (for example, of a target).

## D-13 Screens and navigation (2026-12-08, maintainer)
Eleven screens; app frame that steps aside inside a dashboard; the structure of a dashboard is one
tree of groups and tabs (at most three levels) shown by four layouts (tabs on top, side bar,
pages, one long page) that the author sets and each reader may change for themselves; command
palette; the address holds the state. Ceyx is a single-page application: changing tab does not
reload or redraw the frame, and changing a filter updates the data of a panel without rebuilding
it. Specified in 10.4.

## D-14 The dashboard inside (2026-12-08, maintainer)
Filters with four scopes (dashboard by default, group, tab, panel); no invisible filters; the
reach of a filter is shown on the panels (outlined or dimmed while the filter is open, and a
permanent mark "does not apply" or "ignores"); values without data are dimmed, not hidden; chips
of three kinds (filter, selection, drill); eight panel states with skeletons, never a spinner in
a panel; the receipt in plain words, reachable from any number, and the comparison of two
receipts. Specified in 10.5.

## D-15 Quality of charts and of motion (2026-12-08, maintainer)
One quality bar for every chart: axes, order, color that follows the member, marks and their
five states, names and values, one detail window, adaptation to the panel's size, looking
closer, reference values, motion with one purpose and no invented numbers, accessibility, and a
test for each measurable rule. A second scale only in the combined chart, with safeguards.
Specified in 10.6.

## D-16 Pivot table and drill, the interface (2026-12-08, maintainer)
Pivot table: totals as their own queries, never cut, loaded in blocks from one session, freeze
of any column, parent row in view, order by any column, format by value, variance bars, pinned
rows, swap of rows and columns, selection and copy as in a spreadsheet without sums on screen,
receipt per cell, Excel that keeps the structure; table and pivot table are one component.
Drill: in place, beside or to a detail tab; path with change to a sibling; "break down by";
linked panels; several marks at once; compare with a sibling; breakdown tree. Waiting for the
model: running total, moving average, groups made by hand, statement rows, irregular
hierarchies (request P-2). Specified in 10.7.

## Open: visual model editor (2026-12-09)
Not a decision yet. Menura answered (2026-12-09): it agrees that Ceyx builds the screens and
Menura owns the semantics; Menura will never host HTTP or store models. Exists in Menura:
validate (report with code and place), compile and explain, describe (works on any document, so
on a draft), dependencies 1.1.0, diff 1.0.0. Missing: general fix suggestions, an edit (patch)
contract, the element coverage of the `id` extension (1.4.0). Undefined in the platform: who
stores models and owns draft, review, publication, versions and rollback; who hosts the authoring
HTTP door (Menura recommends the module that owns storage: Mergus or a new model registry, not
Accipiter); who may edit or publish (no "modeler" role exists); who produces the catalog schema
document of the source. Menura asks of Ceyx: never store or publish a model its `validate` has
not accepted; use only public functions and contracts; preserve what is not edited; pin the
release and read `describe().capabilities`. In Ceyx 1.0: a read-only model explorer only.

Mergus answered (2026-12-09): it keeps model files as opaque, immutable `ossie/<model_hash>.yaml`
and publishes them with the data; the manifest only references the model (`model_hash`). Draft
and review are Git (a branch, a reviewed merge); Mergus has no users, no roles and no HTTP API
before 1.1; promotion and rollback are planned for 0.7. Mergus runs Menura's `validate` at
publication and publishes nothing on failure. Mergus produces the catalog schema and state
documents (source discovery exists). Impact on consumers is planned for 0.10 and not specified.
Mergus recommends a separate model registry module: "save draft" writes a branch or pull request
changing `ossie/`, validation and diff go through Menura, "publish" is the merge followed by a
Mergus run, "rollback" is Mergus's rollback. Mergus stays the only publisher. To check: Mergus
says Menura's dependencies contract is still to be specified, Menura says 1.1.0 exists.
Still for the maintainer: whether to create that module, and when.

## D-17 Visual model editor: owner (2026-12-09, specification author; closes the open item above)
The screens that create and change the semantic model (the Apache Ossie document) belong to Ceyx,
in milestones after 1.0, as a separate part of the Ceyx repository. Reason: the model serves the
side that queries (Accipiter and Ceyx); Mergus works without it and only checks it before
publishing. Unchanged: Menura owns the meaning of the model (validate, compile, diff) and is only
a compiler; Mergus keeps the model files, their versions and their publication; no new
repository. Ceyx 1.0 has only a read-only model explorer. To verify before the editor's
milestones: whether Menura's compiler can run in the browser; whether Accipiter can serve a
preview on a draft model.

### D-17, evidence found in the specifications (2026-12-09)
- Mergus `ui/integration.md`: "Ecosystem rule, agreed with Menura: the host is the only owner of
  the experience. Modules contribute isolated pieces declared in a manifest and data through
  contracts, share a design published as W3C design tokens, reference objects by stable
  identifiers, never import another module's code". Mergus has its own UI pieces (ELT: home, map,
  runs, environments, incidents, settings; transformations written step by step) that run
  standalone in a mini-host or inside the host.
- Mergus MG-REQ-1410: users and roles belong to the host. Mergus `contracts/consumers.md`: the
  host owns frame, sign-in, search, notifications, theme, mounts module pieces from their UI
  manifests, and owns change proposals (hides Git, creates the branch and commit, mirrors a pull
  request, lets only a permitted person approve, merges and reverts). "The host and executor
  specifications do not exist yet"; Mergus's roadmap needs the UI manifest, message protocol,
  tokens, search index and stable references from the host by its phase 0.9.
- Menura vision: "Not a user interface"; architecture: "Host (e.g. a BI application):
  orchestrates; authenticates users; presents results".
- Menura roadmap 1.4.0 also lists window metrics (moving windows, running totals), ranking and
  top N: part of pending request P-2 is already planned there.
Conclusion proposed to the maintainer: Ceyx is the host of the ecosystem. The model editor is a
piece of Ceyx (Menura builds no screens); Mergus's screens mount inside Ceyx as pieces. Ceyx must
specify the host contract (UI manifest, message protocol, design tokens, stable references,
change proposals).

### D-17 confirmed by the master document (2026-12-09)
The Ornis master document (version 3, 2026-11-25), section 2.1, row 5: the BI application is
"dashboards, exploration and model editor". So the model editor belongs to Ceyx by the platform's
own design. Its section 2.2 and contract C3 place the semantic model in a content repository
(`modelo-semantico`) with this life cycle: draft on a branch, `menura validate` in CI, tests,
review of the pull request with Menura's diff, publication by merge (immutable, `model_hash`),
activation in Accipiter, retirement and rollback. An agent may prepare a draft, never publish or
activate. To settle when the editor's milestones start: the master document keeps the model in
`modelo-semantico`, Mergus's specification keeps it in the project's `ossie/` folder. The master
document does not name the "host" of Mergus's rule; that Ceyx is the host stays an inference.

## D-18 Ceyx is the host of the platform (confirmed by the maintainer, 2026-12-09)
Ceyx owns the frame of the whole platform: navigation, sign-in, search, notifications and theme.
Other modules keep their own screens and contribute them as isolated pieces (Web Component with
Shadow DOM, or iframe) declared in a UI manifest, loaded on demand and connected by a message
protocol; they share the design through design tokens. Mergus keeps its interface and its
standalone mini-host, which implements the same manifest and protocol. The model editor is the
exception: Menura has no interface, so Ceyx builds those screens (D-17).
Consequence: Ceyx writes the host contract (UI manifest, message protocol, design tokens, search
index, stable references) in its Contracts chapter. Mergus needs it by its phase 0.9.

## D-19 The dashboard editor
Section 10.8 of Interface. The editor is the dashboard itself with real data; every action is an
edit operation of the public definition (D-9). Data first is the default way to build a panel
(Ceyx suggests the chart); type first gives the same result. Added to the scope by this decision:
library of panels (linked or copy), choices for the reader (metric, field, date level, type),
show or hide by condition (filters, choices and screen only), button panels, detail window made
by the author, "see the states", measured speed per panel, add by typing (matching of catalog
names by fixed rules, no assistant). Out of 1.0: two authors editing at the same time live
(cost); 1.0 shows who else has the draft open and compares versions on conflict.
To carry: Scope (04) gains these functions; Storage defines the library panel as its own
write-once object with versions; editor shortcuts to verify.

## D-20 Contracts: rules and list
Section 11.1. Twenty rules (CON-1.1 to CON-1.20): strict reading, frozen at 1.0.0, stored
documents never rewritten, canonical form (RFC 8785) with SHA-256 identity, one schema as the
only source of types and tables, declared limits, checked references, compatibility proven in
CI, a published test kit, announced versions. Twenty-two contracts owned, in six groups
(dashboard, work, viewing, service, library, host). Ceyx consumes Accipiter's contracts and
nothing from Menura or Mergus directly.

## D-21 Contracts: dashboard, panel, intent
Section 11.2 (CON-2, CON-3, CON-4). One document per dashboard in normal form; numbered sets of
design defaults; portable (nothing of an installation or a person); one schema per panel type.
A filter is structure with a closed list of operators; only the planner writes Menura's filter
text, proven by a hostile-value test suite (CON-3.7). Colors are palette slots only. An intent
is completed deterministically and accepted wherever a panel body is. Pending request P-3 to
Menura (structured filter). Waiting for the model: filters on the value of a metric.

## D-22 Contracts: edit, check report, change summary
Section 11.3 (CON-5, CON-6, CON-7). An edit is the only way a draft changes; operations with
meaning from a closed list; all or none; undo is the exact inverse edit; no merging by guessing
(`fail` or `apply_if_untouched`); modes `apply`, `try`, `propose`; no operation publishes or
shares. The check runs no data query; fixes are edits marked `safe` or `choice`; a warning may
be accepted with a written reason, a blocking finding never. The change summary marks changes
that alter figures by comparing planned queries, and lists conflicts over three versions.

## D-23 Contracts: viewing
Section 11.4 (CON-8 to CON-11). The view state holds only differences from the author's default,
from closed lists, and travels in the address fragment or as a short identifier (never in path
or query string); stored states last 13 months after last use [Default]. The browser never
sends a query; one call asks many panels, answers arrive one by one, cancelling reaches
Accipiter (verified, API-6.2). A result is delivered only with verified receipts, values pass
unchanged, nothing is stored. An export is what is seen, never cut, with its receipts.

## D-24 Contracts: service
Section 11.5 (CON-12 to CON-15): capabilities (the interface is built from it, proven both
ways), error (single registry, nothing leaks, upstream codes kept), event (says what changed,
never carries data), activity record (chained, written before the act answers). The activity
log is widened beyond 2.7: sign-in and sign-out, exports, imports, library panels, acts of
programs; each person reads their own records. Section 2.7 updated.

## D-25 Contracts: library and access
Section 11.6 (CON-16 to CON-19): entry, folder, public link and the new contract `ceyx.person`
(23 contracts). Addresses use stable identifiers; lists and search show only what the person may
view; search reads the metrics a dashboard uses; "see before doing" for permissions and moves;
public links keep only hashes and their address is shown once; nothing is kept about a visitor;
a person can be forgotten. Added: "reviewed" mark and tags. Section 2.6 updated.

## D-26 Way of working from here (maintainer, 2026-12-09)
"Continue like this with all the rules, step by step; review or perfect where needed; approved."
The specification author writes each remaining part complete and already perfected, one at a
time, and records it as approved. He still stops and asks the maintainer, one question at a
time, for anything about product, scope, risk or cost, and for every change to something
approved before.

## D-27 Contracts: host; hosting is part of 1.0 (maintainer, 2026-12-09)
Section 11.7 (CON-20 to CON-25). A piece of another module runs only in a sandboxed frame
without its own origin, talks only to the host by a closed list of messages, never holds a
token; the Ceyx server relays its requests with a statement signed by Ceyx. The maintainer
chose option A: Ceyx mounts pieces of other modules in 1.0, as its last milestone. To carry:
Scope (04), Architecture 8.5 and 8.6, Technology, roadmap. Pending request P-4 to Mergus.

## D-28 Sign-in and Storage written under D-26 (2026-12-09)
Chapter 12 (SGN) and chapter 13 (STO). Storage uses only "create" and read/list; what changes
is a sequence of write-once objects; lists and search come from an in-memory index that every
server builds from one feed; changes reach all servers within 5 seconds. Risk stated to the
maintainer: the design is not measured yet; STO-12 is the measurement, first in the roadmap,
and the chapter is reopened if it fails.

## D-29 Remaining chapters written under D-26 (2026-12-09)
Chapters 14 to 20 and 22 to 24 written complete and recorded as approved under D-26. Open for
the maintainer: the order of the roadmap (21, RDM-1.8); the optional starter pack of maps (16);
requests P-1 to P-4 to send. Technical points decided here: the server recomputes the result
fingerprint of every result (RCT-2.3, closing 8.4); "Other" is never computed by subtraction
(CHT-4.2); a part-of-whole chart is drawn only when the parts add up to the queried whole
(CHT-1.4); no clusters with counts on maps (MAP-1.2).

## D-30 Roadmap order approved (2026-12-09)
The maintainer approved the order of the versions of chapter 21 (0.1.0 to 1.0.0). It changes
only with the maintainer's approval (RDM-1.8). Each version's plan is merged by the maintainer
before work starts (D-37).

## D-31 Geographic data: optional starter pack (2026-12-09)
The maintainer approved: no base map and no boundaries inside the program; each release
publishes an optional starter pack (world base map, country and region boundaries from open
sources) that the administrator installs with one command and may replace with its own.

## D-32 Architecture and Technology brought up to date (2026-12-09)
Technical decisions of the specification author.
- Storage: `object_store` is removed. It always brings `chrono` and `humantime`, declared
  unmaintained, and the maintainer accepts no unmaintained dependency. Ceyx writes the small
  S3 client it needs, as Accipiter did (its decision 0063). Object storage is S3-compatible.
- Parquet: `parquet` of Apache Arrow, on the same terms as `arrow`.
- ZIP: `zip`, already required by `rust_xlsxwriter`, behind the door `archive/`.
- Written inside: JWS signing and validation, canonical JSON, the result fingerprint.
- Architecture: server modules Edits, Events, Host, Configuration; browser module Host frame;
  the server recomputes the fingerprint (8.4).

## D-33 The specification takes its repository form (2026-12-09)
Technical decision of the specification author. The drafts become `spec/`, in the same form
as Accipiter's: one file per subject, generated index, error registry and coverage per
version. No rule changed. Chapters 2 and 10 received rule identifiers (ROL, DSG, LAY, KPI,
NAV, DSH, VIS, TBL, EDT) so that every rule can name its test; the conformance suite rules
became CFS-1.1 to CFS-1.3. Still to deliver before the issues of 0.1.0: the JSON Schemas and
examples of the contracts, and the repository files of chapter 23.

## D-34 Parallel issues and clean start of each milestone (2026-12-09, maintainer)
- The issues of a milestone are cut so that no two touch the same file and many sessions run
  at once (FLU-4.4 to FLU-4.6). The cut is made when the issues are written.
- The specification author starts every milestone from a cleared session; the handover is
  `spec/status.md` (FLU-14).

## D-35 End-to-end audit before the specification enters the repository (2026-12-09)
Asked by the maintainer; decisions of the specification author.
- No rule lives only in this log: drill became TBL-10, selection and cross-filter 10.9 (SEL),
  parity PRI-24, the move of a chart type between engines CHT-2.4.
- New rule files for what the scope promised without rules: model explorer (10.10, MDL), "What
  changed" (25, CHG), deployment (ADM-8), backup, restore and change of layout (STO-11.4 to
  STO-11.6), limits of an import file (EXP-7.4).
- PRI-1 everywhere: no state shows rows cut by a limit. `partial` means only that some of a
  panel's queries did not answer; over a limit a chart falls back to its table or is refused
  with the limit.
- One feed per server instead of one for the installation, announced before the act and read in
  any order (STO-5.1, STO-5.8): no competition between servers, no lost announcement.
- Limits of use are counted per server as a share of the limit (ADM-5.3): nothing is written
  per request.
- The roadmap states the form Ceyx uses until each call of Accipiter exists (RDM-4.3), and what
  it waits for from other modules is a numbered list inside the specification (RDM-5).
- A hosted piece is loaded by the browser only from Ceyx (CON-20.8). High contrast is a third
  theme (DSG-1.5).

## D-36 Cross-review by area and the corrections that followed (2026-12-09)
Asked by the maintainer; decisions of the specification author.
- Nine reviews (architecture, security, contracts, neighbors, business intelligence,
  performance, accessibility, clarity, traceability) were applied by area, each file by one
  writer, then joined here.
- Storage stays without a database. Every write is announced and then marked done; an
  announcement left unsettled is closed by a void step; condemned content is never named
  again; a server that cannot read storage for 10 seconds stops serving changes (STO-3, STO-5,
  STO-9).
- Speed and capacity are one chapter with numbers and the machines they are measured on (26,
  PRF). The configuration is one closed list of keys (27, CFG); a limit not in it is a
  constant.
- The HTTP form of both doors is fixed (11.8): routes, headers, status codes, cursors, the
  panel call and downloads. The rules of the check are one table of codes (CON-36).
- Ceyx asks Accipiter only for `accipiter:background`, never `accipiter:export`: the Ceyx
  server builds every file. Excel is built in memory under a cap (EXP-4.5).
- Additivity is the author's statement ("parts of a whole", CON-3.19), never decided by
  arithmetic. Rank is computed only over a complete set; rank 1 is the largest value unless
  the author sets "smallest first" (PVT-5.5).
- Exact decimal division has one rule (ENG-4.5); a value that cannot be computed says why.
- Comparisons move dates on the server with Menura's rule, or use the context metric the
  author names (CHT-4.8).

## D-37 Implementation runs on its own once the specification is merged (2026-12-10, maintainer)
The maintainer's approval is the merge of the specification and of each milestone's plan (in
`status.md`). From then on the specification author creates the issues of the plan, approves
them, starts and follows the implementation sessions and reviews their pull requests without
asking again (FLU-4.2, FLU-4.9, FLU-12). The maintainer still merges every pull request,
approves the reference images, and is consulted on product, scope, risk and cost (FLU-11).

## D-38 Release policy (2026-12-12, maintainer)
Versions are cut by theme and by date (RDM-8): each minor version has one theme and a target
date set when its plan is approved; on that date it ships with what is complete, and what is
not moves to a later version with its rules; when everything planned is complete and tested
before the date, it may ship earlier. Only complete items reach `main`; one week of
freeze before the date; patches only fix; no maintenance branches; breaking changes only in a
major version, announced one minor version ahead (before 1.0.0 the minor version takes that
place, RDM-1.1); a request of another project waits for the next planned release of its kind;
every release has notes for its users.

## D-39 Chart palettes (2026-12-13, maintainer)
Besides the default palette `ceyx`, Ceyx offers predefined chart palettes the author chooses per
dashboard, and the administrator may give one palette of the company (DSG-3.10, DSG-3.11). Every
palette passes the checks of DSG-3.5 in the four themes, and a company palette that fails one is
refused, saying which. Before, own chart palettes were left for after 1.0; the checks now carry
the risk to legibility that kept them out. They enter with Editor II (0.14.0). The interface's
colors (actions, focus, selection) remain the brand color of DSG-2.5. Every palette is made in
OKLCH by one method and approved by the maintainer from its sheet (DSG-3.12); the default
palette `ceyx` is made again that way before 0.2.0. The colorimetry is that of current
standards: gamut mapping by CSS Color 4, color blindness simulated also at partial severity,
and the APCA contrast of WCAG 3 printed as information beside the contrast of WCAG 2.2.

## D-40 Observation with people (2026-12-13, maintainer)
From 0.6.0 every release is tried by three to five people of its audience, watched by the
maintainer with a guide the specification author writes (TST-2.6). The specification already
holds the rules of interaction, visual design, data visualization, accessibility, interface
writing, color and motion; watching real people is the one practice no rule replaces.

## D-41 Side bar in sections, two levels (2026-12-13, maintainer)
The side bar of a dashboard shows every tab at once, each tab group as a section with its name
and a line before the next, and collapses to icons with the lines kept; it is not a tree that
opens and closes (NAV-3.23). A dashboard has at most two levels, tab groups and their tabs
(NAV-3.25, CON-2.13), so every layout shows it without hiding anything; the preference of the
open tab groups is gone (CON-19.6). No dashboard was stored before this change.

## D-42 The way of building a dashboard (2026-12-13, maintainer)
A dashboard is built as one object seen at three distances (the whole tab, the reader's size,
the panel alone in the workshop), never as separate charts or pages put together afterwards
(EDT-26, EDT-27). It starts from a question; every panel the author may see is a source without
anybody having saved it, a copy remembers its origin and is told when the original changes, and
copies become one linked panel in one step (EDT-28). Ceyx proposes whole arrangements by fixed
rules (EDT-29), and every answer offers the next question, whose answer is a new panel beside it
(EDT-30). A reader explores in the same place, within what the author allowed (DSH-10.7,
DSH-10.8). All of it is decided by written rules, with no assistant, and is carried by the edit
operations a program can use too (PRI-24).

## D-43 The first figure, compared (2026-12-23, specification author; for the plan of 0.5.0)
What UXQ-2.4 asks before the plan of 0.5.0, from the public documentation of seven professional
tools read on 2026-12-23 (the page of the single-figure card of each, and the page on versions of
two more) and one paper of interviews on trust in data (VIS 2024, arXiv 2407.14042). By function:

| What they do | How many | Ceyx | Reason |
|---|---|---|---|
| Compare with another value or period | 6 of 7; two comparisons at most | Taken: three (KPI-1.24) | — |
| Small trend under the figure | 4 of 7; one samples above 100 points | Taken: 2 to 60 periods, never sampled (KPI-1.20) | — |
| Color by rules on the value | 7 of 7; none says what happens without color | Taken, always with an icon and a text (KPI-2.1) | Color alone is not read by everybody (WCAG 1.4.1) |
| Target, bar or percentage | 4 of 7 | Taken; and new in 0.5.0: a target of a period in progress says "in progress" (KPI-1.2) | 40 % of the target on day 8 is not a bad month |
| Expected pace toward the target | 1 of 7 | Left | A straight line through a month is a figure nobody signed; an author names a to-date target of the model |
| One card per member of a field | 1 of 7 | Taken (KPI-1.13) | — |
| Images on a card | 1 of 7 | Left | An image loads from outside or carries data without a receipt; an icon serves |
| A prefix, a suffix or a factor typed by the author | 4 of 7 | Left | It can make a true figure false; the unit comes from the model (KPI-1.5) |
| Links from the card | 2 of 7 | Taken in 0.6.0 and later (KPI-1.17) | It needs drill and more than one tab |
| Alerts and summaries by mail | 1 of 7 | Later, 0.18.0 | It needs runs without a person signed in (RDM-5.38) |
| Written findings, outliers | 1 of 7 | Left until the model gives them (KPI-1.26) | No figure without a receipt (PRI-4) |
| See a past version, restore it, keep the history | Both | Taken | One keeps 20 versions; Ceyx keeps all (STO-6) |

**Where Ceyx is better, and the number that shows it:**

- Every figure has a signed receipt, verified before it is drawn, in at most 50 ms (PRF-1.5), and
  reached in two steps (RCT-1.3). None of the seven pages says how a reader checks a figure. The
  paper finds the need repeated, above all by those who only read, and no standard for it.
- A period in progress never gives a misleading percentage (KPI-1.2). One of the seven moves the
  date by a fixed number of days; the others do not say.
- A number is never cut with an ellipsis (KPI-1.6; one of the seven cuts it), nor rounded across a
  threshold (KPI-1.21). A screen reader hears one whole sentence (KPI-1.14); no page speaks of it.

**Not proved here:** a page that says nothing of a function does not prove the tool lacks it.
**Libraries:** the card is drawn by the own engine (D-1); no new library is needed.

## D-44 No backward compatibility before 1.0.0, compatibility after (2026-12-27, maintainer; for every project)
- Before 1.0.0 there is none, without exceptions: configuration, commands, API, contracts, schemas,
  stored data, backups and two versions at once. What is replaced goes in the same version with all its
  code, and only the current form is known (RDM-8.14).
- From 1.0.0 what is replaced works, with a notice, until the next major version, which deletes it. The
  data of the user and the contracts others read are kept as RDM-8.15 says.
- **History:** the first text of that day kept the stored data and the contracts of other projects always,
  before 1.0.0 too; the maintainer took those exceptions out the same day.
- **Reason:** nobody depends on Ceyx before 1.0.0, so an old form kept only adds code to maintain and
  a second way to do one thing; from 1.0.0 people do depend on it.
- **Rules it corrected:** CON-1.3, CON-1.15, CON-1.17, RDM-1.1, RDM-8.8 and REL-5.5 at once; those of
  RDM-8.16 with #864, in 0.5.0, with their code.

## D-45 The thumbnail of a dashboard is a drawing of its page, on a color of its own (2026-12-29, maintainer)
- **Decision:** DSG-12.7 and NAV-12.4. The first sketch, gray blocks with icons, was refused as plain.
- **What others do:** a picture of the real page, which shows the figures of who published to who may not see
  them; a cover someone chooses, which needs a hand for each dashboard; a gray outline of the blocks,
  safe and without charm.
- **Reason:** a drawing made from the definition alone is always there, never leaks, and is told apart at a
  glance by its layout and its color. The color comes from the `id`, so nothing new is stored.
- **Left out:** a panel drawn large over the page (it hides the layout), and a cover chosen by hand.
