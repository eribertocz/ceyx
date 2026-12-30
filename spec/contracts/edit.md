# 11.3 Edit operations, check report, change summary

How a draft changes (`ceyx.edit`), what the check answers (`ceyx.check_report`; its rules are
in 11.9) and how two versions are compared (`ceyx.change_summary`).

## CON-5 `ceyx.edit`

- **CON-5.1.** An edit is the only way a draft changes. The editor, a program and an
  assistant send the same document; the editor has no other path (PRI-24). Sending an edit
  needs the action `edit` (ROL-2.5) on the dashboard.
- **CON-5.2.** Operations have meaning. An operation says what is done ("move this panel to
  that tab"), not which bytes change. The list is closed (CON-5.13) and is in
  `ceyx.capabilities`; an unknown operation is rejected (`CYX_EDIT_OPERATION_UNKNOWN`).
- **CON-5.3.** All or none. The operations of one edit apply in order on the draft version
  named by `base`; if one fails, nothing is saved and the error names the operation by its
  position (JSON Pointer `/operations/n`) and gives the reason.
- **CON-5.4.** Places by themselves. `add_panel` and `duplicate_panel` without a position put
  the panel in the first free gap in reading order, at the suggested size of its type
  (LAY-1.12), `w` columns by `h` rows: rows are tried from 1 upward and, in each row, columns
  from 1 to `25 − w`; the first position where the `w` × `h` rectangle overlaps no placement
  of the tab (or of the container) is taken. The same draft and edit always give the same
  place. An operation that gives a position that would overlap is refused
  (`CYX_EDIT_OVERLAP`); no operation moves another panel to make room.
- **CON-5.5.** The answer of an applied edit: `version`, the identity of the new draft
  version; `created`, the identifiers given to new items, in order; `inverse`, the **inverse
  edit**, which returns the draft to `base`; `findings`, those of the check on the items the
  edit touched (CON-5.16); and `steps`, the words of each operation as data (operation, kinds
  and names of the items), from which the interface writes the list of steps (10.8).
- **CON-5.6.** Someone saved first. When `base` is no longer the last version: with `fail`
  the edit is refused (`CYX_EDIT_BASE_CHANGED`) with the identity of the last version and the
  three-version `ceyx.change_summary` of CON-7.4 (`base`, the last version, and the result
  this edit would have given on `base`); with `apply_if_untouched` it is applied on the last
  version only if no item it touches (CON-5.16) was touched since `base`, and refused the same
  way otherwise. Nothing is ever merged by guessing.
- **CON-5.7.** Undo is an edit. The editor undoes by sending the inverse edit, so undo and
  redo follow every rule of this contract and stay in the history. An inverse is exact: the
  draft after it has the same identity as before the edit.
- **CON-5.8.** An edit may leave the draft unfinished (a panel that still lacks a metric):
  that is a finding, not an error. It is refused (`CYX_EDIT_RESULT_INVALID`, carrying the
  findings of 11.1, 11.2 and 11.10) only when the result would not be a valid
  `ceyx.dashboard`.
- **CON-5.9.** `try` applies nothing: it answers what `apply` would answer, plus the
  `ceyx.change_summary`. A program uses it to check before acting.
- **CON-5.10.** `propose` saves the edit beside the draft, not in it. The person sees each
  operation on the canvas and accepts or rejects (10.8). An operation that needs another (it
  places a panel that another one adds) is accepted or rejected with it; the answer of
  `propose` gives the sets that go together, as lists of positions. Accepted operations become
  a normal edit by that person, with the proposer named in the history. A proposal made on a
  `base` that has changed is shown as "out of date" and accepting it is refused
  (`CYX_EDIT_PROPOSAL_OUT_OF_DATE`); it must be asked again. A draft holds at most 20 open
  proposals; a proposal not accepted is removed 30 days [Default] after it was made.
- **CON-5.11.** There is no operation to publish, share, give permissions or create a public
  link: those are acts of a person in the interface (PRI-24), outside this contract. Creating
  a dashboard or a library panel, duplicating, restoring a version and importing are acts on
  an entry (CON-16.9); each answers the draft an edit can then act on (CON-5.14).
- **CON-5.12.** Every applied edit is kept in the draft's history with the person, the door
  it came through, the declared program, the instant (clock port), its `key` and its note. The
  history of a draft is the list of its edits; replaying them from its first version
  (CON-5.14) gives the same draft, and a test proves it.
- **CON-5.13.** The fields of an edit and the closed list of operations. Every operation is an
  object with `do` and the fields of its row; fields in brackets are optional. `item` is the
  `id` of any item; `body` is a panel body (CON-3.9).

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract`, `contract_version` | text | Yes | `ceyx.edit` |
| `dashboard` | id | Yes | The dashboard whose draft changes |
| `base` | identity | Yes | The draft version the edit was made on (CON-1.5, CON-5.14) |
| `operations` | list 1..500 | Yes | CON-5.3 |
| `mode` | enum | No | `apply` (default), `try`, `propose` (CON-5.9, CON-5.10) |
| `if_changed` | enum | No | `fail` (default), `apply_if_untouched` (CON-5.6) |
| `key` | text(64) | No | CON-5.15 |
| `note` | text(500) | No | A sentence for the history |
| `restore_point` | text(200) | No | Names the draft version this edit gives as a restore point (CON-5.18) |
| `program` | text(64) | No | The name the program gives itself, shown in the history. Who acts is always the signed-in person of the token, never a field of the document |
| `stored` | object | No | Written only by the server, in the step that stores the edit (CON-5.22); never sent |

| Family | `do` | Fields |
|---|---|---|
| Dashboard | `set_dashboard` | Any of `name`, `description`, `language`, `kind`, `look`, `navigation`, `screen_mode` (CON-2.11); a field given replaces the whole field |
| Dashboard | `set_interactions` | Any of `cross_filter_mode`, `apply_button`, `drill_sets`, `linked_scales` (CON-2.18) |
| Dashboard | `set_default_view` | `state` (CON-2.20) |
| Dashboard | `add_view`, `set_view`, `remove_view`, `move_view` | `view` or [`id`]; `name`, [`description`], `state`; `position` (CON-2.19) |
| Dashboard | `use_design_defaults` | `set` (CON-2.3) |
| Dashboard | `accept_finding`, `withdraw_acceptance` | [`item`], `code`, `reason` (CON-6.5) |
| Dashboard | `return_to_version` | `version`: a version of this draft's history or a restore point (CON-5.18) |
| Structure | `add_tab` | [`id`], `name`, [`description`], [`detail`], [`into` (a tab group)], [`position`] |
| Structure | `set_tab` | `tab`; any of `description`, `fit_to_screen`, `detail` |
| Structure | `remove_tab` | `tab`; its placements go, and the panels placed in it are removed with it |
| Structure | `add_tab_group`, `remove_tab_group` | [`id`], `name`, [`icon`], [`own_tab`], [`into`], [`position`]; `tab_group` (its children move to its parent, in its position) |
| Structure | `rename` | `item` (a tab or a tab group), `name` |
| Structure | `move_in_structure` | `item`, [`into`], `position` |
| Panels | `add_panel` | `tab` or `container` (with `part` for a container with parts); `source`, and the one field it names: `body`, `intent` (CON-4) or `library` (`reference`, `version`, `linked`) (CON-5.21); [`id`]; [`column`, `row`, `columns`, `rows`] (CON-5.4) |
| Panels | `set_panel` | `panel`; one of `body` or `intent`: replaces the body, keeping `id` and placement (CON-4.5) |
| Panels | `remove_panel`, `duplicate_panel` | `panel`; for the copy, [`tab`], [`id`] |
| Panels | `place_panel` | `panel`, [`tab` or `container`, `part`], any of `column`, `row`, `columns`, `rows`, `height`, `locked` (CON-2.14) |
| Panels | `set_panel_type` | `panel`, `type`. Each item moves to the place the new type lists as equivalent in `ceyx.capabilities`; an item with no equivalent place goes to `data.unplaced` (EDT-5.4) |
| Panels | `set_place` | `panel`, [`layer`], `place`, `items` |
| Panels | `set_data` | `panel`; any of `unplaced`, `layers`, `parts_of_whole`, `calculations`, `comparisons`, `filters`, `date_range`, `order`, `limit`, `reference_values`, `paths`, `reader_may` (CON-3.9); a field given replaces the whole field, an empty value removes it |
| Panels | `set_option` | `panel`, `option` (a name of `look.options`, `hide_order` or `empty_text`), [`value`]; without `value` the option returns to its default |
| Panels | `set_format_rules` | `panel`, `rules` |
| Panels | `set_text` | `panel`; any of `title`, `subtitle`, `description`, `blocks`, `text` (CON-3.11, CON-3.14) |
| Panels | `copy_look` | `from`, `to` (panels): copies `look` where the types share the option |
| Panels | `link_library_panel`, `unlink_library_panel` | `panel`, [`reference`, `version`]; unlinking leaves a copy of the body |
| Panels | `add_image`, `remove_image` | `image`: the `id` an upload answered (CON-27.1). Removing an image a panel names is refused (`CYX_EDIT_IN_USE`) |
| Data of many panels | `replace_item` | `from`, `to` (catalog items): in every place, filter, choice and view of the dashboard |
| Filters and choices | `add_filter`, `set_filter`, `remove_filter`, `move_filter` | The fields of CON-2.16; `filter`; `position` |
| Filters and choices | `set_scope` | `filter`; any of `level`, `target`, `add`, `remove` |
| Filters and choices | `add_choice`, `set_choice`, `remove_choice`, `move_choice` | The fields of CON-2.17; `choice`; `position` |
| Behavior | `set_cross_filter` | `panel` with `sends`, `receives`; or `from`, `to`, `on` (CON-2.18) |
| Behavior | `set_drill` | `panel`; the fields of `drill` (CON-3.9) and its target `tab` or `dashboard` (CON-2.18) |
| Behavior | `set_condition` | `tab`, or `panel` (its placement); `visible_when` (CON-2.7), absent to remove |
| Behavior | `set_detail_window` | `panel`, `detail_window` |
| Behavior | `set_button` | `panel`, `action`, [`link`], [the target of CON-2.18] |
| Screens | `set_screen_order`, `hide_on_screen`, `return_to_automatic` | `tab`, `screen` (`tablet`, `phone`); `order`; `panel`, `hidden` (CON-2.5) |
| Notes | `add_note`, `set_note`, `remove_note` | `panel`, [`id`] or `note`, `anchor`, `text` |

- **CON-5.14.** The first version. A dashboard is created by an act on its entry (CON-16.9),
  which needs the action `create` (ROL-2.5) and answers the dashboard's `id` and the identity
  of the first version of its draft. For an empty dashboard that version is exactly
  `contract`, `contract_version`, `id`, `name`, `language`, `design_defaults` (the newest set)
  and empty `structure`, `tabs` and `panels`: the server writes no text of its own. For a copy,
  a pattern, a restored version or an import it is the document the act names. That identity
  is the `base` of the first edit.
- **CON-5.15.** Repeating safely. An edit with a `key` is applied once: the key is stored in
  the step of the edit, and a second edit with the same `key`, on any server, answers what
  the first answered and changes nothing. When `base` does not match, the server looks for
  the key in the steps after `base` before it answers a conflict. The same key with different
  operations is refused (`CYX_EDIT_KEY_REUSED`). A key is remembered as long as its step.
- **CON-5.16.** What an edit touches. The items of a dashboard, for CON-5.5 and CON-5.6, are:
  each tab, tab group, panel, filter, choice and view; `structure`; and each of `look`,
  `navigation`, `interactions`, `default_view`, `screen_mode` and the dashboard's own name,
  description and language together. An operation touches the items it names, the tab or
  container whose placements it changes, and `structure`, `filters` or `choices` when it
  changes their order. `replace_item` touches every item that holds the replaced item.
- **CON-5.17.** Delivery (CON-1.25). The person who edits may lack catalog items the draft
  uses. Every edit keeps unchanged the parts that person cannot see. An operation whose
  target, or whose inverse, contains a catalog item outside the person's catalog is refused
  (`CYX_EDIT_NOT_ALLOWED`) and names no item; `replace_item` and `duplicate_panel` are
  refused the same way when they would have to read such a part. Answers, inverses,
  summaries, proposals and the history shown to a person pass through Delivery. A test runs
  every operation as an author with a smaller catalog.
- **CON-5.18.** Restore points (EDT-20.3). A restore point is a draft version with a name. An
  author makes one with `restore_point`; the server makes one, named by its instant, before
  an edit that holds more than 20 operations or one of `replace_item`, `remove_tab`,
  `use_design_defaults`, `return_to_version`, and before the first edit made more than 10
  minutes after the last one. `return_to_version` is an edit like any other, with an exact
  inverse. Restore points are listed with the draft's history and kept as long as it (STO-9):
  at most 50 unnamed ones, the oldest dropped first, and 20 named ones; a 21st named one is
  refused with `CYX_LIB_TOO_MANY`.
- **CON-5.19.** Placeholders. Inside one edit, `$n` (n from 1) names the n-th identifier the
  edit creates, counted in the order of `created` (CON-5.5), so that a later operation can use
  an item before it has an identifier. `$n` is accepted wherever an `id` of the draft is; an
  `n` the earlier operations do not reach is refused (`CYX_EDIT_PLACEHOLDER_UNKNOWN`).
  Every field of CON-5.13 that names an item of the draft has the form `draft_id` (CON-1.23):
  `$` and n written without leading zero, 1 to 9 999. A field that gives the `id` of a new
  item is an `id`, never a placeholder.
- **CON-5.20.** Limits of an edit, constants: 500 operations; 4 MB; depth 28; the texts of the
  table of CON-5.13; and, after each operation, the limits of CON-2.24.
- **CON-5.21.** The exact forms of the operations, written in
  `contracts/schemas/ceyx.edit.schema.json` (CON-1.26):
  - **Any of.** "Any of" in the table of CON-5.13 means at least one of the fields listed;
    an operation with none of them is refused (`CYX_CON_VALUE_INVALID` at the operation).
  - **Positions.** `position` counts from 0: 0 is first. It runs to 199 in the structure,
    to 49 among filters and to 19 among choices and among views (CON-2.24).
  - **The source of a new panel.** `add_panel` names its source in the required field
    `source`, one of `body`, `intent` and `library`, and holds that field and neither of
    the other two. A source field absent gives `CYX_CON_FIELD_MISSING` at it; another
    source field present gives `CYX_CON_VALUE_INVALID` at that field. `tab` and
    `container` are exactly one; `part` needs `container`; `column` needs `row`,
    `columns` and `rows`, and each of those needs `column`.
  - **Whole definitions.** `set_filter` and `set_choice` carry the whole new definition of
    CON-2.16 and CON-2.17, which replaces the old one; `add_choice` and `set_choice` take
    the fields of the `kind` they give.
  - **Placeholders.** The form `draft_id` (CON-5.19) is that of every field of an operation
    that names an item of the draft. It is not that of a field inside a panel body, an
    intent, a view state or a definition carried whole, nor of a name of a map, nor of a
    field `id`: those keep the forms of their own contracts.
- **CON-5.22.** The edit as stored. The step that stores an applied edit (STO-6.1) holds the
  `ceyx.edit` as the door received it, without `mode`, and with `stored`, which only the server
  writes:

| Field | Type | Required | Detail |
|---|---|---|---|
| `person` | object | Yes | Who sent the edit: `issuer` text(2000) and `subject` text(255) of the identity provider (CON-19.5) |
| `door` | enum | Yes | `browser`, `program` or `mcp` |
| `client` | text(200) | With `door` `program` or `mcp` | The client name of the token (CON-15.1); absent with `browser` |
| `restore_point_before` | `true` | No | The server made a restore point of the version before this edit (CON-5.18), named by the instant of the step |
| `snapshot` | object | No | The content holding the version `base` names (STO-6.1): `identity` (identity) and `generation` (integer 0..999 999, STO-3.1) |

  An edit a door receives with `stored` is refused with `CYX_CON_UNKNOWN_FIELD` at `/stored`,
  as for any field the sender may not write. The answer of a stored edit (CON-5.5) is not
  stored: applying the edit again to the version before it gives it again (STO-6.4).

## CON-6 `ceyx.check_report`

- **CON-6.1.** The check reads a draft or a published version and answers a report. It runs
  no query on data: it reads the definition and the person's catalog, plans the queries
  (8.3), and asks Accipiter only "check and estimate" (Accipiter JOB-7).
- **CON-6.2.** Same input, same report: the same definition, catalog version and rules
  version give the same `findings` and `needs`, in the same order (the dashboard's own first;
  then by tab in the order of `tabs`; then by panel in reading order; then by code). The cost
  part is outside this rule (CON-6.9).
- **CON-6.3.** A finding: `level` (`blocks`, `warning`, `advice`); `stage` (`form`, `catalog`,
  `quality`, `accessibility`, `speed`); `code` of the registry; `place` (tab, panel and the
  exact field as a JSON Pointer); `reason` as a code with its values, which the interface
  writes in the reader's language; `rule` (the rule of this specification it comes from);
  `accepted` (the reason, when the author accepted it, CON-6.5); and `fixes`.
- **CON-6.4.** A fix is a `ceyx.edit`, applied like any other and undone the same way. Each
  says whether it is `safe` (the queries planned do not change and nothing a reader sees is
  removed) or a `choice` (otherwise, or there are several ways); a `choice` is never applied
  without the person choosing.
- **CON-6.5.** Levels are fixed by the rule, not by the author. A `warning` may be accepted by
  an author with a written reason; the acceptance is an edit (`accept_finding`), is stored in
  `accepted_findings` of the panel or of the dashboard (CON-3.9, CON-2.11) as code and reason,
  and shows in the report as accepted with the reason. Who accepted it is in the history, not
  in the definition (CON-2.9). A `blocks` finding, or a code the rules do not have, cannot be
  accepted (`CYX_EDIT_ACCEPT_REFUSED`). An acceptance whose finding no longer occurs is
  reported as `advice` (`CYX_CHECK_ACCEPTANCE_UNUSED`).
- **CON-6.6.** The check can be asked for the whole dashboard, one tab or one panel; the
  editor asks per panel while the author works (10.8). A tab or a panel the version does not
  have is refused (`CYX_CHECK_SCOPE_UNKNOWN`). Asking needs the action `edit` (ROL-2.5).
- **CON-6.7.** Every rule of the check has a stable code, the rule of this specification it
  enforces and a test case that triggers it and one that does not; they are listed in 11.9
  (CON-36.1 to CON-36.7). A release that adds or changes a rule raises `rules_version`; a
  published dashboard is never unpublished by a new rule: the finding appears at the next
  edit.
- **CON-6.8.** The fields of a check report:

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract`, `contract_version` | text | Yes | `ceyx.check_report` |
| `dashboard` | id | Yes | What was checked |
| `version` | identity | Yes | The exact version checked |
| `scope` | object | No | `tab` or `panel`, when not the whole dashboard (CON-6.6) |
| `catalog_version` | text(200) | Yes | The `catalog_version` Accipiter gave for the person's catalog (Accipiter DIS-2.2) |
| `rules_version` | integer | Yes | CON-6.7 |
| `publishable` | boolean | Yes | `false` when a finding blocks, or when the scope is not the whole dashboard |
| `findings` | list ≤ 5 000 | Yes | CON-6.3 |
| `needs` | list ≤ 1 000 | Yes | What the definition uses that this Ceyx or this catalog lacks, one by one (CON-2.9): `kind` (enum `panel_type`, `palette`, `typeface`, `boundary_set`, `base_map`, `link_host`, `catalog_item`, `library_panel`, `design_defaults`) and `place` |
| `queries` | list ≤ 1 100 | Yes | CON-6.9 and CON-6.11 |

- **CON-6.9.** `queries` gives, per tab and per panel, in the default view: `count` (the
  number of queries planned, which is exact and falls under CON-6.2); and, from "check and
  estimate", `cost_class` (enum `light`, `medium`, `heavy`, `unknown`) and `cached` (how many
  are already in Accipiter's cache), with `estimated_at`. The estimate is Accipiter's,
  approximate, made with the permissions of the person who asks and true only for that moment
  (Accipiter JOB-7.2, JOB-7.3): two reports of the same input may differ in it, and so may the
  finding `CYX_CHECK_PANEL_HEAVY`. When Accipiter gives no estimate, or does not yet offer the
  call (before Accipiter 0.11.0, RDM-4.3), the class is `unknown`; Ceyx never invents one. The
  check asks once per distinct query and keeps the answer for the visit while the query does
  not change (Accipiter JOB-7.5: it counts toward the person's requests per minute).
- **CON-6.10.** A report passes through Delivery (CON-1.25): a finding about a part the
  person's catalog does not have says only that the panel "uses something not available with
  your permissions", with no name; it blocks nothing for that person's reading and is counted
  in `publishable` like a broken reference (`false`, CON-6.8). All the findings and `needs` of such a panel are one finding,
  `CYX_CHECK_REFERENCE_BROKEN` of the stage `catalog`, at the panel, with the pointer `""` and neither `reason` nor
  `fixes`; those of the filters, choices and views that Delivery takes away are together one more, with neither
  `tab` nor `panel`. The code is that of a broken reference because a catalog does not tell the two apart.
- **CON-6.11.** The parts of a report have these exact forms (CON-1.23). A program reads them
  without guessing; the interface writes the words.

| Part | Field | Type | Required | Detail |
|---|---|---|---|---|
| `scope` | `tab`, `panel` | id | Exactly one | The tab or the panel checked (CON-6.6) |
| place | `tab` | id | No | The tab the field is in, or the tab where the panel is placed, directly or in a container (CON-2.4); absent for the dashboard's own fields and for a panel placed nowhere |
| place | `panel` | id | No | The panel the field is in |
| place | `pointer` | text(2000) | Yes | The field, as a JSON Pointer (RFC 6901) into the definition checked; `""` is the whole definition |
| finding | `level`, `stage` | enum | Yes | CON-6.3 |
| finding | `code` | text(64) | Yes | A `CYX_CHECK_` code of the registry (pattern `^CYX_[A-Z0-9_]*[A-Z0-9]$`) |
| finding | `place` | object | Yes | A place, as above |
| finding | `reason` | object ≤ 20 | Yes | The values the text of `code` takes, by name: each key an `id`, each value text(500); `{}` when the text takes none. The text itself comes from the text catalog in the reader's language (ENG-3.14) |
| finding | `rule` | text(20) | Yes | The rule the finding comes from, its identifier as this specification writes it (`EDT-12`, `CON-3.14`) |
| finding | `accepted` | text(500) | No | The reason of the acceptance (CON-6.5); never on a finding whose `level` is `blocks` |
| finding | `fixes` | list ≤ 10 | Yes | `[]` when there is none |
| fix | `kind` | enum | Yes | `safe` or `choice` (CON-6.4) |
| fix | `edit` | object | Yes | A `ceyx.edit` (CON-5) with `mode` `propose` and `base` the `version` checked |
| need | `kind` | enum | Yes | CON-6.8 |
| need | `place` | object | Yes | Where the definition uses it |
| query count | `tab`, `panel` | id | Exactly one | The item counted |
| query count | `count` | integer 0..100 000 | Yes | For a panel, the queries it plans; for a tab, the distinct queries its panels plan together, a query planned by two panels counted once (CON-6.9) |
| query count | `cost_class` | enum | Yes | CON-6.9 |
| query count | `cached` | integer 0..100 000 | With an estimate | How many of `count` are in Accipiter's cache, never more than `count`; absent exactly when `cost_class` is `unknown` |
| query count | `estimated_at` | instant | With `cached` | When Accipiter made the estimate; present exactly when `cached` is |

  `queries` holds one entry per tab of the scope, in the order of `tabs`, each followed by one
  entry per panel placed in it, in reading order (10.2); for the whole dashboard, the panels
  placed nowhere follow, in the order of `panels`. A report of one panel holds that panel's
  entry only. A tab with no panel has `count` 0.

## CON-7 `ceyx.change_summary`

- **CON-7.1.** The differences between two versions of a dashboard, as data. The interface
  writes the words; a program reads the same document.
- **CON-7.2.** Items are matched by their stable `id` (CON-1.6): a panel that moved and was
  renamed is one change of the same panel, never "one removed, one added".
- **CON-7.3.** `effect` says what the change touches: `figures` (the queries planned for the
  item differ, so the numbers a reader sees may change), `look`, `structure` or `behavior`.
  `figures` is decided by planning both versions and comparing the queries (8.3: planning is
  a pure function), not by guessing from the field name. The publish summary shows `figures`
  changes first.
- **CON-7.4.** Three versions. Given a common `base` and two versions made from it, the
  summary also lists `conflicts`: the items (CON-5.16) both changed, with both values. It is
  what the second author sees on an edit conflict (2.5, 10.8) and what CON-5.6 answers.
- **CON-7.5.** A summary holds definition content only: names, options, identifiers. It can
  hold no figure, because a definition holds none (CON-2.1). It passes through Delivery
  (CON-1.25): the changes inside a panel the person cannot see (ROL-4.1) are listed as one change of that panel
  with no field and no value; those of a filter, a choice, a view or a button that Delivery takes away are
  not listed; `counts` are those of the list delivered.
- **CON-7.6.** Same pair of versions, same summary, same order (the order of the newer
  version, removed items last).
- **CON-7.7.** The fields of a change summary:

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract`, `contract_version` | text | Yes | `ceyx.change_summary` |
| `from`, `to` | identity | Yes | The two versions |
| `base` | identity | No | Only when comparing three versions (CON-7.4) |
| `changes` | list ≤ 5 000 | Yes | Each: `kind` (enum `added`, `removed`, `changed`, `moved`, `renamed`), `item`, `fields` and `effect` (enum `figures`, `look`, `structure`, `behavior`); all required but `fields`, absent when Delivery hides them (CON-7.5) |
| `counts` | object | Yes | `by_kind` (one integer 0..5 000 per `kind`) and `by_effect` (one per `effect`), every member written |
| `conflicts` | list ≤ 5 000 | No | Only with `base`: `item` (required) and `fields`, each `pointer`, `theirs` and `mine` |

  An `item` is `type` (required; enum `dashboard` for its own name, description and language, `tab`, `tab_group`, `panel`, `filter`, `choice`, `view`, `structure`, `look`, `navigation`, `interactions`, `default_view`, `screen_mode`: the items of CON-5.16), `id` (for the items that have one) and `name` (text(200), for the items that have one). A field of `fields` is `pointer` (required; the JSON Pointer of the field in the newer version, or in the older one for a removed field; text(2000)), `before` and `after` (absent where the field did not exist). A value (`before`, `after`, `theirs`, `mine`) is an object with exactly one of `value`, the value as the definition holds it, and `identity` with `length` (CON-7.8). The schema is `contracts/schemas/ceyx.change_summary.schema.json`.

- **CON-7.8.** Limits of a summary, constants: 5 000 changes; a `before` or `after` value
  longer than 2 000 code points is given by its identity and length, not in full: its length
  is that of its canonical form (CON-1.5) in code points, and its identity that of those
  bytes (CON-1.5).

## Example (shortened)

```json
{
  "contract": "ceyx.edit",
  "contract_version": "1.0.0",
  "dashboard": "d_7k2m",
  "base": "sha256:9f2c…",
  "program": "assistant",
  "mode": "propose",
  "operations": [
    { "do": "add_panel", "source": "intent", "tab": "t_summary",
      "intent": { "purpose": "trend", "metrics": [{ "reference": "SALES" }],
                  "by": [{ "reference": "CALENDAR.DATE", "date_level": "month" }] } },
    { "do": "set_scope", "filter": "f_region", "add": ["$1"] }
  ]
}
```

## Errors

The codes of 11.1, 11.2 and 11.10 apply to the document and to the result. These are added:

| Code | When | Class | Message | Rule |
|---|---|---|---|---|
| `CYX_EDIT_OPERATION_UNKNOWN` | `do` is not in the list of CON-5.13 | `invalid_document` | The edit has an operation that does not exist. | CON-5.2 |
| `CYX_EDIT_TARGET_UNKNOWN` | An operation names an item the draft does not have at that point | `invalid_document` | The edit names an item the draft does not have. | CON-5.3 |
| `CYX_EDIT_OVERLAP` | A position given would overlap another panel or leave the grid | `invalid_document` | The panel would overlap another one. | CON-5.4 |
| `CYX_EDIT_RESULT_INVALID` | After an operation the draft would not be a valid `ceyx.dashboard` | `invalid_document` | The edit would leave the dashboard in a form that is not valid. | CON-5.8 |
| `CYX_EDIT_BASE_CHANGED` | `base` is not the last draft version and the edit cannot be applied under `if_changed` | `conflict` | The draft was changed by someone else first. | CON-5.6 |
| `CYX_EDIT_BASE_UNKNOWN` | `base` is not a version of this draft | `invalid_document` | The edit was made on a version this draft does not have. | CON-5.3 |
| `CYX_EDIT_PROPOSAL_OUT_OF_DATE` | A proposal is accepted after its `base` changed, or a draft already holds 20 proposals | `conflict` | The proposal is out of date and must be asked again. | CON-5.10 |
| `CYX_EDIT_KEY_REUSED` | A `key` already used by a different edit of this draft | `conflict` | The key of the edit was already used for another edit. | CON-5.15 |
| `CYX_EDIT_NOT_ALLOWED` | The target or the inverse of an operation contains something outside the person's catalog | `not_allowed` | You cannot make this change here. | CON-5.17 |
| `CYX_EDIT_LINKED_PANEL` | An operation would change the body of a linked library panel | `invalid_document` | A linked library panel is changed in the library, or after unlinking. | CON-3.8 |
| `CYX_EDIT_IN_USE` | `remove_image` of an image a panel names; `remove_view` of a view a button applies | `invalid_document` | The item is still in use in this dashboard. | CON-5.13 |
| `CYX_EDIT_PLACEHOLDER_UNKNOWN` | `$n` names an identifier the earlier operations do not create | `invalid_document` | The edit uses a placeholder for an item it does not create. | CON-5.19 |
| `CYX_EDIT_ACCEPT_REFUSED` | `accept_finding` for a finding that blocks, or for an unknown code | `invalid_document` | This finding cannot be accepted. | CON-6.5 |
| `CYX_CHECK_SCOPE_UNKNOWN` | The check is asked for a tab or a panel the version does not have | `invalid_document` | The check was asked for an item the dashboard does not have. | CON-6.6 |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Every operation of CON-5.13, applied and then its inverse | The draft has the identity it had before | CON-5.7 |
| 2 | Every function of the editor, in the parity test | It sends only operations of CON-5.13; one that cannot is a failure of CI | CON-5.1, PRI-24 |
| 3 | An edit of three operations whose second names a missing panel | Nothing saved; `CYX_EDIT_TARGET_UNKNOWN` at `/operations/1` | CON-5.3 |
| 4 | `add_panel` of a 12 × 20 panel in a tab with panels at columns 1 to 12 and 13 to 18 of rows 1 to 20 | Placed at column 1, row 21; the same on every run | CON-5.4 |
| 5 | `place_panel` onto an occupied cell | `CYX_EDIT_OVERLAP`; no other panel moved | CON-5.4 |
| 6 | Two authors on one `base`; the second with `fail` | `CYX_EDIT_BASE_CHANGED` with the three-version summary and its `conflicts` | CON-5.6, CON-7.4 |
| 7 | The second with `apply_if_untouched`, touching another panel of the same tab without moving it; then touching the same panel | Applied; refused | CON-5.6, CON-5.16 |
| 8 | An edit that leaves a panel without a metric | Saved; finding `CYX_CHECK_PANEL_INCOMPLETE` in the answer | CON-5.8 |
| 9 | The same edit in `try` and then in `apply` | The same answer; `try` saved nothing | CON-5.9 |
| 10 | A proposal with `add_panel` and a `set_scope` that uses `$1`; the person rejects the first | Both are rejected together | CON-5.10, CON-5.19 |
| 11 | An edit with `do`: `publish` | `CYX_EDIT_OPERATION_UNKNOWN` | CON-5.11 |
| 12 | The history of a draft replayed from its first version | The same identity as the draft | CON-5.12, CON-5.14 |
| 13 | A new empty dashboard | Its first version has exactly the fields of CON-5.14; an edit with that `base` applies | CON-5.14 |
| 14 | An edit with a `key`, sent again to another server after the first was applied | The first answer; one step in the history | CON-5.15 |
| 15 | `set_panel_type` from `bar` with "split by" to `pie` | The split field is in `data.unplaced`; the inverse puts it back | CON-5.13 |
| 16 | An author whose catalog lacks a metric removes, duplicates or replaces an item of a panel that uses it | `CYX_EDIT_NOT_ALLOWED`, naming nothing; an edit of another panel applies and leaves that panel's bytes unchanged | CON-5.17 |
| 17 | An edit of 25 operations; an edit 11 minutes after the last | A restore point before each; `return_to_version` returns to it and can be undone | CON-5.18 |
| 18 | `$3` in an edit that creates two items | `CYX_EDIT_PLACEHOLDER_UNKNOWN` | CON-5.19 |
| 19 | The same definition, catalog version and rules version checked twice | The same `findings`, `needs` and query counts, in the same order | CON-6.2 |
| 20 | The same check before and after the cache of Accipiter fills | `cached` and perhaps `cost_class` differ; nothing else | CON-6.9 |
| 21 | A safe fix applied | The planned queries are the same as before | CON-6.4 |
| 22 | `accept_finding` of a warning with a reason; of a finding that blocks | Stored in `accepted_findings` without any person's name, shown as accepted; `CYX_EDIT_ACCEPT_REFUSED` | CON-6.5 |
| 23 | A check of one tab | `publishable` is `false`; findings only of that tab | CON-6.6, CON-6.8 |
| 24 | A release with a new blocking rule; a dashboard published before it | Still published; the finding appears at the next edit | CON-6.7 |
| 25 | Accipiter without "check and estimate" | `cost_class` `unknown` everywhere; no finding about cost | CON-6.9 |
| 26 | A panel moved to another tab and renamed | One change of kind `moved`, with the renamed field; not "removed" and "added" | CON-7.2 |
| 27 | A title changed; a filter added to a panel | `effect` `look`; `effect` `figures`, decided by comparing the planned queries | CON-7.3 |
| 28 | The same two versions compared twice | The same bytes | CON-7.6 |
| 29 | A summary for a person whose catalog lacks a changed panel's metric | The panel is listed as changed, with no field and no value | CON-7.5 |
| 30 | A summary with `conflicts` and no `base`; a value given with both `value` and `identity` | `CYX_CON_FIELD_MISSING` at `/base`; `CYX_CON_VALUE_INVALID` at its `identity` | CON-7.7 |
| 31 | A block of text of 2 480 code points changed | `before` holds `identity` and `length` 2 480, not the text | CON-7.8 |
| 32 | `add_panel` with `source` `intent` and no `intent`; with `source` `body`, a `body` and an `intent` | `CYX_CON_FIELD_MISSING` at its `intent`; `CYX_CON_VALUE_INVALID` at its `intent` | CON-5.21 |
| 33 | `add_panel` without `source` | `CYX_CON_FIELD_MISSING` at its `source` | CON-5.21 |
| 34 | `set_text` with only `panel`; `move_view` with `position` 20 | `CYX_CON_VALUE_INVALID` at the operation; at its `position` | CON-5.21 |
| 35 | `add_tab` with `id` `$1`; `set_scope` with `add` `["$1"]` after an `add_panel`; with `add` `["$0"]` | `CYX_CON_ID_INVALID` at its `id`; accepted; `CYX_CON_ID_INVALID` at `/operations/n/add/0` | CON-5.19, CON-5.21 |
| 36 | `do` `publish` | `CYX_EDIT_OPERATION_UNKNOWN` at its `do` | CON-5.2, CON-5.11 |
| 37 | A report whose `scope` holds both `tab` and `panel`; one whose `scope` is `{}` | `CYX_CON_VALUE_INVALID` at `/scope/panel`; `CYX_CON_FIELD_MISSING` at `/scope/panel` | CON-6.11 |
| 38 | A finding with `level` `blocks` and `accepted` | `CYX_CON_VALUE_INVALID` at its `accepted` | CON-6.11 |
| 39 | A query count with `cost_class` `light` and no `cached`; with `cost_class` `unknown` and `cached`; with `cached` and no `estimated_at` | `CYX_CON_FIELD_MISSING` at its `cached`; `CYX_CON_VALUE_INVALID` at its `cached`; `CYX_CON_FIELD_MISSING` at its `estimated_at` | CON-6.11 |
| 40 | A query count with both `tab` and `panel` | `CYX_CON_VALUE_INVALID` at its `panel` | CON-6.11 |
| 41 | A finding whose `reason` has a key `Region` | `CYX_CON_VALUE_INVALID` at the key | CON-6.11, CON-1.26 |
| 42 | A fix whose `edit` lacks `operations` | `CYX_CON_FIELD_MISSING` at its `edit/operations` | CON-6.11 |
| 43 | An edit sent to a door with `stored` | `CYX_CON_UNKNOWN_FIELD` at `/stored`; nothing applied | CON-5.22 |
| 44 | A stored edit with `door` `browser` and `client`; with `door` `program` without `client` | `CYX_CON_VALUE_INVALID` at `/stored/client`; `CYX_CON_FIELD_MISSING` at `/stored/client` | CON-5.22 |
