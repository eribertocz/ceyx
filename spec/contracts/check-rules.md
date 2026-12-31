# 11.9 The rules of the check

The closed list of what the check (CON-6, 11.3) can find in a draft or a version: the code of
each finding, its stage, its level, the rule it enforces and its safe fix when one exists. The
form of the report is CON-6 (11.3); the rules it applies are CON-36, here.

## CON-36 The rules of the check

- **CON-36.1.** How the tables are read. Each row is one rule of the check, with a stable code
  `CYX_CHECK_<NAME>`. `Level` is `blocks`, `warning` or `advice` (CON-6.3) and is fixed by this
  file, never by the author or the administrator. `When` is the exact condition, decided from
  the definition, the person's catalog and the planned queries alone (CON-6.1). `Message` is
  the fixed English text of the code (ERR-1.4: no value and no name); the values travel in
  `reason`. `Rule` is what the finding enforces. `Safe fix` is the edit offered as `safe`
  (CON-6.4); "—" means none is offered as safe, and any fix is a `choice`. The numbers in the
  conditions are constants of the `rules_version`, not configuration, so that CON-6.2 holds in
  every installation. The codes are part of the registry (ERR-1.2); a finding is data of a
  report and is never sent as a `ceyx.error`, so it has no class of ERR-2. The list is given in
  `ceyx.capabilities` with the `rules_version`.
- **CON-36.2.** Stage `form`: what the definition alone shows to be unfinished or without
  effect. It runs first; a panel with a `form` finding that blocks is not taken to the later
  stages.

| Code | Level | When | Message | Rule | Safe fix |
|---|---|---|---|---|---|
| `CYX_CHECK_PANEL_INCOMPLETE` | `blocks` | A required place of the type has no item; a place holds an `empty` item; a panel is a `placeholder`; a `text` has no block; an `image` names no image; a region layer has no boundary set | The panel still lacks something. | CON-5.8, CON-2.25, EDT-5.5 | — |
| `CYX_CHECK_PANEL_UNPLACED` | `warning` | A panel has no placement | A panel is placed in no tab. | CON-2.8 | — |
| `CYX_CHECK_ITEMS_UNPLACED` | `advice` | `data.unplaced` is not empty | The panel keeps items its type has no place for. | EDT-5.4, CON-3.9 | Remove the unplaced items |
| `CYX_CHECK_FILTER_NO_EFFECT` | `warning` | The scope of a filter, after `add` and `remove`, holds no panel | A filter reaches no panel. | EDT-10.4, DSH-2 | — |
| `CYX_CHECK_CHOICE_NO_EFFECT` | `warning` | A choice has no target | A choice acts on no panel. | EDT-12 | — |
| `CYX_CHECK_LOCKED_FILTER_EMPTY` | `warning` | A filter is `locked` and `default_view` gives it no value | A locked filter has no value. | DSH-2 | — |
| `CYX_CHECK_TARGET_MISSING` | `blocks` | A drill that opens `detail_tab` or `dashboard`, or a button whose action needs a tab, a view or filters, has no target in `interactions` | A drill or a button has no target. | CON-2.18, CON-3.14 | — |
| `CYX_CHECK_DETAIL_TAB_UNREACHED` | `advice` | A detail tab is the target of no drill and of no button | A detail tab cannot be reached. | NAV-3, CON-2.14 | — |
| `CYX_CHECK_NO_TAB_SHOWN` | `blocks` | Every tab of the navigation has a condition (`visible_when`), so no tab is sure to be shown | No tab is sure to be shown. | EDT-13.5 | — |
| `CYX_CHECK_LINK_HOST` | `blocks` | A link address whose host is not on the administrator's list | A link goes to a site that is not allowed here. | CON-3.12, ADM-2.2 | — |
| `CYX_CHECK_TYPE_NOT_AVAILABLE` | `blocks` | A panel type, or a design defaults set, this Ceyx does not list in capabilities (an imported definition) | The dashboard uses something this Ceyx does not have. | CON-2.9 | — |
| `CYX_CHECK_LOOK_NOT_AVAILABLE` | `warning` | `look.palette` or `look.typeface` names one this Ceyx does not have; the default is used | The dashboard names a palette or a typeface that is not installed. | CON-2.9, CON-2.12 | Return the option to its default |
| `CYX_CHECK_DESIGN_DEFAULTS_OLD` | `advice` | `design_defaults` is not the newest set | A newer set of design defaults exists. | CON-2.3 | — |
| `CYX_CHECK_ACCEPTANCE_UNUSED` | `advice` | An item of `accepted_findings` matches no finding | An accepted finding no longer occurs. | CON-6.5 | Withdraw the acceptance |

- **CON-36.3.** Stage `catalog`: the definition against the catalog of the person who asks,
  "what can be combined" and "check and estimate" (Accipiter DIS-3.2, JOB-7). A part outside
  that person's catalog follows CON-6.10.

| Code | Level | When | Message | Rule | Safe fix |
|---|---|---|---|---|---|
| `CYX_CHECK_REFERENCE_BROKEN` | `blocks` | A catalog item named by a panel, a filter, a choice or a view resolves neither by `id` nor by `reference` | The dashboard uses something that is no longer in the model. | CON-1.14, CON-3.2, EDT-5.10 | — |
| `CYX_CHECK_REFERENCE_RENAMED` | `advice` | An item resolves by `id` and its `reference` is no longer the model's name | An item was renamed in the model. | CON-3.2 | Write the new `reference` |
| `CYX_CHECK_NOT_COMBINABLE` | `blocks` | The items of one planned query cannot be combined | The items of the panel cannot be asked together. | EDT-4.3, TBL-10.3 | — |
| `CYX_CHECK_PATH_AMBIGUOUS` | `blocks` | The model offers more than one path between two datasets of a query and `paths` does not choose | The model offers several paths and none is chosen. | CON-3.9 | — |
| `CYX_CHECK_QUERY_REFUSED` | `blocks` | "Check and estimate" says a planned query is not valid, for a reason no other rule of this table names | A query of the panel is not accepted. | CON-6.1, ERR-3.2 | — |
| `CYX_CHECK_DATE_LEVEL` | `blocks` | An item or a choice uses a date level the catalog does not list for the field | The date level is not offered by the model. | CON-3.16 | — |
| `CYX_CHECK_WEEK_UNDER_PERIOD` | `blocks` | A pivot table or a drill path places the week of a date field under its month, quarter or year | A week cannot sit under another level of its date. | TBL-1.8, PVT-2.14 | — |
| `CYX_CHECK_FILTER_NOT_APPLIED` | `warning` | A panel in the scope of a filter has a dataset that the filter's field, and each of its equivalent fields, cannot reach | A filter does not apply to a panel in its scope. | CON-2.6, DSH-2 | Take the panel out of the scope |
| `CYX_CHECK_UNITS_DIFFER` | `blocks` | Metrics that share one scale (a place with the condition "same unit", CHT-3.2) have different units in the catalog | Metrics on one scale have different units. | CHT-3.2, VIS-2.6 | — |
| `CYX_CHECK_NOT_ORDERED` | `blocks` | A place with the condition "ordered" holds a field that is neither a date nor a number nor ordered by the model | The field has no order for this chart. | CHT-3.2 | — |
| `CYX_CHECK_TARGET_UNIT` | `blocks` | A target or a reference value that is a metric has a unit other than the value's | The target is in another unit. | KPI-1.5 | — |
| `CYX_CHECK_CONSTANT_UNIT` | `blocks` | The `unit` of an author's constant is not the catalog's unit for its metric | A reference typed by the author is in another unit. | CON-3.10 | — |
| `CYX_CHECK_CONTEXT_METRIC` | `blocks` | A comparison names a `context_metric` and the panel does not ask its time dimension | The comparison metric needs a date in the panel. | CON-3.20, CHT-4 | — |
| `CYX_CHECK_COMPARISON_NO_PERIOD` | `warning` | A period comparison in a panel that has no `date_range` and no date filter in scope | The comparison has no period to compare. | KPI-1.2, CHT-4 | — |
| `CYX_CHECK_COMPARISON_COARSE` | `blocks` | A period comparison whose shift is finer than the date level of the panel (a previous month on a chart by year) | The comparison is finer than the panel's dates. | CHT-4.8 | — |
| `CYX_CHECK_PARTS_NOT_ADDITIVE` | `blocks` | `parts_of_whole` is `true` and the catalog says the metric does not add over the dividing field (when the catalog says it, RDM-5.3) | The model says these values do not add up. | CON-3.19, CHT-1.4 | Remove the statement |
| `CYX_CHECK_CHOICE_OPTION` | `warning` | One option of a choice gives a panel that would have a blocking finding of this stage; the option is not offered to readers | An option of a choice cannot be used. | EDT-12 | — |
| `CYX_CHECK_LIBRARY_PANEL` | `blocks` | A linked library panel, or the version named, no longer exists or is in the Trash bin | A library panel is not available. | CON-2.15, EDT-6 | — |
| `CYX_CHECK_BOUNDARY_SET` | `blocks` | A region layer names a boundary set, or a property, the installation does not have | The map uses boundaries that are not installed. | MAP-4.1, CON-3.17 | — |
| `CYX_CHECK_DRILL_FIELDS` | `warning` | A drill or a button opens a detail tab that receives none of the fields it would pass | The detail tab receives nothing from this drill. | TBL-10.9, CON-2.14 | — |

- **CON-36.4.** Stage `quality`: the rules of 10.2 to 10.8 and of chapters 14 to 16 that the
  definition and the catalog can show to be broken.

| Code | Level | When | Message | Rule | Safe fix |
|---|---|---|---|---|---|
| `CYX_CHECK_PANEL_TOO_SMALL` | `warning` | A placement is smaller than the minimum size of the panel's type | A panel is smaller than its type allows. | LAY-1.12, LAY-1.4 | — |
| `CYX_CHECK_FIT_TOO_TALL` | `warning` | A tab with `fit_to_screen` whose rows would be under 8 px in a viewport 1 080 px high | The tab is too tall to fit the screen. | LAY-1.9 | — |
| `CYX_CHECK_PARTS_NOT_DECLARED` | `advice` | A type or option that shows parts of a whole (CHT-1.4) without `parts_of_whole`; it is drawn in the honest form with its notice | The chart is not stated to show parts of a whole. | CON-3.19, CHT-1.4 | — |
| `CYX_CHECK_SECOND_SCALE` | `advice` | A `combined` panel uses its second scale | Two aligned panels are clearer than two scales. | VIS-2.6 | — |
| `CYX_CHECK_FORMAT_RULES_OVERLAP` | `warning` | Two format rules of one panel, on the same item and the same `on`, have ranges that share a value; the first in the list wins | Two format rules cover the same values. | EDT-16.3, CON-3.9 | — |
| `CYX_CHECK_TYPED_FIGURE` | `advice` | A text run holds a number of four or more digits other than a year from 1900 to 2100, or a number beside a percent sign or a currency sign | A text holds a figure typed by hand. | EDT-19.2, PRI-2 | — |
| `CYX_CHECK_MAP_AMOUNT` | `advice` | A region layer colors regions by a metric whose unit in the catalog is not a percentage | An amount by region tends to show the size of the regions; a rate reads better. | MAP-5.4 | — |
| `CYX_CHECK_TAB_NAME_REPEATED` | `warning` | Two tabs, or two tab groups, of the same parent have the same name (compared by CNV-4) | Two tabs have the same name. | NAV-3 | — |

- **CON-36.5.** Stage `accessibility`: what the definition shows to fail a person who does not
  see the screen or its colors (PRI-21). Contrast is not in this list: an author chooses only
  palette slots (CON-3.4), whose pairs the design system proves (DSG-2.4).

| Code | Level | When | Message | Rule | Safe fix |
|---|---|---|---|---|---|
| `CYX_CHECK_TITLE_MISSING` | `warning` | A panel that shows data has no `title` | A panel has no title. | VIS-14.3, CON-3.9 | — |
| `CYX_CHECK_DESCRIPTION_MISSING` | `advice` | A chart, a map or a KPI card has no `description`; the generated sentence is read alone | A panel has no description for a screen reader. | VIS-14.3, CON-3.9 | — |
| `CYX_CHECK_IMAGE_DESCRIPTION` | `blocks` | An `image` panel has no `description` and is not `decorative` | An image has no description. | CON-3.13, EDT-19.3 | — |
| `CYX_CHECK_BUTTON_TEXT` | `blocks` | A `button` has an empty `text` | A button does not say what it does. | CON-3.14, EDT-14 | — |
| `CYX_CHECK_COLOR_ONLY` | `blocks` | A format rule has a `slot` and neither `icon` nor `text` | A format rule uses color as its only sign. | EDT-16.3, DSG-5 | — |
| `CYX_CHECK_MEMBER_COLORS` | `warning` | `look.member_colors` gives colors to more than eight members of one field | More than eight members of a field have their own color. | DSG-3.7 | — |
| `CYX_CHECK_HEADING_ORDER` | `advice` | The headings of a text panel skip a level | The headings of a text skip a level. | NAV-6.8, CON-3.11 | — |

- **CON-36.6.** Stage `speed`: from the queries planned for the default view of each tab
  (CON-6.9). Nothing in this stage blocks.

| Code | Level | When | Message | Rule | Safe fix |
|---|---|---|---|---|---|
| `CYX_CHECK_TAB_QUERIES` | `warning` | The default view of a tab plans more than 50 queries; the count is in `reason` | A tab asks for many queries when it opens. | PRF-1, PRF-6 | — |
| `CYX_CHECK_TAB_PANELS` | `warning` | A tab holds more than 25 panels, containers not counted | A tab holds many panels. | PRF-1, CON-2.24 | — |
| `CYX_CHECK_TAB_MAPS` | `warning` | A tab holds more than 6 `map` panels | A tab holds many maps. | PRF-3 | — |
| `CYX_CHECK_PANEL_HEAVY` | `warning` | Accipiter's cost class for a query of the panel is `heavy` (CON-6.9; outside CON-6.2) | A panel is costly to ask. | EDT-5.6, SC-7 | — |

- **CON-36.7.** What the check does not find. A condition that depends on data ("few
  members", "not negative", a count over a limit of CHT-6 or MAP-6, values without a shape or
  with several, classes left empty) cannot be a finding, because the check asks no data
  (CON-6.1) and must answer the same for the same input (CON-6.2). It is said where it
  happens: the panel takes its honest form or its table view with the reason (state
  `fallback`, CON-10; CHT-3.3, CHT-6.1, MAP-4.4), for the author as for any reader, and the
  editor shows those panel states beside the findings (EDT-21).
- **CON-36.8.** **The check of 0.5.0**, with which the first dashboards are published. It has every
  rule of the stages `form` and `accessibility`, and of `catalog` those the definition and the
  catalog decide alone: `CYX_CHECK_REFERENCE_BROKEN`, `CYX_CHECK_REFERENCE_RENAMED`,
  `CYX_CHECK_TARGET_UNIT`, `CYX_CHECK_CONSTANT_UNIT` and `CYX_CHECK_LIBRARY_PANEL`. Its
  `rules_version` is 1. Until `design_defaults` is filled (0.7.0, CON-12.12), its set 1 counts as
  available and any other is `CYX_CHECK_TYPE_NOT_AVAILABLE`. `kpi` is the only type of panel, and
  `value` its only required place: a dashboard with a panel of another type is not published before
  the version that brings it, with its required places. No library panel exists before 0.15.0, so
  every link to one is `CYX_CHECK_LIBRARY_PANEL`. It asks Accipiter nothing beyond the catalog,
  plans no query and offers no fix: `queries` and every `fixes` are `[]`. The other rules, the
  counts of queries and the fixes enter with 0.10.0, which raises `rules_version` (CON-6.7). Until
  then what they would find is seen where it happens, in the state of the panel (CON-10). A person
  whose catalog is empty, or who has none now, can publish nothing that names the model: each item
  is `CYX_CHECK_REFERENCE_BROKEN`; with no catalog, `catalog_version` is empty. The `reason` of
  every finding is `{}`, because no text of these codes takes a value, and its `rule` is the first
  its row names.

## Errors

This file names no failure: its codes are findings (CON-36.1), listed in the tables above. The
errors of asking for the check are in 11.3.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | For every code of CON-36.2 to CON-36.6, one definition that meets its `When` and one that does not | The finding with that code, level, stage and `rule`; no such finding | CON-6.7, CON-36.1 |
| 2 | The list of codes in `ceyx.capabilities` against this file | The same codes and levels, with the `rules_version` | CON-36.1 |
| 3 | A panel with an empty required place and a metric out of the catalog | Only `CYX_CHECK_PANEL_INCOMPLETE`: the panel is not taken to the `catalog` stage | CON-36.2 |
| 4 | A filter with scope `tab` whose tab has no panel | `CYX_CHECK_FILTER_NO_EFFECT`, `warning`; it can be accepted with a reason | CON-36.2, CON-6.5 |
| 5 | An imported dashboard with a link to a host off the list | `CYX_CHECK_LINK_HOST` blocks; `needs` has `link_host` | CON-36.2, CON-2.9 |
| 6 | A metric renamed in the model, named with `id` | `CYX_CHECK_REFERENCE_RENAMED` with a safe fix; applying it changes no planned query | CON-36.3, CON-6.4 |
| 7 | A bar chart with two metrics, one in EUR and one in units | `CYX_CHECK_UNITS_DIFFER` blocks | CON-36.3 |
| 8 | A panel in the scope of a filter on a field its dataset cannot reach, with no equivalent field | `CYX_CHECK_FILTER_NOT_APPLIED`; its safe fix takes the panel out of the scope | CON-36.3 |
| 9 | A pie without `parts_of_whole`; with it | `CYX_CHECK_PARTS_NOT_DECLARED` as advice; no finding | CON-36.4 |
| 10 | A text "Sales grew 12 % to 1 250 000"; a text "Plan 2026" | `CYX_CHECK_TYPED_FIGURE`; no finding | CON-36.4 |
| 11 | An image without description; the same marked `decorative` | `CYX_CHECK_IMAGE_DESCRIPTION` blocks; no finding | CON-36.5 |
| 12 | A format rule with a color slot only | `CYX_CHECK_COLOR_ONLY` blocks | CON-36.5 |
| 13 | A tab whose default view plans 51 queries with 20 panels; a tab of 26 panels and 30 queries | `CYX_CHECK_TAB_QUERIES` with the count; `CYX_CHECK_TAB_PANELS`; both are warnings and the dashboard stays publishable | CON-36.6 |
| 14 | A tab with 7 map panels | `CYX_CHECK_TAB_MAPS` | CON-36.6 |
| 15 | A pie whose field has 9 members in the data | No finding of the check; the panel falls back to bars and says why, and the editor lists that state | CON-36.7 |
| 16 | An administrator changes any configuration value | No level and no threshold of this file changes | CON-36.1 |
| 17 | In 0.5.0: a definition for each code of CON-36.8 and one without it; a KPI card whose two metrics cannot be combined; the same definition checked twice | The finding, and none; `publishable` is `true`; the same bytes, with `queries` and `fixes` `[]` | CON-36.8, CON-6.2 |
