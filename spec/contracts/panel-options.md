# 11.10 Panel (continued): the options of each type

Part of [`panel.md`](panel.md). It lists `look.options` and `look.hide_order` of each panel type,
so that the schema of `ceyx.panel` is a choice by `type` (CON-2.10), with one entry per type.
It is kept apart from `panel.md` to stay within the size of a file.

## CON-38 Options of each panel type

- **CON-38.1.** **What `options` holds.** `look.options` holds only the options this file gives
  the panel's type. Each option has the type and the default written here. Every default
  belongs to the set `design_defaults` 1 (CON-2.3).
  - A name the type does not have is `CYX_CON_PLACE_UNKNOWN` (CON-3.1).
  - A value outside the type of its option is `CYX_CON_VALUE_INVALID`.
  - A value equal to its default is not written (CON-2.2).
  - The types `text`, `image`, `button`, `controls`, `placeholder` and the four containers
    have no options and no `hide_order`.
- **CON-38.2.** **Too many items in a place.** More items in a place than CHT-2.5 or MAP-2.3
  allows is `CYX_CON_PLACE_UNKNOWN`, as a place the type does not have. The schema of the type
  says it, with the code given by `x-ceyx-code` (CON-1.26).
  - Too few items is not a fault of the document: a draft may be incomplete, and the check
    reports it (CHT-3.1).
  - An item of a kind the place does not accept is `CYX_CHT_PLACE_INVALID` (CHT-3.1).
- **CON-38.3.** **Options shared by the charts.** The chart types are the types of CHT-2.5
  other than `kpi`, `table`, `pivot` and `breakdown_tree`. Each of them has these options:

| Option | Type | Default | Rule |
|---|---|---|---|
| `value_labels` | enum `selective`, `all` | `selective`: the last, the maximum and the minimum | VIS-7.2 |
| `shown_multiples` | integer 1..48 | 12. Only for the types with the place `small_multiples` (CHT-2.1) | CHT-6.2 |

- **CON-38.4.** **Options of each chart type**, besides those of CON-38.3. A type this table
  does not name has only those of CON-38.3.

| Type | Option | Type of the value | Default | Rule |
|---|---|---|---|---|
| `bar` | `layout` | enum `grouped`, `stacked`, `full` (to 100 %) | `grouped` | CHT-2.5. `stacked` and `full` need `parts_of_whole` (CON-3.19) |
| `bar` | `orientation` | enum `vertical`, `horizontal` | Absent: horizontal when names would be cut, otherwise vertical | VIS-2.4 |
| `bar` | `shown` | integer 1..500 | 12 | CHT-4.2, CHT-6.2 |
| `bar` | `scroll` | boolean | `false`. It works only for horizontal bars | CHT-4.2 |
| `bar` | `cut_axis` | boolean | `false` | VIS-2.12 |
| `line` | `scale` | enum `linear`, `logarithmic` | `linear` | CHT-7.2 |
| `area` | `layout` | enum `stacked`, `full` (to 100 %) | `stacked` | CHT-2.5 |
| `pie` | `shape` | enum `pie`, `ring` | `pie` | CHT-2.5 |
| `scatter` | `scale` | enum `linear`, `logarithmic`, for both axes | `linear` | CHT-7.2 |
| `heatmap` | `shown_rows`, `shown_columns` | integer 1..100 each | 30 each | CHT-6.2 |
| `treemap` | `shown` | integer 1..500 | 50 | CHT-6.2 |
| `flow` | `shown_from`, `shown_to` | integer 1..50 each | 20 each | CHT-6.2 |

- **CON-38.5.** **The bounds of `shown`.** The upper bound of each option of the form `shown…`
  is the "most" of CHT-6.2. That "most" is a constant of the contract version. An administrator
  may lower it for the installation; then a larger value is drawn at the lower one and the
  check reports it.
- **CON-38.6.** **Options of `kpi`** (CON-3.21, KPI-2.1):

| Option | Type | Default | Rule |
|---|---|---|---|
| `trend_periods` | integer 2..60 | 12 | KPI-1.20 |
| `trend_style` | enum `line`, `area`, `bars` | `line` | KPI-2.1 |
| `trend_scale` | enum `shared`, `own` | `shared` in a card repeated per member; `own` in a KPI grid | KPI-1.11 |
| `on_click` | enum `drill`, `open`, `table`, `menu` | `menu`. With `open`, the target is in `interactions` | KPI-1.17 |
| `background` | enum `plain`, `highlighted` | `plain` | KPI-2.2 |
| `show_description` | boolean | `false`: the description is in the detail window | KPI-1.23, KPI-2.4 |
| `trend_marks` | boolean: the minimum and the maximum, each with its figure | `false` | KPI-2.1, KPI-2.4 |
| `show_data_as_of` | boolean | `false`: "Data as of" and the receipt stay in the menu of the card | KPI-2.1, DSH-8 |

- **CON-38.7.** **Options of `table` and `pivot`.** These are the author's starting values of
  TBL-11.1. The fields of the reader with the same names (CON-8.13) have the same form.

| Option | Types | Type | Default | Rule |
|---|---|---|---|---|
| `row_form` | `table`, `pivot` | enum `compact`, `by_columns` | `compact` | TBL-1.2 |
| `frozen` | `table`, `pivot` | as `frozen` of CON-8.13 | none | TBL-4.1 |
| `column_widths` | `table`, `pivot` | as `column_widths` of CON-8.13 | fit to content | TBL-4.10 |
| `metric_order` | `table`, `pivot` | as `metric_order` of CON-8.13 | the order of the place `values` | TBL-4.10 |
| `metric_level` | `pivot` | enum `first`, `last` | `last` | TBL-1.5 |
| `subtotals` | `pivot` | list ≤ 8 of enum `above`, `below`, `hidden`, one per level of the rows in order; a level without an entry is `below` | every level `below` | TBL-2.2 |
| `row_totals` | `table`, `pivot` | boolean: the row of grand total | `true` | TBL-2.2 |
| `column_totals` | `pivot` | boolean: the column of grand total | `true` | TBL-2.2 |
| `rows_without_data` | `table`, `pivot` | boolean: show every member | `false` | TBL-4.11 |
| `no_value` | `table`, `pivot` | enum `empty`, `dash` | `dash` | TBL-5.1 |
| `cell_marks` | `table`, `pivot` | list ≤ 20; each `item` (an item of `values`, a calculation or a comparison of the panel) and `mark` (enum `bar`, `color_scale`, `variance_bar`, `trend`); for `trend` also `date` (a date field, CON-3.2) and `periods` (integer 2..60, default 12) | none | TBL-5.2, TBL-5.3, TBL-5.8 |

  A `variance_bar` draws a difference or a percentage difference. Its good side is the
  `direction` of the comparison it draws (CON-3.20). A `variance_bar` on an item that is not a
  difference is `CYX_CON_VALUE_INVALID`.
- **CON-38.8.** **Options of `map`** (CON-3.17):

| Option | Type | Default | Rule |
|---|---|---|---|
| `projection` | enum `equal_area`, `mercator`, `globe` | Absent: chosen as MAP-3.5 says | MAP-3.5 |
| `start` | object: `latitude` (decimal −90..90), `longitude` (decimal −180..180) and `zoom` (integer 0..22), all three required | Absent: the extent of the data of the visible layers | MAP-2.4 |

- **CON-38.9.** **`hide_order`.** The parts of a panel that may hide when it is small (LAY-1.4),
  in the order in which they go, the first first. It is a permutation of the whole list of its
  type: a part named twice, or one missing, is `CYX_CON_VALUE_INVALID`. The schema refuses a
  list of another length; the reader of the panel refuses a part named twice.
  - `kpi` (KPI-1.12): `note`, `ranking`, `secondary`, `description`, `marks`, `status_text`,
    `comparison_3`, `comparison_2`, `trend`, `icon`, `target_bar`, `comparison_1`, `title`.
    Default: this order.
  - The chart types of CON-38.3 (VIS-9.1): `value_labels`, `axis_titles`, `tick_labels`,
    `axes`. Default: this order.
  - `table`, `pivot`, `breakdown_tree` and `map` have no `hide_order`: what they show by size is
    fixed by TBL-8 and MAP-2.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A `bar` panel with `options` `{"layout": "stacked", "shown": 20}` and `parts_of_whole` `true` | Accepted | CON-38.1, CON-38.4 |
| 2 | A `pie` panel with the option `scale` | `CYX_CON_PLACE_UNKNOWN` at `/look/options/scale` | CON-38.1 |
| 3 | A `bar` panel with `shown` 501, and one with `shown` 0 | `CYX_CON_VALUE_INVALID`, each | CON-38.4 |
| 4 | A `bar` panel with five metrics in `value` | `CYX_CON_PLACE_UNKNOWN` at `/data/places/value` | CON-38.2 |
| 5 | A `bar` panel with no item in `by` | Accepted; the check reports it | CON-38.2 |
| 6 | A `kpi` panel whose `hide_order` lacks `title`, and one that names `trend` twice | `CYX_CON_VALUE_INVALID`, each | CON-38.9 |
| 7 | A `text` panel with `options` | `CYX_CON_PLACE_UNKNOWN` at `/look/options` | CON-38.1 |
| 8 | A `pivot` panel with `subtotals` `["above", "hidden"]` and three levels of rows | Level 1 above, level 2 hidden, level 3 below | CON-38.7 |
| 9 | A `map` panel with `start` without `zoom` | `CYX_CON_FIELD_MISSING` at `/look/options/start/zoom` | CON-38.8 |
| 10 | A `table` panel with `cell_marks` `variance_bar` on a metric of `values` | `CYX_CON_VALUE_INVALID` | CON-38.7 |
