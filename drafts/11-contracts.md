# 11. Contracts (level 3, approved 2026-12-09, D-20 to D-27)

Parts: 11.1 rules and list (approved) · 11.2 dashboard, panel, intent (approved) · 11.3 edit operations,
check report, change summary (approved) · 11.4 viewing (view state, panel request, panel result, export
request) (approved) · 11.5 service (capabilities, error, event, activity record) (approved) · 11.6 library and access (approved) ·
11.7 host (pieces of other modules) (approved).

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

## 11.3 Edit operations, check report, change summary (approved 2026-12-09, D-22)

### CON-5 `ceyx.edit`

- **CON-5.1.** An edit is the only way a draft changes. The editor, a program and an
  assistant send the same document; the editor has no other path (D-9).
- **CON-5.2.** Operations have meaning. An operation says what is done ("move this panel to
  that tab"), not which bytes change. The list is closed and is in `ceyx.capabilities`; an
  unknown operation is rejected.
- **CON-5.3.** All or none. The operations of one edit apply in order on the draft named by
  `base`; if one fails, nothing is saved and the error names the operation by its position
  and gives the reason.

| Field | Required | Detail |
|---|---|---|
| `contract`, `contract_version` | Yes | `ceyx.edit` |
| `dashboard` | Yes | The dashboard whose draft changes |
| `base` | Yes | Identity of the draft version the edit was made on (CON-1.5) |
| `operations` | Yes | At least one, at most 500 [Default] |
| `mode` | No | `apply` (default), `try` or `propose` (CON-5.9, CON-5.10) |
| `if_changed` | No | `fail` (default) or `apply_if_untouched` (CON-5.6) |
| `key` | No | Repeating the same edit with the same key gives the first answer and changes nothing again |
| `note` | No | A sentence for the history |
| `program` | No | The name the program gives itself, shown in the history. Who acts is always the signed-in person of the token, never a field of the document |

Operations, by family:

| Family | Operations |
|---|---|
| Dashboard | `set_dashboard` (name, description, look, navigation, screen mode), `set_default_view`, `use_design_defaults` |
| Structure | `add_tab`, `remove_tab`, `add_group`, `remove_group`, `rename`, `move_in_structure` |
| Panels | `add_panel` (a panel body, an intent or a library panel), `remove_panel`, `duplicate_panel`, `place_panel` (tab, position, size, height mode, lock), `set_panel_type`, `set_place`, `set_option`, `set_text`, `copy_look`, `link_library_panel`, `unlink_library_panel` |
| Data of many panels | `replace_item` (one metric or field by another in the whole dashboard) |
| Filters and choices | `add_filter`, `remove_filter`, `set_filter`, `set_scope`, `add_choice`, `remove_choice`, `set_choice` |
| Behavior | `set_cross_filter`, `set_drill`, `set_condition`, `set_detail_window`, `set_button` |
| Screens | `set_screen_order`, `hide_on_screen`, `return_to_automatic` |
| Notes | `add_note`, `set_note`, `remove_note` |

- **CON-5.4.** Places by themselves. `add_panel` and `duplicate_panel` without a position put
  the panel in the first free gap in reading order, at the suggested size of its type (10.2);
  the same draft and edit always give the same place. No operation can leave two panels
  overlapping.
- **CON-5.5.** The answer of an applied edit: the identity of the new draft version; the
  identifiers given to new items, in order; the **inverse edit**, which returns the draft to
  `base`; the findings of the check on what changed; and the words of each operation as data
  (operation, item names), from which the interface writes the list of steps (10.8).
- **CON-5.6.** Someone saved first. When `base` is no longer the last version: with `fail`
  the edit is refused with the identity of the last version and the `ceyx.change_summary`
  between the two; with `apply_if_untouched` it is applied on the last version only if none
  of the items it reads or changes was changed since `base`, and refused the same way
  otherwise. Nothing is ever merged by guessing.
- **CON-5.7.** Undo is an edit. The editor undoes by sending the inverse edit, so undo and
  redo follow every rule of this contract and stay in the history. An inverse is exact: the
  draft after it has the same identity as before the edit.
- **CON-5.8.** An edit may leave the draft unfinished (a panel that still lacks a metric):
  that is a finding, not an error. It is refused only when the result would not be a valid
  `ceyx.dashboard`.
- **CON-5.9.** `try` applies nothing: it answers what `apply` would answer, plus the
  `ceyx.change_summary`. A program uses it to check before acting.
- **CON-5.10.** `propose` saves the edit beside the draft, not in it. The person sees each
  operation on the canvas and accepts or rejects (10.8). An operation that needs another (it
  places a panel that another one adds) is accepted or rejected with it; the answer of
  `propose` says which go together. Accepted operations become a normal edit by that person,
  with the proposer named in the history. A proposal made on a `base` that has changed is
  shown as "out of date" and must be asked again.
- **CON-5.11.** There is no operation to publish, share, give permissions or create a public
  link: those are acts of a person in the interface (D-9), outside this contract.
- **CON-5.12.** Every applied edit is kept in the draft's history with the person, the door
  it came through, the declared program, the instant (clock port) and its note. The history
  of a draft is the list of its edits; replaying them from an empty dashboard gives the same
  draft, and a test proves it.

### CON-6 `ceyx.check_report`

- **CON-6.1.** The check reads a draft or a published version and answers a report. It runs
  no query on data: it reads the definition and the person's catalog, and asks Accipiter only
  "check and estimate" (JOB-7).
- **CON-6.2.** Same input, same report: the same definition, catalog version and rules
  version give the same findings in the same order (tab, then panel in reading order, then
  code).

| Field | Detail |
|---|---|
| `dashboard`, `version` | What was checked (identity) |
| `catalog_version`, `rules_version` | Against which catalog and which set of rules |
| `publishable` | `false` when a finding blocks |
| `findings` | CON-6.3 |
| `queries` | Per tab and per panel: number of queries, cost class as Accipiter gives it (`light`, `medium`, `heavy`, `unknown`), and how many are already cached |
| `needs` | What the definition uses that this Ceyx or this catalog lacks, one by one (CON-2.9) |

- **CON-6.3.** A finding: `level` (`blocks`, `warning`, `advice`); `stage` (`form`, `catalog`,
  `quality`, `accessibility`, `speed`); `code` of the registry; `place` (tab, panel and the
  exact field as a JSON Pointer); `reason` as a code with its values, which the interface
  writes in the reader's language; `rule` (the rule of this specification it comes from); and
  `fixes`.
- **CON-6.4.** A fix is a `ceyx.edit`, applied like any other and undone the same way. Each
  says whether it is `safe` (the figures asked do not change) or a `choice` (they do, or there
  are several ways); a `choice` is never applied without the person choosing.
- **CON-6.5.** Levels are fixed by the rule, not by the author. A `warning` may be accepted by
  an author with a written reason; the acceptance is an edit (`set_option` on the item), is
  kept in the history and shows in the report as "accepted by" with the reason. A `blocks`
  finding cannot be accepted.
- **CON-6.6.** The check can be asked for the whole dashboard, one tab or one panel; the
  editor asks per panel while the author works (10.8).
- **CON-6.7.** Every quality rule has a stable code, the section it enforces (10.2 to 10.8)
  and a test case that triggers it and one that does not. A release that adds or changes a
  rule raises `rules_version`; a published dashboard is never unpublished by a new rule: the
  finding appears at the next edit.

### CON-7 `ceyx.change_summary`

- **CON-7.1.** The differences between two versions of a dashboard, as data. The interface
  writes the words; a program reads the same document.

| Field | Detail |
|---|---|
| `from`, `to` | The two versions (identities) |
| `changes` | Each: `kind` (`added`, `removed`, `changed`, `moved`, `renamed`), the item (its type, `id` and name), the fields that differ with the value before and after, and `effect` |
| `counts` | Number of changes per kind and per effect |
| `conflicts` | Only when comparing three versions (CON-7.4) |

- **CON-7.2.** Items are matched by their stable `id` (CON-1.6): a panel that moved and was
  renamed is one change of the same panel, never "one removed, one added".
- **CON-7.3.** `effect` says what the change touches: `figures` (the queries planned for the
  item differ, so the numbers a reader sees may change), `look`, `structure` or `behavior`.
  `figures` is decided by planning both versions and comparing the queries (8.3: planning is
  a pure function), not by guessing from the field name. The publish summary shows `figures`
  changes first.
- **CON-7.4.** Three versions. Given a common `base` and two versions made from it, the
  summary also lists `conflicts`: the items both changed, with both values. It is what the
  second author sees on an edit conflict (2.5, 10.8) and what CON-5.6 answers.
- **CON-7.5.** A summary holds definition content only: names, options, identifiers. It can
  hold no figure, because a definition holds none (CON-2.1).
- **CON-7.6.** Same pair of versions, same summary, same order (the order of the newer
  version, removed items last).

### Example (shortened)

```json
{
  "contract": "ceyx.edit",
  "contract_version": "1.0.0",
  "dashboard": "d_7k2m",
  "base": "sha256:9f2c…",
  "program": "assistant",
  "mode": "propose",
  "operations": [
    { "do": "add_panel", "tab": "t_summary",
      "intent": { "purpose": "trend", "metrics": [{ "reference": "SALES" }],
                  "by": [{ "reference": "CALENDAR.DATE", "date_level": "month" }] } },
    { "do": "set_scope", "filter": "f_region", "add": ["$1"] }
  ]
}
```

`$1` names the item the first operation creates, so that later operations of the same edit
can use it before it has an identifier.

### Verification

- Accipiter's "check and estimate" (JOB-7.5) counts toward requests per minute and consumes no
  daily quota. So the check asks it once per distinct query and keeps the answer for the visit
  while the query does not change.

## 11.4 Viewing: view state, panel request, panel result, export request (approved 2026-12-09, D-23)

### CON-8 `ceyx.view_state`

- **CON-8.1.** What a reader has set on a dashboard, and nothing else. It is what the address
  holds, what a personal view saves, what the author's `default_view` is and what back and
  forward move through (10.4).
- **CON-8.2.** Only differences. A view state holds only what differs from the dashboard's
  `default_view`; the empty state is the author's dashboard. The same choices always give the
  same bytes (CON-1.5).

| Field | Detail |
|---|---|
| `dashboard` | The dashboard it belongs to |
| `tab` | The open tab; for a detail tab, also what it received |
| `filters` | Per filter `id`: its values (typed, CON-3.6), "all except", a range, or relative dates |
| `choices` | Per choice `id`: the option taken (10.8) |
| `selections` | Marks chosen on panels (cross-filter): panel, field, members |
| `drill` | Per panel: the path walked (field and member at each step) and how it is open |
| `panels` | Per panel, what the reader changed without editing: order, date level, type, expanded members, swapped rows and columns, hidden or pinned items (SC-5, 10.7) |
| `full_screen` | The panel shown full screen, if any |

- **CON-8.3.** A reader can set only what this contract names, each from closed lists. There
  is no field for a query, an expression or a free panel: exploring never widens what the
  dashboard may ask.
- **CON-8.4.** Never out of date in silence. A view state names items by stable `id`. When a
  newer version of the dashboard no longer has one (a filter removed), that part is dropped
  and the reader is told which; the rest applies.
- **CON-8.5.** In the address. The state travels in the fragment of the address (after `#`)
  when it is short, at most 1 500 characters [Default]; otherwise as a short identifier of a
  stored state. It is never in the path or the query string, so the values a person chose do
  not reach server logs, proxies or the `Referer` of another site.
- **CON-8.6.** A stored state is written once and named by its identity, so the same state
  gives the same short address. It can be opened only by someone who may view the dashboard,
  and Delivery (8.5) removes from it what that person's catalog does not have. It is kept
  while it is used and for 13 months after its last use [Default]; opening an expired one
  opens the dashboard as the author left it and says so.
- **CON-8.7.** A view state holds values a person chose (members of a field, dates), never a
  result. Whoever can open the view reads those values as text; the interface says so when a
  view is saved or shared, as it does for the author's texts (2.4).
- **CON-8.8.** On a public link the state may set only the filters and choices of the pinned
  version; anything else is refused.

### CON-9 `ceyx.panel_request`

- **CON-9.1.** The browser asks for data by naming things, never by sending a query (8.3):
  the dashboard, its version, the panels and the view state. The planner alone turns that into
  Menura queries.

| Field | Required | Detail |
|---|---|---|
| `contract`, `contract_version` | Yes | `ceyx.panel_request` |
| `open` | Yes | The identifier of this opening of the dashboard, given by the server; behind it the server keeps the Accipiter session |
| `dashboard`, `version` | Yes | A published version or the person's draft |
| `view` | Yes | A `ceyx.view_state`, or the identifier of a stored one |
| `asks` | Yes | One or more, each: `ask` (an identifier the browser gives), `panel`, `part` and `sequence` |

- **CON-9.2.** `part` is one of: `values`; `totals` (their own queries, 10.7); `block` (a
  range of rows and columns of a pivot table); `level` (the next level of a drill);
  `count` (how many members the next level has, before drilling); `members` (the values a
  filter offers, with search text and paging, marking the ones without data); `detail_window`
  (the small panel of 10.8).
- **CON-9.3.** One call, many panels. The server plans all the asks together, sends identical
  queries once, and passes them to Accipiter as one batch in the session (API-5). Each answer
  comes back on its own as soon as it is ready; a slow panel never holds the others.
- **CON-9.4.** `sequence` grows per panel with each new ask. The server answers with the same
  number, and the browser discards an answer older than the last it asked (10.4).
- **CON-9.5.** Cancelling. The browser cancels by `ask`, or by closing the call. The server
  then cancels the queries nobody else waits for in Accipiter (API-6.2). A panel that leaves
  the view, a changed filter and a closed tab all cancel.
- **CON-9.6.** The server refuses an ask for a panel that is not in that version, for a
  panel hidden by its condition, or with a view state the version does not allow. For the
  public, only published panels of the pinned version.
- **CON-9.7.** "Today" is never sent by the browser: relative dates are resolved by the
  planner against the reference time of the session (PRI-12).

### CON-10 `ceyx.panel_result`

- **CON-10.1.** One answer per ask. It is delivered only after the server verified the
  signature of every receipt in it (8.4); a result without a valid receipt becomes an error.

| Field | Detail |
|---|---|
| `ask`, `panel`, `part`, `sequence` | What it answers |
| `state` | `ready`, `no_results`, `waiting_for_filter`, `partial`, `not_current` or `error` (10.5; "loading" and "updating" are the browser's) |
| `columns` | Each: name, the item of the panel it answers (place and position), logical type as Accipiter gives it, label, unit and format |
| `rows` | The values, written exactly as Accipiter writes them (decimals as strings); never rounded or converted by the server |
| `calculated` | The columns Ceyx computed (PRI-2), each with its kind and the columns it used, so the interface marks them "calculated in Ceyx" |
| `receipts` | One per query that fed the answer: its role (`values`, `totals`, `comparison`...), the signed receipt as Accipiter gave it, and its identifier |
| `data_as_of`, `confidence`, `notices` | Taken from the receipts, the oldest and the weakest of them, for the panel's freshness mark |
| `partial` | When `state` is `partial`: what is missing and why (a limit, a query that failed while others answered) |
| `more` | For blocks and members: the total count and whether more remain |
| `error` | A `ceyx.error`, when `state` is `error` |
| `timing` | Milliseconds in Accipiter and in the Ceyx server, and which queries came from the cache (10.8, "Speed") |

- **CON-10.2.** Large answers (pivot blocks, long tables) travel as an Arrow stream passed on
  from Accipiter without being rebuilt, preceded by the same fields above without `rows`. The
  server's memory does not grow with the size of a result (8.2).
- **CON-10.3.** A result is never stored and never logged, by the server or by the browser
  beyond the open tab (8.1). Every answer forbids keeping it (`Cache-Control: no-store`).
- **CON-10.4.** `no_results` and `waiting_for_filter` are states, not errors: the first
  carries its receipt (the query ran and found nothing), the second no receipt (nothing ran).
- **CON-10.5.** The answer never carries the query, the SQL, physical names or anything of
  another person.
- **CON-10.6.** A calculated value uses the exact decimals of `rows`; the same rows give the
  same calculated values on every platform, on screen and in exports alike.

### CON-11 `ceyx.export_request`

- **CON-11.1.** An export is "what I see, as a file": a panel or a tab, with a view state,
  in a format. It is asked by naming things, like a panel request, and follows the same
  refusals (CON-9.6) and the permissions of section 2.

| Field | Detail |
|---|---|
| `open`, `dashboard`, `version`, `view` | As in CON-9 |
| `what` | A panel, or a tab (Excel only: one sheet per panel) |
| `format` | `csv`, `xlsx` or `parquet`; the ones allowed are in capabilities |
| `options` | Structure kept or flat (pivot, 10.7); language of names and of number and date formats; whether calculated columns are included |

- **CON-11.2.** The server runs the plan again in the same session, so the file has the
  figures of the screen: same publication, same "today". When the session has ended, the
  export says the data may differ from the screen and carries its own receipts.
- **CON-11.3.** Never cut. An export that would exceed a limit is refused with the limit and
  what would fit; a shortened file is never delivered (scope). A long export runs as a
  background job in Accipiter and the person is told when it is ready (`ceyx.event`).
- **CON-11.4.** Every file carries its receipts: in Excel, a sheet; in CSV and Parquet, a
  receipt file beside it in the same download. Totals are written as values, never as
  formulas (10.7).
- **CON-11.5.** The server streams the file and stores nothing. The file name is fixed by
  rule from the dashboard, the panel and the data time, the same on every platform.

### Verification

- Accipiter's specification, read 2026-12-09: a batch takes up to 50 requests [Default] and
  needs a session (API-5.1); each result is collected on its own (API-5.3);
  `DELETE /v1/requests/{id}` cancels a request, and closing the connection cancels too
  (API-6.2, API-6.3). This closes the point left open in 10.5: Accipiter does stop the work of
  a cancelled query.
- A dashboard with more than 50 distinct queries in view is sent as several batches; the
  planner's order is fixed (visible panels first, in reading order).

## 11.5 Service: capabilities, error, event, activity record (approved 2026-12-09, D-24)

### CON-12 `ceyx.capabilities`

- **CON-12.1.** What this Ceyx can do for the identity that asks. The interface is built from
  it: the command palette, the list of panel types, the places of each type, the options of
  the editor. A program reads the same document to know what it may write. What is not in it
  cannot be done; what is in it works.
- **CON-12.2.** It depends on who asks. A reader does not receive the edit operations; the
  public receives only what a public link needs. It never reveals what exists for others.

| Field | Detail |
|---|---|
| `ceyx_version` | Semantic version of this Ceyx |
| `contracts` | Each `ceyx.*` contract: the versions supported and, for one about to stop, the date (CON-1.17) |
| `accipiter` | The Accipiter version and contract versions Ceyx found, and whether they are in its compatibility matrix |
| `role`, `may` | The role of the person and the actions it allows (section 2), as a closed list |
| `panel_types` | Each type: its places (what each accepts and how many), its options with their default and allowed values, its size classes, minimum and suggested size (10.2) |
| `operations` | The edit operations accepted (CON-5.2), each with its fields |
| `operators` | The filter operators and the field types each fits (CON-3.6) |
| `intent` | The purposes accepted and `rules_version` of the completion (CON-4.2) |
| `check` | `rules_version` and the list of rules with code, level and section (CON-6.7) |
| `design_defaults` | The sets available and the current one (CON-2.3) |
| `palettes`, `themes`, `typefaces` | What the design system and the administrator offer |
| `export_formats` | The formats this person may ask for |
| `limits` | Every limit of CON-1.13, and the limits of use of this person |
| `languages` | Languages of the interface; language and formats in use |
| `commands` | The commands of the palette for this person: code, the action or screen each opens, its shortcut |
| `host` | The pieces of other modules mounted for this person (11.7) |

- **CON-12.3.** The document has an identity (CON-1.5) and says until when it may be kept;
  the browser asks again when it changes (`ceyx.event`). It holds nothing of the model or of
  the business, no address of another system and no name of a person.
- **CON-12.4.** A test proves it true both ways: every panel type, option and operation it
  lists is accepted by the server, and nothing the server accepts is missing from it.

### CON-13 `ceyx.error`

- **CON-13.1.** Every failure is an error with a code of Ceyx's registry
  (`reference/error-codes.md`, generated). No error without a code, no free-text error. A
  check proves the code emits nothing outside the registry. A published code never changes
  meaning and is never reused.

| Field | Detail |
|---|---|
| `code` | `CYX_` and the area (`CYX_CON_…`, `CYX_EDIT_…`, `CYX_SIGN_…`) |
| `class` | One of the closed list of CON-13.3 |
| `source` | `ceyx`, `accipiter` or `menura` |
| `message` | Fixed English text of the code |
| `request_id` | Identifier of this request in Ceyx; with it an administrator finds the technical detail |
| `location` | Where in the document sent, as a JSON Pointer; for an edit, also the position of the operation |
| `accepted` | When known, the values that would have been accepted |
| `findings` | When one document has several problems, all of them, in a fixed order (CON-1.19) |
| `upstream` | When `source` is not `ceyx`: the original code, class and `request_id` of Accipiter, unchanged |
| `retry_after_seconds` | Only in the classes that ask to wait |

- **CON-13.2.** Nothing leaks. A message never holds a data value, a filter value, a name of
  the model the person may not see, a query, an address, a path or a token (PRI-15). The
  technical detail goes only to the log, tied to `request_id`.
- **CON-13.3.** Classes, each with one meaning for the interface (10.5): `invalid_document`,
  `not_signed_in`, `not_allowed`, `not_found`, `conflict` (someone saved first), `model_changed`
  (a broken reference), `limit` (too large, too many), `too_many_requests`, `timeout`,
  `cancelled`, `unavailable` (Accipiter or storage cannot be reached), `receipt_invalid`,
  `not_yet_available`, `internal`.
- **CON-13.4.** What does not exist and what belongs to someone else give the same answer,
  `not_found`, with the same body and the same timing class, for dashboards, views, links,
  library panels and exports.
- **CON-13.5.** Errors of Accipiter and Menura keep their own code in `upstream`; Ceyx never
  renames or groups them. Ceyx adds its class so the interface knows what to show.
- **CON-13.6.** The interface writes the words. For each code the browser has a text in each
  language of the interface and what the person can do next; the English `message` is for
  programs and logs. A test fails when a code has no text in a language.
- **CON-13.7.** An unexpected failure becomes `CYX_INTERNAL`, with `request_id` and no detail.
  The server does not stop because one request failed.
- **CON-13.8.** Every door gives the same code and class for the same failure.

### CON-14 `ceyx.event`

- **CON-14.1.** What the server tells without being asked, over one stream per open session
  (Server-Sent Events). An event says that something changed and names it; it never carries
  a result, a definition or a value. The receiver then asks for what it needs.

| Event | Says | The interface |
|---|---|---|
| `version_published` | A dashboard has a new published version | Shows "new version"; the reader changes when they choose (10.4) |
| `draft_changed` | The draft the person has open was changed by another session | Offers to bring the changes; an edit made meanwhile follows CON-5.6 |
| `draft_opened`, `draft_left` | Another author opened or left the same draft | Shows who is there (10.8) |
| `proposal_ready` | A program left a proposal on the draft | Shows the changes one by one |
| `data_published` | Accipiter has a newer publication than the open session | Marks panels "not current" and offers to update (10.5) |
| `export_ready`, `export_failed` | A long export finished | Offers the download or shows the error |
| `capabilities_changed` | Capabilities or permissions changed | Asks for them again |
| `session_ending` | The person's session is about to end | Offers to continue; unsaved work is not lost (10.8) |

- **CON-14.2.** Each event has `id`, `event`, `at` and the identifiers it concerns. A
  receiver that reconnects gives the last `id` it saw and receives what it missed, or
  `resync` when too much time passed; on `resync` it asks for the state again. No event is
  required for correctness: a receiver that hears nothing is still right after asking.
- **CON-14.3.** A person receives only events about what they may see. `draft_opened` names
  a person only to those who may edit that draft.
- **CON-14.4.** With several servers, an event born in one reaches the sessions held by the
  others through storage (8.9), within 5 seconds [Default].

### CON-15 `ceyx.activity_record`

- **CON-15.1.** One record for each act that changes something in Ceyx or opens data to
  someone: publish, restore, move, delete and recover; permissions; public links created,
  changed, used and removed; sign-in and sign-out; exports asked; imports; library panels
  changed; what a program did and through which door; acts of an administrator.

| Field | Detail |
|---|---|
| `record_id`, `at` | Identifier and instant, from the clock and randomness ports |
| `actor` | The person (the identity provider's stable identifier), or `public` with the link |
| `door`, `program` | `browser`, `program` or `mcp`; the name the program declared |
| `act` | One of the closed list of CON-15.1 |
| `object` | What it was done to: kind, `id` and version identity |
| `outcome` | `done`, `refused` (with the error code) or `failed` |
| `before`, `after` | For permissions and links: what changed, as data |
| `request_id` | To find the technical detail |
| `previous` | The identity of the record before it in the same chain |

- **CON-15.2.** It holds no business data: no result, no filter value, no name of a member.
  An export record says who exported which panel of which version and when, with the receipt
  identifiers, not what the data were.
- **CON-15.3.** Written once, never changed or deleted within its keeping time. Each record
  names the identity of the one before it, so a missing or altered record shows. A refused
  act is recorded like a done one.
- **CON-15.4.** An act is recorded before its effect is answered: if the record cannot be
  written, the act is not done.
- **CON-15.5.** Reading. An administrator reads and filters by person, object, act and time;
  a person reads their own records. Keeping time is set by the administrator, 400 days
  [Default]; older records are removed as whole chains, and the removal is itself recorded.
- **CON-15.6.** Accipiter keeps its own audit log of every query and every piece of data
  delivered; Ceyx's activity log does not repeat it. The two are joined by the receipt
  identifier and by the person.

### Verification

- Accipiter's errors (ERR-1, read 2026-12-09) have a single registry, fixed English messages
  without data, and one class per code; Ceyx follows the same form so that a person or a
  program meets one way of reporting errors in the whole platform.

## 11.6 Library and access: entry, folder, public link, person (approved 2026-12-09, D-25)

### CON-16 `ceyx.entry`

- **CON-16.1.** An entry is what the library knows of one item: a dashboard, a pattern, a
  library panel or a personal view. The item's content is another document (`ceyx.dashboard`,
  `ceyx.panel`, `ceyx.view_state`); the entry says where it is, what state it is in and which
  versions it has.

| Field | Detail |
|---|---|
| `id`, `kind` | Stable identifier; `dashboard`, `pattern`, `library_panel` or `view` |
| `name`, `description`, `tags` | For lists and search. Text of the author (CON-1.7) |
| `folder` | Where it lives. A view names its dashboard and its owner instead |
| `published` | The published version: identity, instant, who, note. Absent when never published |
| `draft` | The current draft: identity, last change, who. Absent when equal to the published version |
| `trash` | When in the trash: since when, until when, and the folder it came from |
| `endorsed` | A mark "reviewed" set by someone with Manage on the folder: who and when. It is removed by itself when a new version is published |
| `public` | Whether a public link pins it (shown only to authors and administrators) |
| `uses`, `used_in` | For a dashboard, the library panels it links and their versions; for a library panel, how many dashboards use it |
| `model_state` | Computed, not written by anyone: whether the published version has broken references against the current catalog, and how many |
| `created` | Instant and who |

- **CON-16.2.** The address of an item uses its `id`, never its name or folder: renaming or
  moving never breaks a link, a favorite or a reference.
- **CON-16.3.** In one folder, two items of the same kind cannot have the same name (compared
  without case or accents).
- **CON-16.4.** Lists show only what the person may view; counts, search results and
  "used in" never count what they may not (CON-13.4). A list is paged by a cursor, in one of
  the fixed orders (name, last change, last opened by me).
- **CON-16.5.** Search reads name, description, tags, the texts of a dashboard and the names
  of the metrics and fields it uses. So "where is this metric used?" is one search, for an
  author before a change to the model and for a reader looking for a figure.
- **CON-16.6.** Versions. The history of an entry is the ordered list of its published
  versions, each with identity, instant, who, note and the `ceyx.change_summary` against the
  one before. Restoring one creates a draft with that content; history is never rewritten.
- **CON-16.7.** Publishing sets `published` to the draft's identity. It needs a person, the
  role and "Edit" on the folder, and a check that is `publishable` for that exact identity
  (CON-6). A library panel is published the same way.
- **CON-16.8.** The trash keeps an item 30 days [Default] (2.5). Recovering returns it to its
  folder, or to the personal folder of whoever recovers when the folder is gone. An item in
  the trash cannot be opened by readers; its public links stop at once.
- **CON-16.9.** An entry is changed only by acts (rename, move, publish, delete, recover,
  endorse), each one an activity record (CON-15). Every act says which state of the entry it
  was made on, and is refused with `conflict` when that state has changed.

### CON-17 `ceyx.folder`

| Field | Detail |
|---|---|
| `id`, `name`, `parent` | A folder and where it hangs; at most 8 levels [Default] |
| `kind` | `shared`, or `personal` with its owner |
| `grants` | What this folder adds: each a group and a level (`view`, `edit`, `manage`) |
| `effective` | Computed in the answer: every group with access, its level and the folder it comes from |

- **CON-17.1.** Grants name only groups, only from the list the administrator declared
  (2.1); a group outside it is refused. There is no grant to one person and none on one
  dashboard (2.3).
- **CON-17.2.** Grants only add going down (2.3): the contract has no way to write "remove".
- **CON-17.3.** The role is the ceiling (2.3): `effective` already shows it per group.
- **CON-17.4.** See before doing. Changing grants, moving a folder or moving an item to
  another folder can be asked in `try` mode: the answer lists which groups gain and which lose
  access to what, and which public links are affected, and changes nothing. The interface
  always shows it before the person confirms.
- **CON-17.5.** A personal folder has no grants and is seen only by its owner; the
  administrator sees that it exists and when it was last used, and may reassign it (2.8),
  which is recorded.
- **CON-17.6.** `grants` and `effective` are delivered only to someone with Manage on the
  folder and to the administrator. Others receive the folder's name and their own level.
- **CON-17.7.** A folder is deleted only when empty; deleting with content sends the content
  to the trash first, as one act that is recovered as one.

### CON-18 `ceyx.public_link`

| Field | Detail |
|---|---|
| `id` | Identifier of the link in lists and in the activity log; not the secret |
| `secret_hash` | Hash of the secret part of the address. The secret itself is never stored |
| `dashboard`, `version` | The dashboard and the exact published version it pins (2.6) |
| `view` | Optional: the view state the public opens on |
| `may_change` | Which filters and choices the public may move; all of the pinned version by default |
| `expires_at` | Optional |
| `password_hash` | Optional; never the password |
| `allow_export` | `false` by default |
| `limits` | Requests per minute for the link and per visitor [Default: 600 and 60] |
| `created`, `updated` | Who and when |
| `last_used_on` | The day of the last use, not the instant |
| `revoked_at` | When revoked |

- **CON-18.1.** The secret is 256 random bits from the randomness port. The address is shown
  once, when the link is created; afterwards nobody, the administrator included, can read it
  again. "Renew" gives a new address and stops the old one.
- **CON-18.2.** Reading storage is not enough to open a public dashboard or to learn a
  password: only hashes are kept. The password uses a slow hash made for passwords, with its
  own random salt.
- **CON-18.3.** An address that does not exist, has expired, was revoked, or whose dashboard
  is in the trash gives the same answer: "This link is not available". A wrong password is
  answered more slowly at each failure and stopped after 10 in 15 minutes [Default].
- **CON-18.4.** Revoking and expiry take effect on every server within 5 seconds [Default].
- **CON-18.5.** The public receives only the pinned version, after Delivery with the catalog
  of the public identity (2.6), and only the acts of CON-8.8 and CON-9.6. No draft, no
  history, no library, no search, no assistant.
- **CON-18.6.** Nothing is kept about a visitor: no address, no cookie beyond the one that
  remembers the password was given for that link, no count per visitor in storage. Use is
  recorded as a number per link per day.
- **CON-18.7.** Public pages ask search engines not to index them and send no referrer to
  other sites.
- **CON-18.8.** Moving the link to a newer version is an act of the administrator, after
  seeing it as the public will (2.6); the record keeps the version before and after.

### CON-19 `ceyx.person`

- **CON-19.1.** The minimum Ceyx keeps about a person (2.8), and what that person set for
  themselves. It is never used to decide a permission: roles and groups come from the token at
  each sign-in (2.1).

| Field | Detail |
|---|---|
| `id` | The issuer and the subject of the identity provider: stable, not the e-mail |
| `name`, `email` | Copied from the identity provider at each sign-in, to show who published or who has a draft open |
| `last_sign_in` | The day |
| `preferences` | Language, theme, density, the navigation layout chosen per dashboard (10.4), widths of the editor's side areas (10.8) |
| `favorites`, `recent` | Identifiers of items; `recent` keeps the last 50 [Default] |

- **CON-19.2.** A person reads and changes only their own `preferences`, `favorites` and
  `recent`. Others see of a person only the name, where the interface shows who did something
  on an item they may see.
- **CON-19.3.** Forgetting a person. The administrator can erase a person's record: name,
  e-mail, preferences, favorites, recents and personal views go. History and the activity log
  keep the stable identifier only, shown as "former member".
- **CON-19.4.** A favorite or a recent that points to something the person may no longer see
  is left out of what they receive, without saying why.

### Changes to what was approved before

- New contract `ceyx.person` (the list of 11.1 gains one: 23 contracts).
- New: the "reviewed" mark of an entry (CON-16.1) and tags.
- The address of a public link can be read only once (CON-18.1). Section 2.6 said the
  administrator has a list of links; the list stays, without the addresses.

### To verify

- The password hash function and its parameters: chapter "Technology" (an approved, audited
  library; never written in Ceyx).
- How search and "used in" stay fast without a database: chapter "Storage" (8.10).

## 11.7 Host: pieces of other modules (approved 2026-12-09, D-27)

Ceyx is the host of the platform (D-18): it owns the frame, sign-in, search, notifications and
theme; other modules keep their own screens and contribute them as pieces. These contracts are
what a module (Mergus first) and its own small host for standalone use must follow, so that
the same piece works in both.

### CON-20 Rules of hosting

- **CON-20.1.** The host is the only owner of the experience. A piece draws only inside the
  area the host gives it; the frame, the navigation, the palette, dialogs of confirmation and
  notices are drawn by the host.
- **CON-20.2.** Isolation that holds. Every piece runs in a sandboxed frame without an origin
  of its own: it cannot read the host's page, cookies or storage, and the host's content
  security policy stays as strict as before (8.8). A custom element inside the host's page is
  not accepted for another module's piece: it would run with the person's session.
- **CON-20.3.** No token reaches a piece (8.2). A piece talks only to the host, by messages.
  When it needs its own module's data it asks the host, which sends the request from the Ceyx
  server to that module with the person's identity.
- **CON-20.4.** Only declared pieces. A module is mounted only when the administrator added
  its manifest to the Ceyx configuration, with the hash of each file; a file whose hash
  differs is not loaded. Nothing is mounted because a page or a message asked for it.
- **CON-20.5.** What cannot be seen does not appear: a piece, its entry in the navigation,
  its commands and its search results exist for a person only when the person holds the
  permission the piece declares.
- **CON-20.6.** A piece that fails, is slow or misbehaves never harms the frame or another
  piece: the host shows the piece's error state, with retry, and keeps working.
- **CON-20.7.** Ceyx's own screens do not use these contracts; they are part of the
  application. A module never imports another module's code or reads its internal data.

### CON-21 `ceyx.ui_manifest`

| Field | Detail |
|---|---|
| `module`, `version` | The module's name and version |
| `host` | The major version of the host contracts it needs |
| `backend` | The base address of the module's API, as the Ceyx server reaches it, and the paths a piece may ask for |
| `permissions` | The permissions the module defines: name and description in each language. The administrator gives each to groups in Ceyx; the module keeps no users or roles |
| `pieces` | CON-21.1 |
| `references` | For each kind of object of the module, how a `ceyx.reference` to it opens (which piece, which route) |
| `search` | Whether the module answers the common search, and with which kinds |
| `languages` | The languages the pieces speak |

- **CON-21.1.** A piece: `id`; `kind` (`section`, a whole screen with its entry in the
  navigation; `side_panel`; `command`, entries of the palette); title and icon (from the
  host's icon set) per language; the document to load and its files, each with its hash; the
  permission it needs; its routes; and its budgets (size of files, time to first draw).
- **CON-21.2.** The host refuses a manifest that asks for a host version it does not have, a
  piece over the budgets the host sets [Default: 300 kB compressed, first draw in 1 s on the
  reference machine], or a file loaded from anywhere but the module's declared files.
- **CON-21.3.** Pieces are loaded only when opened.

### CON-22 `ceyx.ui_message`

- **CON-22.1.** One private channel per piece, opened by the host when it mounts the piece.
  Every message has `id`, `kind` and, for an answer, `reply_to`; each kind has a schema, and
  both sides refuse a message that does not match or that the list does not name.

| From | Kind | Says |
|---|---|---|
| Host | `start` | Language, formats, theme and design tokens, density, the route to show, the permissions the person holds for this module, the host version |
| Host | `route`, `theme`, `shown`, `hidden` | The route, the theme or the visibility changed |
| Host | `leaving` | The person is about to leave; the piece answers whether it has unsaved work |
| Host | `answer`, `part`, `end`, `failed` | The answer to a `request`, whole or in parts as a stream |
| Piece | `ready` | It has drawn; the host removes the skeleton |
| Piece | `route`, `title` | Its own state for the address; its title for the frame |
| Piece | `request` | A call to its own module's API: method, path, body. Only paths the manifest declares |
| Piece | `cancel` | It no longer waits for a request |
| Piece | `open` | Go to a `ceyx.reference` (any module) |
| Piece | `notice`, `confirm` | Ask the host to show a notice or a confirmation, and receive the choice |
| Piece | `size` | The height it needs, for a side panel |
| Piece | `key` | A key combination it did not use, so the host's shortcuts keep working |

- **CON-22.2.** A piece receives about the person only what `start` carries: language and
  permissions. No name, e-mail, token or group.
- **CON-22.3.** A `request` is sent by the Ceyx server, with a statement signed by Ceyx that
  says who acts (the person's stable identifier, or an agent on behalf of the person), which
  of the module's permissions they hold and until when (at most 60 seconds [Default]). The
  module checks the signature against Ceyx's published keys and checks the permission again
  at every action. A piece cannot name an actor.
- **CON-22.4.** A piece that does not say `ready` within 5 seconds [Default] is shown as
  failed, with retry. Requests have the limits of use of the person; a stream is cancelled
  when the piece is hidden or closed.
- **CON-22.5.** Keyboard and screen reader. The frame of a piece has a title; focus enters
  and leaves it in reading order; `key` lets the palette and the host's shortcuts work while
  focus is inside a piece.

### CON-23 `ceyx.design_tokens`

- **CON-23.1.** The design system of 10.1 as tokens in the Design Tokens Format Module
  2025.10: colors by role, the chart palettes, type scale, space, shape, layers and motion
  times; one set per theme (light, dark, high contrast).
- **CON-23.2.** A piece uses only these tokens by their role names, never a fixed color,
  typeface or size, so that it follows the theme, the density and the company's palette.
- **CON-23.3.** Token names are a contract: removing or renaming one is a major change
  (CON-1.3). Each release publishes the file; `start` delivers the values in use.

### CON-24 `ceyx.search_entry`

- **CON-24.1.** The common search asks each module that declares it, with the person's
  identity, and joins the answers. The host keeps no copy of a module's content, so a result
  can never show what the person may not see or what no longer exists.
- **CON-24.2.** An entry: the `ceyx.reference`, a title, the kind (a name of the module's
  list), one line of summary and the module. No data value.
- **CON-24.3.** Order is fixed: exact name, then start of name, then the rest; ties by module
  order and title. A module that has not answered in 800 ms [Default] is added when it does;
  one that fails is named discreetly and the others still show.

### CON-25 `ceyx.reference`

- **CON-25.1.** A stable name for an object of any module: module, kind and identifier, and
  optionally a version. Written as text `ornis:<module>/<kind>/<id>`.
- **CON-25.2.** It uses the object's stable identifier, never its name or place, so links
  between modules survive renames and moves.
- **CON-25.3.** Opening one goes to the piece and route the owner's manifest declares. A
  reference to something that does not exist, or that the person may not see, gives the same
  answer (CON-13.4).
- **CON-25.4.** Kinds of Ceyx: `dashboard`, `tab`, `panel`, `library_panel`, `view`. With
  them a module can link to a dashboard, and Ceyx can link a panel's "data as of" to the run
  of another module that published the data, when that module is mounted and the person may
  see it.

### Consequences for other chapters

- Architecture 8.5 gains a server module "Host" (manifests, the request relay, the signed
  statement) and 8.6 a browser module "Host frame". Technology gains the signing of the
  statement with the library already used for signatures.
- Ceyx publishes the public keys of that signature; key rotation goes in "Sign-in".

### To verify

- By prototype, before the milestone: streams (events, Arrow) relayed to a sandboxed frame
  through the message channel, and their cost.
- With Mergus's specification author (request P-4, through the maintainer): that Mergus
  accepts the sandboxed frame as the only way inside Ceyx, the request relay instead of
  direct calls, and the signed statement as "the host's answer" of MG-REQ-1410.

### Decided by the maintainer

Ceyx mounts pieces of other modules in 1.0, as its last milestone (D-27). The contracts are
published with the specification, so a module can build its own small host before that.
