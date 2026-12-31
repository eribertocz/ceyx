# 11.10 Panel

`ceyx.panel`: one panel in full. It is used inside a dashboard (CON-2.15) and as a library
panel. This file was split from 11.2 to stay within the size of a file; the identifiers are
unchanged.

## CON-3 `ceyx.panel`

- **CON-3.1.** A panel has five parts: what it is (`id`, `type`, titles), `data`, `look`,
  `behavior` and `notes` (CON-3.9). The types, the places each type has and the options each
  accepts are those of chapters 14 (charts, `kpi`, `table`), 15 (`pivot`) and 16 (`map`) and of
  CON-3.15, and are listed in `ceyx.capabilities`; a type that is not listed
  (`CYX_CON_TYPE_UNKNOWN`), or a place or option the type does not have
  (`CYX_CON_PLACE_UNKNOWN`), is rejected.
- **CON-3.2.** A catalog item is named by an object with `reference` (text(500): the model's
  name, as Menura's query takes it) and, when the model declares it, `id` (text(200)). Ceyx
  resolves by `id` first, so a renamed item keeps working; without `id`, a rename is a broken
  reference (10.8). Stable `id`s arrive with Menura 1.5.0 (RDM-5.2, RDM-5.21).
- **CON-3.3.** Panels without data use the same contract: `text` (CON-3.11), `image`
  (CON-3.13), `button` (CON-3.14) and the types of CON-3.15. Links follow CON-3.12.
- **CON-3.4.** A color is always a slot of the palette or a status, never a free color code,
  so that themes, contrast and color-blind safety hold for every dashboard.
- **CON-3.5.** A panel body holds no identifier of its dashboard: no tab, placement, filter,
  choice, view or other panel, and no target of a drill or of a button. Those live in the
  dashboard (CON-2.7, CON-2.14, CON-2.18), keyed by the panel's `id`. So the same body can be a
  library panel; when a panel is saved to the library, what the dashboard held about it stays
  in the dashboard. A link (CON-3.12) is not such an identifier: an address and a
  reference (CON-25.1) mean the same from any dashboard. The one exception is a container, which
  names the panels it holds and the conditions of their placements (`visible_when`, CON-2.14,
  CON-3.15) and cannot be a library panel.
- **CON-3.6.** A filter is structure, never text: `field` (CON-3.2), `operator` (one of the
  closed list of CON-3.23) and `values` (a list ≤ 1 000, typed by the catalog: text, number as
  a decimal string, date, instant, boolean). In the schema a value is a text of at most 2 000
  code points or a boolean; that its form fits the field's type, and the number of values for
  the operator, are checked by the reader (`CYX_CON_OPERATOR_TYPE`). Each operator is accepted only for the field
  types CON-3.23 gives it. Filters of a panel are joined by "and".
- **CON-3.7.** One writer. Menura's query takes its filter as text in its expression
  language. Only the planner writes that text, from the structure of CON-3.6 and by the table
  of CON-3.23, quoting every name and writing every value as a literal by Menura's rules (a
  text literal doubles `'`). No value an author, a reader or a program gives is ever joined to
  that text by any other code, and `LIKE` and `ILIKE` are never written, because Menura gives
  them no escape character. A test suite of hostile values (quotes, `%`, `_`, comment marks,
  control characters, text of the longest accepted length) proves that each one arrives as the
  same value and changes nothing else in the query.
- **CON-3.8.** A linked library panel is used as it is. The dashboard may change its `title`
  and everything the dashboard holds outside the panel body: its placement and condition, the
  filters whose scope reaches it, the choices that act on it and its interactions (CON-2.18).
  Any change to the body is made in the library panel, or after unlinking; an edit that tries
  is refused (`CYX_EDIT_LINKED_PANEL`).
- **CON-3.9.** The fields of a panel body. Inside a panel an item is named by `place` and
  `position` (from 0; default 0), a calculation or a comparison by its `id`. The fields of the
  parts Data, Look and Behavior sit in the objects `data`, `look` and `behavior`; those of
  Identity and Notes sit at the root, beside `contract` and `contract_version` (CON-3.24). Where
  this table gives no length or form, `contracts/schemas/ceyx.panel.schema.json` decides.

| Part | Field | Type | Required | Detail |
|---|---|---|---|---|
| Identity | `id` | id | Yes | |
| Identity | `type` | enum | Yes | CON-3.1 |
| Identity | `title`, `subtitle` | text(200) | No | Without `title` the panel shows the name of its first metric |
| Identity | `description` | text(2 000) | No | Read by a screen reader before the generated sentence (VIS-14.3); the check asks for it |
| Data | `places` | object | No | Per place of the type, a list ≤ 20 of items. An item has exactly one of `metric` (CON-3.2), `field` (CON-3.2) or `empty` (`accepts`: `metric`, `field` or `date`; `hint` text(200); CON-2.25), and optionally `date_level` (CON-3.16), `label` text(200), `short` (enum `thousands`, `millions`) and `decimals` (integer 0..6). The unit is the model's and cannot be changed |
| Data | `unplaced` | list ≤ 20 | No | Items set aside when the type changed (EDT-5.4). They are never asked; the check reports them |
| Data | `layers` | list ≤ 3 | No | Only for `map` (CON-3.17) |
| Data | `parts_of_whole` | boolean | No | CON-3.19; default `false` |
| Data | `calculations` | list ≤ 10 | No | Only the four of PRI-2. Each: `id`, `kind` (enum `difference`, `percent_difference`, `percent_of`, `rank`), `of` and, except for `rank`, `against` (items, comparisons or reference values of this panel), `label` text(200); for `rank`, `smallest_first` boolean (default `false`) and `within_parent` boolean (default `false`). No formula field exists. `rank` is offered only over a complete set held whole (PVT-5.5) |
| Data | `comparisons` | list ≤ 3 | No | CON-3.20 |
| Data | `filters` | list ≤ 20 | No | The panel's own filters (CON-3.6) |
| Data | `date_range` | object | No | CON-3.18 |
| Data | `order` | list ≤ 5 | No | Each `by` (an item, a calculation or a comparison) and `direction` (enum `ascending`, `descending`) |
| Data | `limit` | object | No | Top N: `count` (integer 1..the most of the type, CHT-6.2; 50 000 for a type it does not list), `by` (as in `order`), `other` (boolean; "Other" only when the model gives that group, CHT-4.2) |
| Data | `reference_values` | list ≤ 10 | No | Each `id`, `label` text(200) and either `metric` (CON-3.2) with `per_category` (boolean: asked with the "by" field and drawn as a mark per category, or without it and drawn as one line) or `constant` (CON-3.10) |
| Data | `paths` | list ≤ 20 | No | The author's answer when the model offers more than one path between two datasets: `from`, `to` (datasets) and `path` (its name in the catalog, sent as the only relationship of the path) |
| Data | `reader_may` | object | No | CON-3.22 |
| Look | `options` | object | No | The options of the type (CON-38.1 to CON-38.8), as capabilities list them; only what differs from the default (CON-2.2) |
| Look | `hide_order` | list ≤ 13 | No | The parts that hide first when the panel is small, in order (CON-38.9) |
| Look | `empty_text` | text(200) | No | The author's sentence for "no results" (10.5), instead of the standard one |
| Look | `format_rules` | list ≤ 10 | No | Each: `on` (enum `value`, `percent_of_target`, `change`), `item`, `from` and `to` (decimals; `from` included, `to` excluded; one may be absent), `status` (enum `good`, `warning`, `bad`, `neutral`), `slot` (CON-3.4, optional), `icon` (a name of the icon set, optional), `text` text(200, optional), and `unit` as in CON-3.10 when `on` is `value`. A rule is evaluated on the exact value, never on the rounded one |
| Behavior | `cross_filter` | object | No | `sends`, `receives`: booleans (10.9) |
| Behavior | `drill` | object | No | `path` (list ≤ 10 of fields, each with optional `date_level`), `opens` (enum `in_place`, `beside`, `tree`, `detail_tab`, `dashboard`; the target of the last two is in `interactions`, CON-2.18), `one_click` (boolean), `filters_dashboard` (boolean) (TBL-9, TBL-10) |
| Behavior | `detail_window` | object | No | `values` (list ≤ 3 of metrics) and `panel` (one panel body of type `line`, `area` or `bar`, without `behavior`) (10.8) |
| Notes | `notes` | list ≤ 50 | No | Each: `id`, `anchor` (one of `date`; `from` and `to`; or `point`, a list of field and typed value) and `text` text(500) |
| Notes | `accepted_findings` | list ≤ 20 | No | Findings of this panel the author accepted (CON-6.5): `code`, `reason` text(500) |

- **CON-3.10.** An author's constant (a target, a reference value, a bound of a format rule on
  a value) is an object with `value` (decimal), `for` (the metric it was typed against,
  CON-3.2) and `unit` (text(64): the unit the catalog gave for that metric when it was typed;
  absent when the catalog gave none). It is always shown marked "author's reference". When
  the catalog's unit for that metric is no longer `unit`, the constant is not drawn, the panel
  says "reference in another unit", and the check blocks publishing (CON-36.3).
- **CON-3.11.** A `text` panel holds `blocks`, a list ≤ 100. A block is a `heading` (`level`
  2 to 4), a `paragraph` or a `list` (`ordered`: boolean; `items`). Each holds `runs`, at most
  10 000 code points per block; a run is `text` with optional `bold`, `italic` and `link`
  (CON-3.12), or a live `value`: a metric (CON-3.2) with optional `filters` (CON-3.6),
  `date_range` (CON-3.18), `short` and `decimals`, asked like any figure and shown with its
  receipt, never a typed figure. This is the only form the server accepts. Markdown is read
  only in the editor, to turn typed or pasted text into these blocks: heading, paragraph,
  list, strong, emphasis and link nodes are kept, and every other node becomes its literal
  text.
- **CON-3.12.** A link, in a text or a button, is exactly one of `address` (text(2 000)) or
  `reference` (a reference of CON-25.1, text(320)). An address must be an absolute `https` address
  (`CYX_CON_LINK_SCHEME` otherwise). Its host must be on the list of link hosts the
  administrator allows (ADM-2.2, given in `ceyx.capabilities`); a host that is not is a
  finding that blocks (CON-36.2) and the text is shown without a link, because the list belongs
  to the installation and not to the definition (CON-2.9). A link opens in a new browser tab
  with `rel="noopener noreferrer"`, so the other site learns nothing of where it came from.
- **CON-3.13.** An `image` panel holds `image` (the `id` of an item of `images`, CON-2.11) and
  `description` (required unless `decorative` is `true`). Every image, the logo of the
  installation included, is PNG, JPEG or WebP, recognized by its content; anything else, SVG
  included, is refused (`CYX_CON_IMAGE_FORMAT`). It is decoded behind the door `images/`
  (9.3) under the limits of CON-2.24 (`CYX_CON_IMAGE_TOO_LARGE`), one image at a time, and
  written again without metadata, animation or color profile; what is stored, under the hash
  of the new bytes, is the rewritten file. An image is served only within a request allowed
  to view a dashboard version that names it, with its fixed media type,
  `X-Content-Type-Options: nosniff` and `Content-Security-Policy: default-src 'none'`.
- **CON-3.14.** A `button` panel holds `text` text(200) and one `action` of the closed list:
  `go_to_tab`, `apply_view`, `set_filters`, `clear_filters`, `open_detail_tab`, `open_receipt`,
  `export`, `open_link`. `open_link` carries its `link` (CON-3.12). What an action needs of
  the dashboard (a tab, a view of CON-2.19, filters) is in `interactions.button_targets`
  (CON-2.18). A button never runs code (PRI-16).
- **CON-3.15.** The types of this chapter, besides `text`, `image` and `button`:

| Type | Is | Fields |
|---|---|---|
| `controls` | A box where filter and choice controls sit (`sits`, CON-2.16) | None of its own |
| `placeholder` | An empty place of a pattern (CON-2.25) | `hint` text(200); `purposes`, a list of the purposes of CON-4.1 that fit |
| `container_plain`, `container_section` | A container with its own inner grid (LAY-1.6); a section has a title and is an entry of the outline of the long page | `placements` (CON-2.14) of the panels it holds |
| `container_tabs`, `container_accordion` | A container with several parts, one open at a time or each opened by itself | `parts`, a list ≤ 20, each `id`, `name` text(200) and `placements` |

  A container holds at most 60 panels and never another container; its inner grid has the 24
  columns of CON-2.14, drawn in the container's width.
- **CON-3.16.** Date levels are the grains Menura's query takes (Menura QRY-4.1): `day`,
  `week` (ISO 8601: it starts on Monday), `month`, `quarter`, `year`, and only those the
  catalog lists for the field (`grains`). Fiscal and custom calendars are not offered until
  the model has them (RDM-5.13).
- **CON-3.17.** A `map` panel holds `layers`, at most three (MAP-2.1). A layer has `id`, `type`
  (enum `map_regions`, `map_points`, `map_density`, `map_flows`), its own `places` (those of
  MAP-2), `visible` (boolean, default `true`) and `filters` (list ≤ 20, CON-3.6: its own
  filters, applied with those of the panel and of the dashboard). For `map_regions` and for
  `map_flows` between regions: `boundary_set` (the name of a boundary set of the
  installation) and `property` (the property of the set the field is matched to, MAP-4.2);
  for `map_flows` both ends use them. For `map_regions` also: `level_sets` (list ≤ 3, one per
  item of the place `levels` in its order, each `boundary_set` and `property`) and `classes`:
  `method` (enum `round`, `rank`, `typed`, default `round`), `count` (integer 2..9, default 5)
  and, for `typed`, `breaks` (decimals, ascending) (MAP-5.2). The source of a `map_density`
  (MAP-5.5) is not written: it is `cells` when the layer has the place `cell`, and `points`
  otherwise. The places of a `map_flows` end are `from_latitude` and `from_longitude`, or
  `from_region`, and the same with `to_`. The panel's options are those of CON-38.8.
- **CON-3.18.** A date range names `field` and either `from` and `to` (dates) or `relative`:
  `unit` (a date level of CON-3.16), `count` (integer 1..1 000) and `include_current`
  (boolean). A fixed range is closed on dates. On an instant field it runs from 00:00 of the
  first day to 00:00 of the day after the last, the end excluded, in the time zone of the
  Accipiter session. A relative range is `count` whole units of the calendar, ending with the
  unit that holds the session's reference time when `include_current` is `true` and with the
  unit before it otherwise (PRI-12); years are calendar years and weeks are ISO weeks. Under
  "See as of" the reference time is that of the past session. A panel's `date_range` on a
  field replaces, for that panel, the dashboard's date filter on the same field, and the panel
  header says so (DSH-3.2); every other filter in scope still applies.
- **CON-3.19.** Parts of a whole. Ceyx never decides by arithmetic whether parts add up to
  their total (PRI-2). `parts_of_whole: true` is the author's statement that, in this panel,
  they do; the catalog's own statement, when it has one (RDM-5.3), wins over it. A type that
  shows parts of a whole (CHT-1.4) is drawn as such only with that statement; without it the
  panel is drawn in the honest form with the notice "these values do not add up to the total"
  (CHT-1.4), and the check says so (CON-36.4).
- **CON-3.20.** `comparisons` holds at most three, each: `id`; `kind` (enum `previous_period`,
  `same_period_last_year`, `target`, `metric`); for `target` and `metric`, either `metric`
  (CON-3.2) or, for `target` only, `constant` (CON-3.10); for the two period kinds, optionally
  `context_metric` (a context metric of the model the author chose, used instead of the second
  query with moved dates, and accepted only where the panel has its time dimension, CHT-4);
  `show` (list of enum `value`, `difference`, `percent_difference`, `percent_of`); and
  `direction` (enum `up_is_good`, `down_is_good`, `neutral`). Comparison and target are data
  of the panel, never places: this is their one representation for every type.
- **CON-3.21.** The KPI card (10.3) in this contract: type `kpi`; places `value` (one metric,
  or several for a KPI grid), `trend_by` (one
  date), `secondary` (at most three metrics), `ranking_by` (one field: the first three members
  by the value, asked with order and limit) and `repeat_by` (one field: one card per member,
  by the rules of small multiples, CHT-2.1); comparisons and target in `comparisons`; status
  in `format_rules`; the author's note in `notes`. Its options are those of CON-38.6 and its
  `hide_order` that of CON-38.9.
- **CON-3.22.** `reader_may` says what a reader may change beyond the standard exploration
  (DSH-10): `move_fields` (boolean: move fields between the areas of a pivot table, TBL-1.7),
  `add_fields` (list ≤ 50 of fields the reader may add) and `break_down_by` (list ≤ 50 of
  fields offered as the next level of a drill, TBL-9.3). What the reader then sets is in
  `ceyx.view_state` (CON-8).
- **CON-3.23.** The operators of a filter, their meaning and the text the planner writes
  (`f` is the quoted field, `v` a literal). Text comparison is exact for `is` and `one_of` and
  ignores case for the three operators of text search, by Menura's `LOWER`. "No value" is the
  absence of a value (`NULL`); an empty text is a value.

| Operator | Field types | Keeps the rows where | Menura expression |
|---|---|---|---|
| `is` | text, number, date, boolean | The value equals `v` | `f = v` |
| `is_not` | text, number, date, boolean | The value differs from `v`, or there is no value | `(f <> v OR f IS NULL)` |
| `one_of` | text, number, date | The value is one of the list | `f IN (v1, …)` |
| `none_of` | text, number, date | The value is none of the list, or there is no value; it is what "all except" writes | `(NOT (f IN (v1, …)) OR f IS NULL)` |
| `between` | number, date | The value is from `v1` to `v2`, both included | `f BETWEEN v1 AND v2` |
| `between` | instant | The day of the value, in the time zone of the session, is from `v1` to `v2`, both included (CON-3.18) | `CAST(f AS DATE) BETWEEN v1 AND v2` |
| `greater_than`, `at_least`, `less_than`, `at_most` | number, date | The comparison holds | `f > v`, `f >= v`, `f < v`, `f <= v` |
| `greater_than`, `at_least`, `less_than`, `at_most` | instant | The comparison holds for the day of the value, in the time zone of the session | The same with `CAST(f AS DATE)` for `f` |
| `contains`, `starts_with`, `ends_with` | text | The text holds, starts with or ends with `v`, without regard to case | `CONTAINS(LOWER(f), LOWER(v))`, `STARTSWITH(…)`, `ENDSWITH(…)` |
| `is_empty` | any | There is no value | `f IS NULL` |
| `is_not_empty` | any | There is a value | `f IS NOT NULL` |

- **CON-3.24.** The limits of a panel are those of CON-2.24 and of the lists of CON-3.9. A
  panel, in a dashboard (CON-2.15) or in the library, is a document with `contract`
  `ceyx.panel`, `contract_version` and the body; a library panel is at most 256 kB and 20
  deep.

## Verification

- Menura 1.7.0, tried 2026-12-31: it has no literal of an instant with its time zone and refuses to compare one
  with `TIMESTAMP '…'` (`E0F-03`). So CON-3.23 compares an instant by its day, and a value with an hour
  given to a filter of an instant is `CYX_CON_OPERATOR_TYPE`. The first range of a query goes in its
  `date_range` and needs no text.

Menura's specification, read 2026-12-09:

- The wide-table `filter` is a text in Menura's expression language. It accepts comparison,
  `IN`, `BETWEEN`, `IS NULL`, `AND`, `OR`, `NOT`, and the functions `LOWER`, `CONTAINS`,
  `STARTSWITH` and `ENDSWITH` (Menura E0F-10.2); literals are text (with `'` doubled), number,
  boolean, `DATE '…'` and `TIMESTAMP '…'`. `LIKE` and `ILIKE` have no escape character, so
  Ceyx does not use them. Every operator of CON-3.23 maps to this subset.
- `LOWER` is the Unicode simple case mapping, one character to one character: "without regard
  to case" in CON-3.23 means exactly that mapping, and accents are compared as written.
- A filter may not span datasets (`E_CROSS_DATASET_FILTER`): the reason for the equivalent
  fields of CON-2.6.
- Out of Menura's version 1: filters on the value of a metric (RDM-5.6), so no operator of
  CON-3.23 takes a metric.
- Grains are `day`, `week` (ISO, Monday), `month`, `quarter`, `year`, at most one per date
  field in a query (Menura QRY-4.1).

## Errors

The codes of 11.1 apply to every field. These are added:

| Code | When | Class | Message | Rule |
|---|---|---|---|---|
| `CYX_CON_TYPE_UNKNOWN` | A panel `type`, or a layer type, that capabilities do not list | `invalid_document` | The type of the panel is not known. | CON-3.1 |
| `CYX_CON_PLACE_UNKNOWN` | A place or an option the type does not have, or more items than a place accepts | `invalid_document` | The panel has a place or an option its type does not have. | CON-3.1 |
| `CYX_CON_OPERATOR_TYPE` | A filter operator used with a field type CON-3.23 does not give it, or with the wrong number or type of values | `invalid_document` | The filter operator does not fit the field. | CON-3.6 |
| `CYX_CON_LINK_SCHEME` | A link address that is not an absolute `https` address | `invalid_document` | A link must be an https address. | CON-3.12 |
| `CYX_CON_IMAGE_FORMAT` | An image whose content is not PNG, JPEG or WebP, or that cannot be decoded | `invalid_document` | The image is not a PNG, JPEG or WebP file. | CON-3.13 |
| `CYX_CON_IMAGE_TOO_LARGE` | An image over the bytes or the pixels of CON-2.24, or a dashboard over its number or total bytes of images | `limit` | The image is over a limit. | CON-3.13 |
| `CYX_CON_CONTAINER_NESTED` | A container placed inside a container, or stored as a library panel | `invalid_document` | A container cannot be placed here. | CON-3.5, CON-3.15 |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A `bar` panel with a place `rows` | `CYX_CON_PLACE_UNKNOWN` naming the place | CON-3.1 |
| 2 | A metric renamed in the model, named with `id`; the same without `id` | Resolves; broken reference | CON-3.2 |
| 3 | A panel body with a field naming a tab or a filter `id` | `CYX_CON_UNKNOWN_FIELD`: the schema has no such field | CON-3.5 |
| 4 | Filter values `O'Brien`, `50%_off`, `--`, `'; DROP`, a tab character, 2 000 code points | Each arrives at Menura as the same value; the rest of the query is byte-identical to the query with a plain value | CON-3.7 |
| 5 | `contains` "50%" on a field holding "50% off" and "500 off" | Only the first row; the expression uses `CONTAINS`, never `LIKE` | CON-3.7, CON-3.23 |
| 6 | `contains` "north" on "North" and "NORTH"; `is` "north" | Both rows; no row | CON-3.23 |
| 7 | `is_not` "North" and `none_of` ["North"] on rows with no region | The rows with no value are kept | CON-3.23 |
| 8 | `is_empty` on a row with empty text and a row with no value | Only the row with no value | CON-3.23 |
| 9 | `greater_than` on a boolean field | `CYX_CON_OPERATOR_TYPE` | CON-3.6 |
| 10 | A fixed range 1 to 31 March on an instant field | From 1 March 00:00 to 1 April 00:00 excluded, in the session zone | CON-3.18 |
| 11 | "Last 3 months" with and without `include_current`, reference time 9 December | October to December; September to November | CON-3.18 |
| 12 | A panel with its own `date_range` under a dashboard filter on the same date field | The panel uses its own range and says so; other filters apply | CON-3.18 |
| 13 | A target constant typed against a metric in EUR; the catalog later says USD | Not drawn; "reference in another unit"; `CYX_CHECK_CONSTANT_UNIT` blocks | CON-3.10 |
| 14 | A text block sent as Markdown or HTML in one string | Stored and shown as that literal text; nothing is parsed by the server | CON-1.7, CON-3.11 |
| 15 | Pasted Markdown with an image and raw HTML, in the editor | Blocks with the image and the HTML as literal text | CON-3.11 |
| 16 | A link `http://…`, `javascript:…` or a relative address | `CYX_CON_LINK_SCHEME` | CON-3.12 |
| 17 | A link to a host off the allowed list | Stored; shown as text without a link; `CYX_CHECK_LINK_HOST` blocks | CON-3.12 |
| 18 | An SVG file named `.png`; a PNG of 5 000 × 5 000 pixels | `CYX_CON_IMAGE_FORMAT`; `CYX_CON_IMAGE_TOO_LARGE` | CON-3.13 |
| 19 | A JPEG with location metadata | The stored and served file has none; it is named by the hash of the rewritten bytes | CON-3.13 |
| 20 | An image asked by someone who may view no version that names it | The `not_found` answer of CON-13.4 | CON-3.13 |
| 21 | A stacked bar without `parts_of_whole` | Drawn grouped with the notice; finding `CYX_CHECK_PARTS_NOT_DECLARED` | CON-3.19 |
| 22 | A `kpi` with four comparisons | `CYX_CON_LIMIT` | CON-3.20 |
| 23 | A comparison of kind `metric` against another metric, showing `percent_of` | Accepted; the figure is marked "calculated in Ceyx" | CON-3.20, PRI-2 |
| 24 | A `map` with four layers; a region layer with `classes.count` 12 | `CYX_CON_LIMIT`; `CYX_CON_VALUE_INVALID` | CON-3.17 |
| 25 | A container inside a container | `CYX_CON_CONTAINER_NESTED` | CON-3.15 |
| 26 | Changing a linked library panel's `data` from the dashboard | `CYX_EDIT_LINKED_PANEL`; its title and its scope can be changed | CON-3.8 |
| 27 | A value 99.96 % of target with a rule "from 100: good" | Status "below": the rule reads the exact value | CON-3.9 |

## To verify

- A structured form of filter in Menura's query, with values apart from the text (RDM-5.8).
  Until it exists, CON-3.7 stands.
