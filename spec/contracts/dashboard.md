# 11.2 Dashboard and intent

`ceyx.dashboard`, with `ceyx.panel` (11.10) and `ceyx.intent`, is the heart of parity
(PRI-24): the editor, a program and an assistant all write them, and nothing an author can do
lives outside them.

## CON-2 `ceyx.dashboard`

- **CON-2.1.** One document holds the whole dashboard. It names catalog items; it never holds
  a query, a result or a number that is data.
- **CON-2.2.** Normal form. Before storing, the server removes every field whose value equals
  its default in the document's `design_defaults` set, and every empty list or object that is
  not required; it orders nothing by itself (lists keep the author's order). Two documents that
  differ only in fields written with their default value have the same bytes and the same
  identity (CON-1.5). Storing a document already in normal form changes nothing.
- **CON-2.3.** Defaults belong to a numbered set, `design_defaults`, named in the document. A
  release that changes a default adds a new set; a stored dashboard keeps looking as it did
  until an author moves it to the new set, as one undoable step (`use_design_defaults`). A set
  this Ceyx does not have is rejected (`CYX_CON_DESIGN_DEFAULTS_UNKNOWN`).
- **CON-2.4.** Placement. A panel's place in a tab is a placement (CON-2.14) on the 24-column
  grid (10.2). Two placements of one tab, or of one container, never overlap; a document that
  overlaps is rejected (`CYX_CON_PLACEMENT_OVERLAP`). A panel has at most one placement in the
  whole dashboard.
- **CON-2.5.** Screens. `screens` holds, for `tablet` and `phone`, only what the author
  changed: `order` (the panels of the tab, in the order shown) and `hidden` (the panels not
  shown). Absent means automatic (10.2).
- **CON-2.6.** A filter is one field of the model, or a model parameter, with a control, a
  scope and the options of CON-2.16. When the same filter must reach panels of datasets that
  share no path, it names one equivalent field per dataset: the author states the equivalence
  and the values offered come from the first. Its default value lives in `default_view`, not
  in the filter. The order of `filters` is the order in the filter bar.
- **CON-2.7.** A condition (`visible_when`) is a list of 1 to 10 tests joined by "and", each an
  object with one of: `filter_has_value` (a filter `id`), `filter_has_no_value`,
  `filter_has_one_value`, `choice_is` (a choice `id` and one of its options), `screen_is`
  (`computer`, `tablet` or `phone`). No other test exists. A condition never looks at data.
  It sits on a tab or on a placement; a panel body holds none (CON-3.5).
- **CON-2.8.** Every identifier a dashboard uses must resolve inside it (CON-1.14): a
  placement to a panel, a scope to a tab, a choice to its panels, an interaction to its panels
  and tabs, a view to its filters. A panel placed in no tab is a finding of the check, not an
  error.
- **CON-2.9.** Portable. A dashboard holds nothing of one installation or of one person: no
  folder, owner, permission, name or e-mail of anyone (those live in `ceyx.entry` and in the
  history). A dashboard exported from one Ceyx imports into another unchanged, with its
  images; what the other lacks (a panel type, a palette, a typeface, a boundary set, a catalog
  item, an allowed link host) is named one by one in the check (`needs`, CON-6), never dropped
  in silence.
- **CON-2.10.** One schema per panel type. The schema of `panels` is a choice by `type`, so
  an error names the exact option of the exact type, and a program can read from the schema
  alone what each type accepts.
- **CON-2.11.** The fields of a dashboard are exactly these:

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract` | text | Yes | `ceyx.dashboard` |
| `contract_version` | text | Yes | Semantic version |
| `id` | id | Yes | Stable identifier of the dashboard |
| `kind` | enum | No | `dashboard` (default) or `pattern` (CON-2.25) |
| `name` | text(200) | Yes | Shown in lists and search |
| `description` | text(2 000) | No | Shown in lists and search |
| `language` | language | Yes | Language of the author's texts; it is the `lang` of those texts on screen (NAV-6.7) |
| `design_defaults` | integer 1..9 999 | Yes | CON-2.3 |
| `look` | object | No | CON-2.12 |
| `navigation` | object | No | `layout`: enum `tabs` (default), `side_bar`, `pages`, `long_page` (NAV-3); `reader_may_change`: boolean, default `true` |
| `structure` | list ≤ 200 | Yes | CON-2.13 |
| `tabs` | list ≤ 100 | Yes | CON-2.14 |
| `panels` | list ≤ 1 000 | Yes | CON-2.15 |
| `filters` | list ≤ 50 | No | CON-2.6, CON-2.16 |
| `choices` | list ≤ 20 | No | CON-2.17 |
| `interactions` | object | No | CON-2.18 |
| `views` | list ≤ 20 | No | CON-2.19 |
| `default_view` | object | No | CON-2.20 |
| `screen_mode` | object | No | CON-2.21 |
| `images` | list ≤ 50 | No | The image files of the dashboard, each `id`, `hash` (identity of the stored bytes), `media_type` (`image/png`, `image/jpeg`, `image/webp`), `width` and `height` (integers 1..4 096), all required (CON-3.13) |
| `accepted_findings` | list ≤ 200 | No | Findings accepted for an item that is not a panel (CON-6.5): `item` (id; absent for the dashboard), `code`, `reason` text(500) |

- **CON-2.12.** `look` holds only what differs from the defaults:

| Field | Type | Required | Detail |
|---|---|---|---|
| `theme` | enum | No | `reader` (default: the person's theme), `light`, `dark`. It never turns off a person's high contrast, forced colors or reduced motion (DSG-1.8) |
| `density` | enum | No | `comfortable` (default), `compact`. A default only: the person's density wins (DSG-1.8) |
| `palette` | text(64) | No | The name of one palette of the design system, as `ceyx.capabilities` lists them |
| `typeface` | text(64) | No | One name of the content set of DSG-4.8, as `ceyx.capabilities` lists them |
| `width` | object | No | `mode`: enum `full` (default), `centered`; with `centered`, `maximum`: integer, pixels, 960..2 560 (LAY-1.2), absent with `full` |
| `member_colors` | list ≤ 200 | No | Color follows the member (DSG-3.7): `field` (CON-3.2), `member` (a typed value, CON-3.6: a text of at most 2 000 code points or a boolean) and `slot` (a slot of the palette, CON-3.4) |

- **CON-2.13.** `structure` is the tree of the navigation. A node is an object with exactly one
  of `tab` (the `id` of a tab) or `tab_group` (`id`, `name` text(200), `icon` (a name of the
  icon set in `ceyx.capabilities`, optional), `own_tab` (the `id` of the tab shown when the tab
  group itself is chosen, optional) and `children`, a list of nodes, required). The tree has at most
  two levels (NAV-3.25): a node in `children` is a `tab`, never a `tab_group`. A tab appears at most once; a tab that appears nowhere must be a
  detail tab.
- **CON-2.14.** A tab and its placements:

| Field | Type | Required | Detail |
|---|---|---|---|
| `id` | id | Yes | |
| `name` | text(200) | Yes | |
| `description` | text(2 000) | No | |
| `placements` | list ≤ 60 | No | One per panel placed directly in the tab |
| `fit_to_screen` | boolean | No | LAY-1.9; default `false` |
| `detail` | object | No | Present for a detail tab, which stays outside the navigation: `receives`, a list ≤ 20 of fields (CON-3.2) it accepts from a drill or a button |
| `visible_when` | list | No | CON-2.7 |
| `screens` | object | No | CON-2.5 |
| placement: `panel` | id | Yes | The panel placed |
| placement: `column`, `columns` | integer 1..24 | Yes | First column and width; `column + columns − 1` is at most 24 |
| placement: `row`, `rows` | integer 1..10 000 | Yes | First row and height, in rows of the grid (LAY-1.1) |
| placement: `height` | object | No | `mode`: enum `fixed` (default), `automatic`, `fill` (LAY-1.3); with `automatic`, `maximum_rows`: integer 1..10 000 |
| placement: `locked` | boolean | No | Default `false` |
| placement: `visible_when` | list | No | CON-2.7 |

- **CON-2.15.** An item of `panels` is either a `ceyx.panel` document (CON-3, with its
  `contract` and `contract_version`, CON-3.24), or a link to a library panel: `id`, `library`
  (the reference of the entry, CON-25.1), `version` (identity),
  `linked` (always `true`: a copy is a body) and `title` (optional, CON-3.8). A container is a
  panel (CON-3.15) that holds the placements of its own panels; a panel is placed either in a
  tab or in one container.
- **CON-2.16.** The fields of a filter (CON-2.6):

| Field | Type | Required | Detail |
|---|---|---|---|
| `id` | id | Yes | |
| `label` | text(200) | No | Absent: the name of the field (DSH-2) |
| `fields` | list 1..20 | One of `fields`, `parameter` | The field (CON-3.2); more than one only as equivalents, one per dataset |
| `parameter` | object | One of `fields`, `parameter` | A model parameter, named as a catalog item (CON-3.2) |
| `control` | enum | Yes | `list`, `dates`, `range`, `yes_no`, `parameter`; offered only for the field types it fits (10.5) |
| `scope` | object | Yes | `level`: enum `dashboard`, `tab_group`, `tab`, `panel`; `target`: the `id` of that tab group, tab or panel (absent for `dashboard`); `add` and `remove`: lists ≤ 200 of panel `id`s put in or taken out |
| `required` | boolean | No | Default `false`; a panel in scope waits for a value (10.5) |
| `locked` | boolean | No | Default `false`; a reader cannot change it |
| `multiple` | boolean | No | Default `true` for `list` |
| `all_except` | boolean | No | Whether "all except" is offered; default `true` |
| `parent` | id | No | The filter that narrows its values (cascade). Cycles are rejected (`CYX_CON_FILTER_CYCLE`) |
| `sits` | object | No | Where the control sits: `place`, enum `bar` or `panel`; with `panel`, `panel`, the `id` of a `controls` panel (CON-3.15). Absent: the bar |

- **CON-2.17.** A choice for the reader (10.8): `id`; `label` text(200); `kind`, enum `metric`,
  `field`, `date_level`, `panel_type`; `options`, a list of 2 to 20, each an object with an
  optional `label` and, by `kind`, `item` (a catalog item, CON-3.2, for `metric` and `field`),
  `date_level` (a value of CON-3.16) or `panel_type` (a type of CON-3.1 from `bar` to `map`);
  `default`, the position of one option (integer 0..19); `targets`, a list ≤ 200, each a
  `panel` and, for `metric`, `field` and `date_level`, the item it replaces or changes (`place`
  and `position`, both required, CON-3.9), for `panel_type` the `panel` alone; and `sits`, as for
  a filter. `id`, `label`, `kind`, `options` and `default` are required. The order of `choices` is the order
  shown.
- **CON-2.18.** `interactions` holds what joins one panel to another panel, a tab or another
  dashboard, so that a panel body never does (CON-3.5):

| Field | Type | Required | Detail |
|---|---|---|---|
| `cross_filter_mode` | enum | No | The mode readers start in (SEL-3): `filter` (default), `highlight`, `compare` |
| `cross_filter` | list ≤ 1 000 | No | Relations that differ from the default (10.9): `from` and `to` (panel `id`s) and `on` (boolean) |
| `drill_sets` | list ≤ 50 | No | Each a list of 2 to 60 panel `id`s that drill together (TBL-9.4) |
| `drill_targets` | list ≤ 1 000 | No | For a panel whose drill opens `detail_tab` or `dashboard` (CON-3.9): `panel`, and exactly one of `tab` (a detail tab) or `dashboard` (a reference, CON-25.1, text(320)) |
| `button_targets` | list ≤ 1 000 | No | For a button (CON-3.14): `panel`, and what its action needs of this dashboard: `tab`, `view` (the `id` of a view of CON-2.19), `set_filters` (a map by filter `id` of the value forms of CON-8.10, at most 50) or `clear_filters` (at most 50 filter `id`s) |
| `apply_button` | boolean | No | Filter changes wait for "Apply" (DSH-2.23); default `false` |
| `linked_scales` | list ≤ 50 | No | Each a list of 2 to 60 panel `id`s of one tab that share the value scale (VIS-2.10) |

- **CON-2.19.** `views` are the author's named views: each `id`, `name` text(200),
  `description` text(2 000, optional) and `state` (the form of CON-2.20). They are part of the
  definition, the same for every reader, shown first in the views menu (NAV-11), and are what
  a button's "apply a view" applies. A personal view is never part of a definition (CON-2.9).
- **CON-2.20.** `default_view` is what the reader finds on opening and what "Reset" returns
  to. It has the form of a `ceyx.view_state` (CON-8) restricted to `tab`, `filters`, `choices`
  and `panels`, and is complete in itself: it is read against the empty state (the first tab
  of `structure`, no filter value, each choice at its `default`, nothing changed in a panel),
  never against another view (CON-8.15). It may not hold `dashboard`, `as_of`, `full_screen`,
  `selections`, `drill`, an envelope or `form`; the schema does not have them.
- **CON-2.21.** `screen_mode`: `seconds_per_tab` (integer 5..3 600, default 30); `tabs` (the
  tabs shown, in order; absent: every tab of `structure`); `refresh`, an object with `mode`
  (enum `on_new_data` (default: it updates when the "new data" notice would show, DSH-7),
  `interval`, `off`) and, with `interval`, `seconds` (integer 60..86 400).
- **CON-2.22.** A document is rejected when it is valid field by field but: names a tab twice
  in `structure` or puts a tab group inside another (`CYX_CON_STRUCTURE_INVALID`); places a panel twice
  (`CYX_CON_PLACEMENT_OVERLAP`); or gives a choice, a view, a target or a condition a value
  its own lists do not have (`CYX_CON_REFERENCE_UNRESOLVED`).
- **CON-2.23.** An image file is added to a dashboard before a panel names it and is kept
  while a draft or a version of the dashboard names it. The stored bytes follow CON-3.13.
- **CON-2.24.** The limits of a dashboard are constants (CON-1.13):

| What | Limit |
|---|---|
| Size of a dashboard document, in canonical form | 2 MB |
| Depth of the JSON document | 24 |
| Tabs; panels in the dashboard; panels per tab, containers included | 100; 1 000; 60 |
| Levels of `structure`; nodes of `structure` | 3; 200 |
| Filters; choices; named views | 50; 20; 20 |
| Items per place; places filled per panel; notes per panel | 20; 12; 50 |
| Values of one filter in a view; code points of one value in a view | 1 000; 500 |
| Length of a name, title or label; of a description; of a text block | 200; 2 000; 10 000 code points |
| Images per dashboard; bytes of one image; bytes of all; pixels of one | 50; 2 MB; 16 MB; 4 096 × 4 096 |

- **CON-2.25.** A pattern (`kind`: `pattern`) is a dashboard in which a panel may be a
  `placeholder` (CON-3.15) and a place may hold an `empty` item (CON-3.9), each with a hint of
  what fits. In a dashboard of kind `dashboard` both are allowed in a draft and are a finding
  that blocks publishing (CON-36.2).

## CON-4 `ceyx.intent`

- **CON-4.1.** An intent says only what is asked: `purpose` (one of `figure`, `trend`,
  `comparison`, `breakdown`, `share`, `ranking`, `relationship`, `table`, `map`), `metrics`,
  `by`, `split_by`, and optionally `date_range`, `comparison`, `top` and `title`.
- **CON-4.2.** Ceyx completes it into a full `ceyx.panel` by the rules of CON-4.7 to CON-4.9.
  The rules carry a version, `intent_rules`, listed in capabilities. Completion reads only the
  intent and the catalog of the person; it asks no data, not even a count of members. The same
  intent, rules version and catalog always give the same panel, byte for byte, apart from an
  `id` Ceyx creates.
- **CON-4.3.** The answer is the completed panel and `decisions`, the list of what Ceyx
  decided: each the field of the panel (JSON Pointer), the rule applied (a code of CON-4.7 to
  CON-4.9, for example `type_from_purpose`) and its values, so that a program can explain or
  change it. An intent is never stored: what is stored is the panel.
- **CON-4.4.** An intent that cannot be satisfied (an item that cannot be combined with the
  others, a purpose the items do not fit) is refused with `CYX_CON_INTENT_NOT_SATISFIABLE`,
  which says which part and which purposes would fit; an item that is not in the person's
  catalog gives `CYX_CON_INTENT_ITEM_UNKNOWN`, the same whether it does not exist or may not be
  seen (PRI-8). Ceyx never swaps an item for another.
- **CON-4.5.** An intent is accepted wherever a panel body is: in `add_panel` and in
  `set_panel` (CON-5.13), which is how a `placeholder` of a pattern is filled. A program builds
  a whole dashboard from a pattern and a list of intents: each intent given for a placeholder
  takes its placement; an intent added without a position is placed by CON-5.4, in the order
  of the operations.
- **CON-4.6.** The fields of an intent:

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract` | enum | Yes | `ceyx.intent` |
| `contract_version` | text(32) | Yes | `1.0.0` |
| `purpose` | enum | Yes | CON-4.1 |
| `metrics` | list 1..4 | Yes | Catalog items (CON-3.2) |
| `by` | list ≤ 3 | No | Each an object: `field` (a catalog item, CON-3.2, required), `date_level` (CON-3.16) and, for `map`, `boundary_set` and `property` (text(200) each, both or neither; CON-3.17) |
| `split_by` | list ≤ 1 | No | One object: `field` (a catalog item, required) and `date_level` |
| `date_range` | object | No | CON-3.18 |
| `comparison` | enum | No | `previous_period`, `same_period_last_year` |
| `top` | integer 1..500 | No | Top N by the first metric |
| `parts_of_whole` | boolean | No | CON-3.19 |
| `title` | text(200) | No | Absent: the panel has no `title` and shows the name of its first metric |

- **CON-4.7.** Type. In `by`, a "date" is a field the catalog marks `is_time`. The type is the
  first row of this table whose condition holds; none holding is CON-4.4. Units are those of
  the catalog; two metrics without a unit count as the same unit.

| `purpose` | Condition | Type and options |
|---|---|---|
| `figure` | No `by`, or `by` is one date | `kpi`; the date goes to `trend_by` |
| `trend` | `by[0]` is a date; two metrics of different units | `combined` |
| `trend` | `by[0]` is a date | `line` |
| `comparison` | `by[0]` is a date | `bar`, vertical, grouped |
| `comparison`, `breakdown` | `by` has one field | `bar`, horizontal, grouped |
| `share` | One metric, `by` has one field, no `split_by` | `pie` |
| `share` | One metric, `by` has one field, `split_by` | `bar`, stacked to 100 % |
| `ranking` | One metric, `by` has one field that is not a date | `bar`, horizontal; `top` defaults to 10 |
| `relationship` | Two or three metrics, `by` has one field | `scatter` |
| `table` | No `split_by` | `table` |
| `table` | `split_by` | `pivot` |
| `map` | `by[0]` has a `boundary_set` | `map` with one `map_regions` layer |
| `map` | `by` is two fields, latitude then longitude | `map` with one `map_points` layer |

- **CON-4.8.** Places. Metrics go, in order, to the value place of the type (`value`; for
  `combined`, the first to `bars` and the second to `line`; for `scatter`, to `x`, `y` and
  `size`; for `table` and `pivot`, to `values`). `by` goes to `by` (`member` for `scatter`;
  `rows` for `table` and `pivot`; the layer's place for `map`), `split_by` to `split_by`
  (`columns` for `pivot`). A date without `date_level` takes `month`. Order: a date ascending;
  otherwise the first metric descending. `top` becomes `limit` by the first metric, without
  "Other". `comparison` becomes one item of `comparisons` (CON-3.20). `date_range` and
  `parts_of_whole` are copied.
- **CON-4.9.** Everything else is left absent, so it takes the defaults of the current
  `design_defaults` set (CON-2.2). The completed panel must pass the catalog rules of the check
  that block (CON-36.3); one that does not is CON-4.4, never a panel that cannot be asked. A
  condition that depends on data (CHT-3.3) is not known at completion: it acts when the panel
  is drawn.

## Example (shortened)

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
    "contract": "ceyx.panel",
    "contract_version": "1.0.0",
    "id": "p_region",
    "type": "bar",
    "title": "Sales by region",
    "data": {
      "places": {
        "value": [{ "metric": { "reference": "SALES" } }],
        "by": [{ "field": { "reference": "STORE.REGION" } }]
      },
      "order": [{ "by": { "place": "value" }, "direction": "descending" }]
    }
  }],
  "filters": [{
    "id": "f_region",
    "fields": [{ "reference": "STORE.REGION" }],
    "control": "list",
    "scope": { "level": "dashboard" }
  }]
}
```

## Errors

The codes of 11.1 apply to every field. These are added:

| Code | When | Class | Message | Rule |
|---|---|---|---|---|
| `CYX_CON_DESIGN_DEFAULTS_UNKNOWN` | `design_defaults` names a set this Ceyx does not have | `invalid_document` | The set of design defaults is not known. | CON-2.3 |
| `CYX_CON_PLACEMENT_OVERLAP` | Two placements of one tab or container overlap, one passes column 24, or a panel is placed twice | `invalid_document` | Two panels would overlap or a panel is outside the grid. | CON-2.4, CON-2.22 |
| `CYX_CON_STRUCTURE_INVALID` | `structure` names a tab twice, puts a tab group inside another, or leaves out a tab that is not a detail tab | `invalid_document` | The structure of tabs is not valid. | CON-2.13, CON-2.22 |
| `CYX_CON_FILTER_CYCLE` | The `parent` fields of filters form a cycle | `invalid_document` | Filters depend on each other in a circle. | CON-2.16 |
| `CYX_CON_INTENT_NOT_SATISFIABLE` | The items of an intent cannot be combined, or fit no row of CON-4.7 for its purpose | `invalid_document` | The intent cannot be turned into a panel. | CON-4.4, CON-4.9 |
| `CYX_CON_INTENT_ITEM_UNKNOWN` | An intent names an item that is not in the person's catalog | `model_changed` | The intent names something that is not in the catalog. | CON-4.4 |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A dashboard written with `navigation.layout` "tabs" and one without the field | The same stored bytes and identity | CON-2.2 |
| 2 | A document in normal form stored again | The same bytes | CON-2.2 |
| 3 | A release adds set 2 of defaults; a dashboard of set 1 | Draws as before; `use_design_defaults` moves it in one step, undone by its inverse | CON-2.3 |
| 4 | Two placements sharing one cell; a placement at column 20 with 6 columns | `CYX_CON_PLACEMENT_OVERLAP` | CON-2.4 |
| 5 | The same panel in two tabs | `CYX_CON_PLACEMENT_OVERLAP` | CON-2.4, CON-2.22 |
| 6 | A condition with a test `value_above` | `CYX_CON_UNKNOWN_FIELD` | CON-2.7 |
| 7 | A panel in `panels` placed nowhere | Stored; finding `CYX_CHECK_PANEL_UNPLACED` | CON-2.8 |
| 8 | A dashboard exported and imported into an installation without its palette and without one metric | Stored unchanged; `needs` lists the palette and the check reports the broken reference | CON-2.9 |
| 9 | `structure` with a tab group inside another; a tab named twice | `CYX_CON_STRUCTURE_INVALID` | CON-2.13 |
| 10 | Filter A with parent B and B with parent A | `CYX_CON_FILTER_CYCLE` | CON-2.16 |
| 11 | A drill that opens a detail tab | The target is in `interactions.drill_targets`; the panel body names no tab | CON-2.18, CON-3.5 |
| 12 | A button "apply a view" | Its target is the `id` of a view of `views`; a personal view cannot be named | CON-2.19 |
| 13 | `default_view` with `as_of` or `full_screen` | `CYX_CON_UNKNOWN_FIELD` | CON-2.20 |
| 14 | `screen_mode.refresh` with `mode` "interval" and `seconds` 30 | `CYX_CON_VALUE_INVALID` | CON-2.21 |
| 15 | A tab with 61 placements; a 51st filter | `CYX_CON_LIMIT` naming the limit | CON-2.24 |
| 16 | A published dashboard of kind `dashboard` holding a `placeholder` | The check blocks with `CYX_CHECK_PANEL_INCOMPLETE` | CON-2.25 |
| 17 | The same intent twice, same rules version and catalog | The same panel bytes apart from a created `id`; the same `decisions` | CON-4.2, CON-4.3 |
| 18 | Intent `trend` with one metric and a date without level | `line`, date at `month`, ascending | CON-4.7, CON-4.8 |
| 19 | Intent `share` with two metrics | `CYX_CON_INTENT_NOT_SATISFIABLE`, naming `metrics` and the purposes that fit | CON-4.4, CON-4.7 |
| 20 | Intent naming a metric outside the person's catalog, and one that does not exist | The same answer for both: `CYX_CON_INTENT_ITEM_UNKNOWN` | CON-4.4 |
| 21 | Intent `ranking` without `top` | `bar`, horizontal, `limit` 10 by the metric, no "Other" | CON-4.7, CON-4.8 |
| 22 | A pattern with three placeholders and three intents sent with `set_panel` | Each panel takes the placement of its placeholder | CON-4.5 |
| 23 | Completion of any intent | No request to Accipiter other than the catalog | CON-4.2 |
| 24 | Every file of `contracts/test-kit/ceyx.dashboard/`, read by the generated reader | The code and place of its `expected.json` | CON-2.11 to CON-2.21, CON-8.10, CON-8.13, CON-8.15 |
