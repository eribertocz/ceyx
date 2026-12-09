# 11. Contracts (level 3, draft, in parts)

Parts: 11.1 rules and list (approved) · 11.2 dashboard, panel, intent (approved) · 11.3 edit operations,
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

## 11.2 Dashboard, panel, intent (approved 2026-12-09, D-21)

These three contracts are the heart of parity (D-9): the editor, a program and an assistant
all write them, and nothing an author can do lives outside them.

### CON-2 `ceyx.dashboard`

- **CON-2.1.** One document holds the whole dashboard. It names catalog items; it never holds
  a query, a result or a number that is data.
- **CON-2.2.** Normal form. Before storing, the server removes every field that equals its
  default and orders nothing by itself (lists keep the author's order). Two dashboards that
  look and behave the same have the same bytes and the same identity (CON-1.5).
- **CON-2.3.** Defaults belong to a numbered set, `design_defaults`, named in the document. A
  release that changes a default adds a new set; a stored dashboard keeps looking as it did
  until an author moves it to the new set, as one undoable step.

| Field | Required | Type | Detail |
|---|---|---|---|
| `contract`, `contract_version` | Yes | string | `ceyx.dashboard` |
| `id` | Yes | string | Stable identifier of the dashboard |
| `kind` | No | string | `dashboard` (default) or `pattern` (panels may have empty places, each with a hint of what fits) |
| `name`, `description` | Yes, No | string | Shown in lists and search |
| `language` | Yes | string | Language of the author's texts |
| `design_defaults` | Yes | integer | CON-2.3 |
| `look` | No | object | Theme (`light`, `dark`, `reader`), density, palette, typeface, width (`full`, or `centered` with a maximum), colors by member |
| `navigation` | No | object | Layout (`tabs`, `side_bar`, `pages`, `long_page`) and whether the reader may change it (10.4) |
| `structure` | Yes | array | The tree: groups (`id`, `name`, children) and references to tabs; at most three levels |
| `tabs` | Yes | array | Each tab: `id`, `name`, `description`, placements, containers, `fit_to_screen`, `detail` (a detail tab, outside the navigation, with the fields it receives), `visible_when`, `screens` |
| `panels` | Yes | array | Each one a `ceyx.panel` body, or a link to a library panel: entry, version and `linked` |
| `filters` | No | array | CON-2.6 |
| `choices` | No | array | Choices for the reader (10.8): kind (`metric`, `field`, `date_level`, `panel_type`), options, default, the panels they act on, where the control sits |
| `interactions` | No | object | Cross-filter relations that differ from the default (D-10) and groups of panels that drill together (10.7) |
| `default_view` | No | object | A `ceyx.view_state`: what the reader finds on opening and what "Reset" returns to |
| `screen_mode` | No | object | Seconds per tab and the tabs it shows (10.4) |

- **CON-2.4.** Placement. A panel's place in a tab is `column`, `row`, `columns`, `rows` on
  the 24-column grid (10.2), its height mode (`fixed`, `automatic` with a maximum, `fill`) and
  `locked`. Two placements of one tab never overlap; a document that overlaps is rejected. A
  container is a panel with its own inner grid and placements.
- **CON-2.5.** Screens. `screens` holds, for `tablet` and `phone`, only what the author
  changed: the order and the hidden panels. Absent means automatic (10.2).
- **CON-2.6.** A filter: `id`; the field (CON-3.2), or one equivalent field per dataset when
  the same filter must reach panels of datasets that share no path (the author states the
  equivalence; the values offered come from the first); the control (`list`, `dates`, `range`,
  `yes_no`, or a model parameter); `scope` (`dashboard`, a group, a tab or a panel) with the
  panels added to it or taken out; `required`; the parent in a cascade; its label. Its default
  value lives in `default_view`, not in the filter.
- **CON-2.7.** A condition (`visible_when`) is a list of tests joined by "and", each chosen
  from: a filter has a value, has none, has exactly one; a choice has a given option; the
  screen is `computer`, `tablet` or `phone`. No other test exists.
- **CON-2.9.** Portable. A dashboard holds nothing of one installation or of one person: no
  folder, owner, permission, name or e-mail of anyone (those live in `ceyx.entry` and in the
  history). A dashboard exported from one Ceyx imports into another unchanged; what the other
  lacks (a panel type, a palette, a catalog item) is named one by one in the check, never
  dropped in silence.
- **CON-2.10.** One schema per panel type. The schema of `panels` is a choice by `type`, so
  an error names the exact option of the exact type, and a program can read from the schema
  alone what each type accepts.
- **CON-2.8.** Every identifier a dashboard uses must resolve inside it (CON-1.14): a
  placement to a panel, a scope to a tab, a choice to its panels. A panel placed in no tab is
  a finding of the check, not an error.

### CON-3 `ceyx.panel`

- **CON-3.1.** A panel has four parts: what it is (`type`, titles), `data`, `look`,
  `behavior`. The types, the places each type has and the options each accepts are listed in
  `ceyx.capabilities`; a place or option the type does not have is rejected.
- **CON-3.2.** A catalog item is named by `reference` (the model's name, as Menura's query
  takes it) and, when the model declares it, `id`. Ceyx resolves by `id` first, so a renamed
  item keeps working; without `id`, a rename is a broken reference (10.8).

| Part | Field | Detail |
|---|---|---|
| Identity | `id`, `type`, `title`, `subtitle`, `description` | `description` is what a screen reader says; the check asks for it |
| Data | `places` | For each place of the type, its items in order. An item is a metric or a field, with optional date level, label, short format (`thousands`, `millions`, decimals shown) |
| Data | `calculations` | Only the four of PRI-2: `difference`, `percent_difference`, `percent_of`, `rank`, each naming the items it uses. No formula field exists |
| Data | `comparison` | `previous_period`, `same_period_last_year` or `target`; a target is a metric, or a constant marked "author's reference" |
| Data | `filters`, `date_range` | The panel's own filters (CON-3.6). Relative dates as unit, count and "include current" |
| Data | `order`, `limit` | Order by any item; top N with or without "Other" (10.7) |
| Data | `reference_values` | A metric, or a typed constant with its label (10.6) |
| Data | `paths` | The author's answer when the model offers more than one path between datasets |
| Look | options of the type | Legend, axes, labels, size mode, what hides first when small; only what differs from the default (CON-2.2) |
| Look | `empty_text` | The author's sentence for "no results" (10.5), instead of the standard one |
| Look | `format_rules` | Ranges on the value, on the percentage of the target or on the change; each with a status, a color of the palette, an icon and a text |
| Behavior | `cross_filter` | Whether it sends and whether it receives (D-10) |
| Behavior | `drill` | The path of fields, the way it opens (`in_place`, `beside`, `detail_tab`), the detail tab (D-5, 10.7) |
| Behavior | `detail_window` | Up to three more values and one small panel (10.8) |
| Behavior | `visible_when` | CON-2.7 |
| Notes | `notes` | Each: `id`, the anchor (a date, a range, a point) and its text |

- **CON-3.3.** Panels without data use the same contract: `text` (blocks of heading,
  paragraph and list; runs of text with bold, italic and link; and live values, each a metric
  with its filters, never a typed figure), `image` (a file of the dashboard and a required
  description), `button` (one action from the list of 10.8 and its target).
- **CON-3.4.** A color is always a slot of the palette or a status, never a free color code,
  so that themes, contrast and color-blind safety hold for every dashboard.
- **CON-3.6.** A filter is structure, never text: a field, one operator of a closed list and
  typed values. Operators: `is`, `is_not`, `one_of`, `none_of`, `between`, `greater_than`,
  `at_least`, `less_than`, `at_most`, `contains`, `starts_with`, `ends_with`, `is_empty`,
  `is_not_empty`; each is offered only for the field types it fits. Filters of a panel are
  joined by "and". Values are typed by the catalog: text, number (decimal string), date,
  instant, boolean.
- **CON-3.7.** One writer. Menura's query takes its filter as text in its expression
  language. Only the planner writes that text, from the structure of CON-3.6, quoting every
  name and every value by Menura's rules. No value an author, a reader or a program gives is
  ever joined to that text by any other code. A test suite of hostile values (quotes,
  comment marks, control characters, very long text) proves that each one arrives as the same
  value and changes nothing else in the query.
- **CON-3.8.** A linked library panel is used as it is: the dashboard may change only its
  title and its place. Any other change is made in the library panel, or after unlinking.
- **CON-3.5.** A panel never refers to a place on the screen or to another dashboard, so the
  same panel body can be a library panel.

### CON-4 `ceyx.intent`

- **CON-4.1.** An intent says only what is asked: `purpose` (one of `figure`, `trend`,
  `comparison`, `breakdown`, `share`, `ranking`, `relationship`, `table`, `map`), `metrics`,
  `by`, `split_by`, and optionally `date_range`, `comparison`, `top` and `title`.
- **CON-4.2.** Ceyx completes it into a full `ceyx.panel` by the suggestion rules of 10.8.
  The rules carry a version, listed in capabilities: the same intent, rules version and
  catalog always give the same panel, byte for byte.
- **CON-4.3.** The answer is the completed panel and the list of what Ceyx decided, each with
  its reason, so that a program can explain or change it. An intent is never stored: what is
  stored is the panel.
- **CON-4.5.** An intent is accepted wherever a panel body is: in the edit operation that
  adds a panel, and in the empty places of a pattern. A program can so build a whole dashboard
  from a pattern and a list of intents, and Ceyx lays it out.
- **CON-4.4.** An intent that cannot be satisfied (items that cannot be combined, a purpose
  the items do not fit) is an error that says which part and what would fit; Ceyx never
  swaps an item for another.

### Limits [Default]

| What | Limit |
|---|---|
| Size of a dashboard document | 2 MB |
| Tabs per dashboard; panels per tab | 100; 60 |
| Filters; choices per dashboard | 50; 20 |
| Items per place; notes per panel | 20; 50 |
| Length of a name; of a text block | 200; 10 000 characters |

### Example (shortened)

```json
{
  "contract": "ceyx.dashboard",
  "contract_version": "1.0.0",
  "id": "d_7k2m",
  "name": "Sales 2026",
  "language": "es",
  "design_defaults": 1,
  "structure": [{ "tab": "t_summary" }],
  "tabs": [{
    "id": "t_summary",
    "name": "Summary",
    "placements": [{ "panel": "p_region", "column": 1, "row": 1, "columns": 12, "rows": 20 }]
  }],
  "panels": [{
    "id": "p_region",
    "type": "bar",
    "title": "Sales by region",
    "data": {
      "places": {
        "value": [{ "metric": { "reference": "SALES" } }],
        "by": [{ "field": { "reference": "STORE.REGION" } }]
      },
      "order": [{ "by": "value", "direction": "descending" }]
    }
  }],
  "filters": [{
    "id": "f_region",
    "field": { "reference": "STORE.REGION" },
    "control": "list",
    "scope": { "level": "dashboard" }
  }]
}
```

### Verification

Menura's specification, read 2026-12-09:

- The wide-table `filter` is a text in Menura's expression language (closed subset of Apache
  Ossie's). It accepts comparison, `IN`, `BETWEEN`, `LIKE`, `ILIKE`, `IS NULL`, `AND`, `OR`,
  `NOT`; text literals escape `'` as `''`. Every operator of CON-3.6 maps to it.
- A filter may not span datasets (`E_CROSS_DATASET_FILTER`): the reason for the equivalent
  fields of CON-2.6.
- Out of Menura's version 1: filters on the value of a metric. So "only regions with sales
  over X" waits for the model; the check says so.
- Stable `id` of model items comes with Menura 1.4.0; until then a rename breaks references
  and the editor offers the replacement by search (10.8).

### To verify

- Whether `LIKE` in Menura accepts an escape character, needed by `contains` when the value
  itself holds `%` or `_`.
- Request P-3 (pending, to Menura): a structured form of filter, with values apart from the
  text, so that no producer has to write expression text.
