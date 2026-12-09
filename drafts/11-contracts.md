# 11. Contracts (level 3, draft, in parts)

Parts: 11.1 rules and list (approved) · 11.2 dashboard, panel, intent · 11.3 edit operations,
check report, change summary · 11.4 viewing (view state, panel request, panel result, export
request) · 11.5 service (capabilities, error, activity record) · 11.6 library and access ·
11.7 host (pieces of other modules).

## 11.1 Rules and list (approved 2026-12-09, D-20)

### CON-1 What a contract is

- **CON-1.1.** A contract is a JSON document with a fixed form. It carries `contract` (its
  name) and `contract_version` (semantic version). Each contract has a JSON Schema and at least
  one valid example, published with every release of Ceyx. The schema is the authority: the
  field tables of this chapter are generated from it and a test compares them.
- **CON-1.2.** Strict reading. A document with an unknown `contract`, an unsupported
  `contract_version` or a field the schema does not name is rejected with a `ceyx.error` that
  says where. Nothing is ignored silently: this is what makes the parity test (D-9) mean
  something.
- **CON-1.3.** Versions. Within one major version only optional fields are added. Until Ceyx
  1.0.0 a contract MAY change between minor versions, listed in the release notes; at 1.0.0
  all are frozen.
- **CON-1.4.** Stored documents are never rewritten (8.9). A stored document of an older
  version is brought to the current one when it is read, by a pure function with one test case
  per version step; the stored bytes stay as they were.
- **CON-1.5.** One canonical form. A stored document is written in the JSON Canonicalization
  Scheme (RFC 8785); its identity is the SHA-256 of those bytes. The same content always gives
  the same bytes and the same identity, on every platform.
- **CON-1.6.** Identifiers inside a document (panel, filter, tab, group) are stable: they do
  not change when the item is renamed or moved, and other documents and addresses refer to
  them. Ceyx creates them through its randomness port; a program MAY give its own, and a
  repeated one is an error.
- **CON-1.7.** Text is text. Every string an author or a program writes is shown as text and
  never executed or read as markup (PRI-16). A contract has no field for code, HTML, SQL or a
  formula.
- **CON-1.8.** No business data. A contract owned by Ceyx never stores a result value; the
  only ones that carry values are `ceyx.panel_result` and the export stream, which pass and
  are not stored (8.1).
- **CON-1.9.** Numbers that are data travel as decimal strings, never as binary floating
  point (PRI-2); numbers that are layout (columns, rows, pixels) are integers.
- **CON-1.10.** The same contracts serve the browser, the program door and, when it exists,
  the MCP door: no door has a private form.
- **CON-1.11.** One source. The JSON Schema (draft 2020-12) is written once; the Rust types of
  the server, the TypeScript types of the browser, the field tables of this chapter and the
  documentation of the program door are generated from it. A hand-written copy of a contract's
  form is not allowed, and CI fails when a generated file differs from the schema.
- **CON-1.12.** Common forms, the same in every contract: names in `snake_case`; instants in
  RFC 3339, UTC; dates without time as `YYYY-MM-DD`; languages as BCP 47 tags; text in Unicode
  NFC; an absent field means "not set" and `null` is never written; the order of a list is
  meaningful and kept.
- **CON-1.13.** Limits. Every contract states its maximum size, depth, number of items per
  list and length of each text. A document over a limit is rejected before it is read further,
  with the limit in the error. The limits are in `ceyx.capabilities`.
- **CON-1.14.** References are checked. A document that names a panel, a filter, a tab, a
  folder or a catalog item that does not exist is rejected or, when the item belongs to the
  model and has gone, marked as a broken reference (10.8); a dangling reference is never kept
  in silence.
- **CON-1.15.** A change is proven compatible. CI compares each schema with the one of the
  last release: a change that would reject a document valid before, or change its meaning,
  fails unless the major version rises. Every example of every past release of the same major
  version must still be read.
- **CON-1.16.** A test kit for others. Each release publishes, per contract, valid examples
  and invalid ones with the error each must give. A program or another module proves with
  them that it writes and reads the contract correctly, without a running Ceyx. Ceyx's own
  tests use the same files.
- **CON-1.17.** A client says what it speaks. Each request names the major version of the
  contracts it uses; Ceyx answers in that version while it supports it, and `ceyx.capabilities`
  lists the supported ones and the date an older one stops, at least one minor release ahead.
- **CON-1.18.** Round trip. Reading a valid document and writing it again gives the same
  canonical bytes; a test proves it for every example.
- **CON-1.19.** Errors of a contract are precise: the code, the place as a JSON Pointer
  (RFC 6901) and, when it is known, the accepted values. One document may return several
  findings at once, in a fixed order.
- **CON-1.20.** The schemas, examples and test kit are published under the project's licence,
  at a fixed address per version, so that anyone can build on them.

### Contracts Ceyx owns

| Group | Contract | What it is | Written by | Read by | Stored |
|---|---|---|---|---|---|
| Dashboard | `ceyx.dashboard` | The dashboard definition: structure (groups, tabs), layout, panels, filters, choices for the reader, conditions, buttons, look, notes, screens. A pattern is a dashboard with empty places | Editor, programs | Server, browser | Yes |
| Dashboard | `ceyx.panel` | One panel in full: type, places, look, behavior. Used inside a dashboard, as a library panel and for a chart made outside a dashboard | Editor, programs | Server, browser | Yes |
| Dashboard | `ceyx.intent` | The short form of a panel: only what is asked (metric, fields, purpose). Ceyx completes it into a `ceyx.panel`, the same intent always giving the same panel | Programs, "add by typing" | Server | No |
| Work | `ceyx.edit` | A list of edit operations on a draft, applied all or none | Editor, programs | Server | In the draft's history |
| Work | `ceyx.check_report` | The findings of the check: level, code, place, reason, suggested fix as a `ceyx.edit`; queries and cost class | Server | Editor, programs | No |
| Work | `ceyx.change_summary` | The differences between two versions of a dashboard, as data; the words are the interface's | Server | Editor, history | No |
| Viewing | `ceyx.view_state` | What a reader has set: tab, filter values, choices, selection, drill. It is what the address and a personal view hold | Browser | Server, browser | Personal views; long states under a short identifier |
| Viewing | `ceyx.panel_request` | The request for a panel's data: dashboard, version, panel, view state, part asked (values, totals, block of a pivot, level) | Browser | Server | No |
| Viewing | `ceyx.panel_result` | The answer: columns, rows, values calculated in Ceyx marked with their formula, state of the panel, freshness, the receipt | Server | Browser | Never |
| Viewing | `ceyx.export_request` | Export of what is shown: panel or tab, view state, format | Browser, programs | Server | No |
| Service | `ceyx.capabilities` | What this Ceyx can do for the identity that asks: versions, contracts, panel types and their places, edit operations, limits, languages. The command palette and the editor are built from it | Server | Browser, programs | No |
| Service | `ceyx.error` | Every error, through any door: code of the registry, place, message, what to do | Server | All | No |
| Service | `ceyx.event` | What the server tells an open browser or program without being asked: a new version was published, another author opened the draft, the draft was saved, the session is about to end | Server | Browser, programs | No |
| Service | `ceyx.activity_record` | One record of the activity log | Server | Administration | Yes |
| Library | `ceyx.entry` | What a list shows of a dashboard or a library panel: name, folder, owner, versions, state (draft, published, in trash) | Server | Browser, programs | Yes |
| Library | `ceyx.folder` | A folder and who may view or edit it | Administration | Server | Yes |
| Library | `ceyx.public_link` | A public link: dashboard, pinned version, expiry, limits; never the password itself | Administration | Server | Yes |
| Host | `ceyx.ui_manifest` | What a module contributes to the frame: its pieces, where each mounts, its origin and integrity, the permissions it needs, the minimum host version | The module | Ceyx | Configuration |
| Host | `ceyx.ui_message` | The messages between the frame and a piece | Both | Both | No |
| Host | `ceyx.design_tokens` | The design of 10.1 as design tokens, in the W3C Design Tokens format | Ceyx | Modules | Published with each release |
| Host | `ceyx.search_entry` | What a module gives to the common search | The module | Ceyx | No |
| Host | `ceyx.reference` | A stable reference to an object of any module, so that links between modules survive renames | All | All | Inside other documents |

### Contracts Ceyx consumes and never changes

| From | Contract | Used for |
|---|---|---|
| Accipiter | `accipiter.capabilities` | What this Accipiter allows; versions; limits |
| Accipiter | `accipiter.session` | The session of an open dashboard; reference time of "today" |
| Accipiter | `accipiter.catalog` | The catalog of the person (editor, exploration, Delivery) |
| Accipiter | `accipiter.request` | Every query the planner builds; inside it, Menura's query (`menura.query`) |
| Accipiter | `accipiter.result` | Results in `json`; Arrow streams for large ones |
| Accipiter | `accipiter.receipt` | The signed receipt of every result |
| Accipiter | `accipiter.error` | Errors, mapped to `ceyx.error` without losing the code |
| Accipiter | `accipiter.job` | Long exports and heavy queries in the background |
| Accipiter | Values of a field (DIS-5), "what can be combined" (DIS-3.2), "check and estimate" (JOB-7) | Filter lists and the editor's catalog card; dimmed items; cost of a panel |
| Identity provider | OpenID Connect discovery, ID token, access token (RFC 9068 when offered) | Sign-in (chapter "Sign-in") |
| Design Tokens Community Group (W3C) | Design Tokens Format Module 2025.10 | Form of `ceyx.design_tokens` |

Ceyx consumes nothing from Menura or Mergus directly: the Menura query travels inside
`accipiter.request`, and the model reaches Ceyx only as `accipiter.catalog` (R4 of the master
document). The exact versions each release supports are in its compatibility matrix. Ceyx
writes no examples of consumed contracts: its tests use the ones the owner publishes.

### Verification

- Design Tokens Format Module 2025.10: first stable version, final report of the W3C Design
  Tokens Community Group dated 2025-10-28. It is a community group report, not a W3C standard
  (checked 2026-12-09 at designtokens.org and w3.org).
- `accipiter.catalog` (Accipiter's specification, read 2026-12-09) carries label, description,
  unit, synonyms, owner and certification of each item; the sample of members comes from
  "values of a field" (DIS-5). Nothing the editor's catalog card shows is missing.

### To decide later

- The release in which Ceyx mounts pieces of other modules: with the maintainer at 11.7
  (Mergus needs the host contracts by its phase 0.9).
