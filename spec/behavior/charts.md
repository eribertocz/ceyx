# 14. Charts

The closed catalog of panel types that draw data, what each accepts, which queries each one
needs, and how Ceyx suggests one. How a chart must look and move is 10.6; the pivot table is
chapter 15 and maps chapter 16. It builds on PRI-1, PRI-2 and CON-3.

## CHT-1 Principles

- **CHT-1.1.** The list of panel types is closed. A type exists only when it is named by the
  chart catalog (CHT-2.5), by the map panel of chapter 16 (MAP-2.3), by the content panels of
  CON-3.3 (`text`, `image`, `button`) or by the containers of LAY-1.6. Capabilities list them
  (CON-12).
- **CHT-1.2.** A chart draws only what a query answered or one of the four calculations of
  PRI-2. Positions that follow from drawing (one bar on top of another) are not figures: a
  figure shown as a number always comes from a query or from PRI-2.
- **CHT-1.3.** A total is its own query, never the sum of the parts (PRI-2). This holds for
  every label "total", every percentage of a whole and every "rest". A percentage of the whole
  is the "percentage of one over another" of PRI-2: the part divided by the answer of the
  query of the whole.
- **CHT-1.4.** Whole and parts. The types that show parts of a whole are: `bar` and `area`
  stacked or to 100 %, `pie`, `treemap`, `funnel`, `flow` and `waterfall`. One of them is
  drawn as such only when it is stated that the parts add up to the whole (CHT-1.8). Ceyx
  never decides it by arithmetic: it adds no parts, not even as a hidden check (PRI-2).
- **CHT-1.5.** Every chart has a table view with the same figures (VIS-14). A screen reader
  gets the name and description of VIS-14.3, and "Show as table" is the next control.
- **CHT-1.6.** Planning is a pure function (8.3): the same panel, view state and catalog
  give the same queries, in the same order, and the same colors per member (DSG-3.7).
- **CHT-1.7.** Each type has an approved reference image, committed under
  `spec/interface/reference/` before its milestone (FLU-6.2), and image tests in CI against it
  (VIS-13). A review link outside the repository is never the authority.
- **CHT-1.8.** Who states that parts add up, and what is drawn when nobody does:
  1. The catalog, when it says how the metric adds over the dividing field (RDM-5.3). The
     `kind` of a metric in Accipiter's catalog (`base`, `derived` or `context`) does not say it.
  2. Until then, the author: the panel field `data.parts_of_whole` (CON-3.19), `false` by
     default, set in the editor (EDT-5.11).
  3. Not stated: the honest form of CHT-1.9, with the notice "these values do not add up to
     the total". When the catalog says the metric does not add, the editor offers these types
     dimmed for it (DSG-6.2) and `parts_of_whole` cannot be set.
  4. Stated, but the dividing field is cut by a limit (CHT-4.2, CHT-4.7 row 3) and the model
     gives no "Other" group (RDM-5.7): the honest form, with the notice "not every part is
     shown".
- **CHT-1.9.** The honest form of each type, used by CHT-1.8 and CHT-3.3:

  | Type | Honest form |
  |---|---|
  | `bar` stacked or to 100 % | `bar` grouped |
  | `area` stacked or to 100 % | `line` |
  | `pie`, `treemap` | `bar`, horizontal, by value |
  | `funnel` | `bar`, in the order of the stages |
  | `flow` | `table` |
  | `waterfall` | Separate bars, one per step, with "these steps do not explain the whole change" |

- **CHT-1.10.** A waterfall never shows a remainder. Ceyx computes no figure "not explained":
  the start and the end are their own queries, each step is a queried value, and when it is
  not stated that the steps explain the end (CHT-1.8) the honest form is drawn.

## CHT-2 The catalog

- **CHT-2.1.** Every type with a `by` place also has the place `small_multiples` (none or one
  field): the chart is repeated once per member, with the same scales and the same order
  (VIS-2.10).
- **CHT-2.2.** The sparkline is not a type: it is what `line`, `area` and `bar` become at
  the smallest size class (LAY-1.12).
- **CHT-2.3.** Not in the catalog, and why: histogram and box plot (they need groups or
  percentiles the model must give; they come when the model offers them, RDM-5.34 and
  RDM-5.36), gauge (the bullet
  says the same in less space and with less distortion), 3D of any kind, word cloud
  (size of words cannot be compared).
- **CHT-2.4.** A type moves from ECharts to the own engine only when the own version passes,
  measured in CI, the image comparison of VIS-13.2 against the reference image (CHT-1.7), the speed
  budgets of PRF-1 and the accessibility checks of VIS-14. A dashboard does not change when a
  type moves: the definition names the type, never the engine.
- **CHT-2.5.** The chart catalog. Places are written as `name` (how many; kind), where M is a
  metric, F a field and D a date field. Comparisons and targets (`comparisons`, CON-3.20),
  reference values, filters, order, limit and detail window are fields of the panel (CON-3.9),
  not places.

  | Type | Shows | Places | Engine |
  |---|---|---|---|
  | `kpi` | One figure and its context (10.3) | `value` (1; M; several for a KPI grid, CON-3.21); `secondary` (0–3; M); `trend_by` (0–1; D); `ranking_by` (0–1; F); `repeat_by` (0–1; F) | Own |
  | `bar` | Values by category; grouped, stacked or to 100 %; vertical or horizontal | `value` (1–4; M); `by` (1; F or D); `split_by` (0–1; F) | Own |
  | `line` | Values over an ordered field, usually time | `value` (1–4; M); `by` (1; D or ordered F); `split_by` (0–1; F) | Own |
  | `area` | As line, filled; stacked or to 100 % | `value` (1; M); `by` (1; D or ordered F); `split_by` (0–1; F) | Own |
  | `combined` | Bars and a line on one time axis; the only type with a second scale (VIS-2) | `bars` (1–2; M); `line` (1–2; M); `by` (1; D) | Own |
  | `pie` | Parts of a whole; pie or ring; at most 6 parts | `value` (1; M); `by` (1; F) | Own |
  | `scatter` | Two metrics per member; a third as size | `x` (1; M); `y` (1; M); `size` (0–1; M); `member` (1; F); `color_by` (0–1; F) | Own |
  | `waterfall` | How a start becomes an end through steps | `value` (1; M) with `steps` (1; F), or `steps` (2–12; M) | Own |
  | `bullet` | A figure against a target and ranges | `value` (1; M); `by` (0–1; F); the target in `comparisons` and the ranges in `format_rules` | Own |
  | `slope` | The change of each member between the first and the last period of the range | `value` (1; M); `by` (1; F); `date` (1; D) | Own |
  | `rank_over_time` | The rank of each member over time (PRI-2, rank over the complete set) | `value` (1; M); `by` (1; F); `date` (1; D) | Own |
  | `heatmap` | A value by two fields, as color | `value` (1; M); `rows` (1; F or D); `columns` (1; F or D) | ECharts |
  | `calendar` | A value per day, as a calendar | `value` (1; M); `date` (1; D at level day) | ECharts |
  | `treemap` | Parts of a whole in one or two levels | `value` (1; M); `levels` (1–2; F) | ECharts |
  | `funnel` | Stages that narrow | `value` (1; M) with `stages` (1; F), or `stages` (2–12; M) | ECharts |
  | `flow` | Amounts moving from a source to a destination | `value` (1; M); `from` (1; F); `to` (1; F) | ECharts |
  | `radar` | Up to 8 metrics of at most 8 members, same unit | `values` (3–8; M); `member` (0–1; F) | ECharts |
  | `table` | Rows as given, without a columns area | `columns` (0–20; F or D); `values` (0–20; M); at least one item | Own |
  | `pivot` | The pivot table (chapter 15, TBL-1) | `rows` (0–8; F or D); `columns` (0–4; F or D); `values` (1–20; M) | Own |
  | `breakdown_tree` | A drill seen as a tree (TBL-9.17) | `value` (1; M); `levels` (1–20; F) | Own |

## CHT-3 What each place accepts

- **CHT-3.1.** A place states the kind (metric, field, date field), how many, and
  conditions (CHT-2.5, CHT-3.2). Capabilities list them (CON-12); the editor and the check use
  that list. An item of another kind is refused with `CYX_CHT_PLACE_INVALID`; more items than
  the place holds is `CYX_CON_PLACE_UNKNOWN` (CON-38.2); fewer is reported by the check.
- **CHT-3.2.** Conditions used by the catalog, with their constants:
  1. "same unit": the metrics share a scale (`bar`, `line`, `radar`). Different units block
     publishing (`CYX_CHECK_UNITS_DIFFER`); while the catalog gives no unit (RDM-5.2) the
     condition is not judged and the chart is drawn.
  2. "few members": `pie` 6 parts, colors by member 8 (DSG-3.1), `radar` 8 members.
  3. "ordered": `line` and `area` need a date field, a number, or a field the model orders
     (RDM-5.9; until then only date fields and numbers).
  4. "not negative": `pie`, `treemap`, `funnel`, `area` stacked.
  5. "adds up": CHT-1.4.
- **CHT-3.3.** A condition that depends on data ("few members", "not negative") is checked
  on the result. When it fails the chart falls back to its honest form (CHT-1.9), says so in
  the panel, and the editor lists it beside the findings; it is never a finding of the check,
  which reads no data (CON-36.7). It never draws a shape
  that lies and never drops data to fit.
- **CHT-3.4.** A fallback is the state `fallback` of `ceyx.panel_result` (CON-10), never an
  error. Its `reason` is one of: `over_limit` (CHT-6.1), `too_many_parts`, `negative_values`
  (CHT-3.3), `not_parts_of_whole`, `cut_by_limit` (CHT-1.8); for a table,
  `too_many_rows_to_calculate` (CON-10.10). The panel shows the reason in
  words and, for `over_limit`, the count and the limit.

## CHT-4 Queries of a chart

- **CHT-4.1.** Queries of one panel that are identical to another panel's are sent once
  (8.3).
- **CHT-4.2.** Too many categories. Two different things limit what is drawn:
  1. The author's `limit` ("top 10 customers by Sales") is part of the question: the screen,
     the export and the receipt all carry it, and the title says it.
  2. The display cap is not part of the question: a bar chart shows the first N categories by
     its order (N is the author's; 12 when not set, CHT-6.2) and the line "and M more", which
     opens the table view. The query asks only those N, with Menura's order and limit; M
     comes from the count (CHT-6.1). An export has every member by default (EXP-2.2).
  3. Bars do not scroll inside the panel by default. The author may turn scrolling on for
     horizontal bars only; it is never used in screen mode, in a tab that fits the screen
     (LAY-1.9) or in print (LAY-2), where the chart shows N and "and M more".
  4. An "Other" bar with a value is drawn only when the model gives that group (RDM-5.7).
     Ceyx never computes "Other" by subtracting (PRI-2).
- **CHT-4.3.** Missing is not zero. A period without a row is a gap in a line and an empty
  place in bars, unless the model says missing means zero. Ceyx never fills.
- **CHT-4.4.** The period in progress. A period is "in progress" when its end (CHT-4.10) is
  later than the `freshness.data_as_of` of the receipt of the marks (Accipiter RCP-2.5a);
  when `data_as_of` is null (live tables), when its end is later than the reference time of
  the session (PRI-12). Its mark is drawn differently (dashed line, hatched bar: VIS-5.5) and
  is named "in progress" in the detail window and in the table view.
- **CHT-4.5.** The time axis is continuous: points are placed by the start of their period
  (CHT-4.10), and a period without a row keeps its place (VIS-2.8).
- **CHT-4.6.** Order: time ascending; categories by value descending, or the model's own
  order when the field has one (RDM-5.9); the author may fix another (VIS-3). Order is always
  done by Accipiter, never on rows already received. The planner writes a total order: the
  chosen key, then every field of the query ascending (Menura QRY-4.5; Menura QRY-4.6), so equal
  values always come in the same order. A change of order by a reader asks again with the same
  limit (VIS-3.2).
- **CHT-4.7.** The queries a chart may need. Each is planned only when the panel uses it:

  | # | Need | Query |
  |---|---|---|
  | 1 | The marks | The metrics, the fields of `by` and `split_by`, their date levels, the filters in scope, the order and the limit |
  | 2 | The whole (CHT-1.3) | The same as row 1 without the field that divides, and without order and limit |
  | 3 | Series limit | The first metric of `value` by the field of `split_by` (or of `small_multiples`), without the date, with order and limit, over the same filters. Row 1 is then filtered to those members (`one_of`). The panel says "top 8 of 31 by Sales over the range shown"; 31 is a count (CHT-6.1) |
  | 4 | The ends of the axis | Only without a date range in force: the date field alone at the chart's level, without metrics, first and last row (CHT-4.10) |
  | 5 | The count of members | CHT-6.1 |
  | 6 | Comparison | Row 1 with the date range moved (CHT-4.8) |
  | 7 | Reference values and targets | CHT-4.9 |
  | 8 | Small multiples | One query with the extra field, never one per member |
  | 9 | Detail window made by the author | Its own query, asked on rest (EDT-15) |

- **CHT-4.8.** Comparison with another period (`previous_period`, `same_period_last_year`).
  1. It is a second query: row 1 of CHT-4.7 with the date range on the panel's time dimension
     moved. The planner in the server moves it; the browser never computes a date. The time
     dimension is the date field of the axis; without one, the date field of the one date
     filter that reaches the panel, or the one the author names in `comparison`.
  2. The shift. `same_period_last_year` shifts by 1 year. `previous_period` shifts a relative
     range (`unit`, `count`) by `count` units of `unit`; an absolute range that covers exactly
     n whole years, quarters, months or ISO weeks (the largest unit that fits) by n of that
     unit; any other absolute range by its number of days.
  3. How a date moves (identical to Menura CTX-3a.2): a shift by months or quarters maps a
     day to the same day number, or to the last day of the target month when that day does
     not exist (31 March − 1 month = 28 or 29 February). A shift by years maps 29 February to
     28 February. Weeks shift by 7 days per unit. A week shifted by months or quarters is the
     ISO week that contains its Monday shifted as a day. A week shifted by years is the ISO
     week with the same number in the shifted ISO week-numbering year (week 53 maps to week
     52 when the target year has no week 53).
  4. The moved range runs from the first day of the shifted period that contains `from` to
     the last day of the shifted period that contains `to`, periods being those of the chart's
     level (as Menura E4-8.4). Each mark is paired with the row whose period is its own period
     shifted.
  5. The level of the chart must be equal to or finer than the unit of the shift; otherwise
     the comparison is not offered and the check blocks it. Without a date range in force the
     comparison is not asked: that query fails with `CYX_CHT_COMPARISON_NO_RANGE` and the
     panel shows its values without it (`partial`, CON-10).
  6. A period in progress (CHT-4.4) is shown with both values and the mark "in progress"; no
     difference and no percentage is calculated for it.
  7. The other way: the author names a context metric of the model (Menura CTX-2) in the
     comparison (`context_metric`, CON-3.20). It is asked in the marks query instead of the
     second query, and only where the panel has its time dimension (Menura CTX-3.1). Ceyx
     cannot tell which context metric is "previous period of X" until the catalog says it
     (RDM-5.14), so it never picks one by itself.
  8. A list cut by a limit (CHT-4.2) is compared whole: the second query has neither the order nor
     the limit of row 1, and at most 10 000 rows; with more, the comparison fails (`partial`) and
     says why. So a member with a value in the other period is never "no basis for comparison" only
     because it was not among the first ones then.
  9. A limit counts members, not rows. When the chart has another field besides the limited one, the
     members are asked first, as row 3 of CHT-4.7 does for the series, and row 1 is filtered to them:
     "top 10 customers" by year has the ten customers with every year.
  8. The conformance cases of Menura CTX-3a.2 are run against the planner; a difference is a
     defect of Ceyx.
- **CHT-4.9.** A reference value or a target is one of three kinds (VIS-11):
  1. a metric asked without the chart's `by` field, over the same filters: one line;
  2. a metric asked with the chart's `by` field: one mark per category;
  3. a constant typed by the author, stored with the unit of the metric it was typed against
     (CON-3.10): one line.
  "Average of the categories shown" is not offered: an average is a metric of the model
  (PRI-2), and the editor says so.
- **CHT-4.10.** The periods of the axis. The Ceyx server lists every period of the chart's
  level between the two ends of the date range in force and gives each its first and last
  day: calendar years, quarters and months, ISO weeks starting on Monday, days (the grains of
  Menura QRY-4.1; fiscal periods are not offered, RDM-5.13). Without a date range, the ends come
  from row 4 of CHT-4.7. The browser places marks by these periods and never derives one.

## CHT-5 Suggesting a chart

- **CHT-5.1.** The suggestion never picks a type whose conditions the data fail (CHT-3.3).
- **CHT-5.2.** The intent's `purpose` (CON-4.1) chooses among the types offered for the same
  items: `share` takes `pie` or `bar` to 100 %, `ranking` takes `bar` by value,
  `relationship` takes `scatter`, `table` takes row 10 of CHT-5.3. A map is suggested only for
  the purpose `map`: until the model marks a field as a place (RDM-5.9) no rule picks a map by
  itself.
- **CHT-5.3.** The suggestion table. Rows are tried in order; the first that fits wins. The
  input is the list of chosen items (m metrics, d date fields, f other fields), whether the
  panel has a target, the units of the metrics and the member counts of CHT-5.4.

  | # | Chosen | Suggested | Also offered |
  |---|---|---|---|
  | 1 | m = 1, d = 0, f = 1, with a target | `bullet` | `bar` |
  | 2 | m = 1, d = 0, f = 0 | `kpi` | — |
  | 3 | m = 1, d = 1, f = 0 | `bar` when the level is year or the range in force has at most 6 periods (CHT-4.10); else `line` | `area`; `calendar` at level day |
  | 4 | m = 1, d = 0, f = 1 | `bar`, horizontal, by value descending | `pie` when the field has at most 6 members; `treemap` |
  | 5 | m = 1, d = 1, f = 1 | `line` with `split_by`: one color per member when the field has at most 8 members; else small multiples of the first 12 (CHT-4.7 row 3) | `area` stacked, `rank_over_time`, `heatmap` |
  | 6 | m = 1, d = 0, f = 2 | `bar` grouped when the field with fewer members has at most 4; else `heatmap`. `by` is the field with more members | `bar` stacked, `flow`, `treemap` of two levels |
  | 7 | m = 2, same unit, d = 0, f = 1 | `bar` grouped | `slope`, `radar` |
  | 8 | m = 2, different units, d = 1, f = 0 | `combined`: first metric as bars, second as line | Two `line` panels, one above the other |
  | 9 | m = 2 or 3, d = 0, f = 1, the field with more than 12 members | `scatter`: `x`, `y`, `size` in the order chosen | `table` |
  | 10 | Anything else | `pivot` when f + d ≥ 2 and m ≥ 1; else `table` | — |

- **CHT-5.4.** Details that make the table exact:
  1. The member count of a field is asked once per session and field with Accipiter's values
     function (Accipiter DIS-5.3), which returns at most 1 000 values and says whether there
     are more. A count that cannot be had counts as "more than 1 000".
  2. Two units are "the same" only when both are known and equal; an unknown unit counts as
     different.
  3. On equal member counts in row 6, `by` is the field chosen first.
  4. Items keep the order in which they were chosen inside each place.
  5. The rules carry a version, `suggestion_rules`, listed in capabilities; the same items,
     catalog and version give the same panel, byte for byte (CON-4.2).

## CHT-6 Limits

- **CHT-6.1.** The count of members is known before a part of the data could be drawn.
  1. A type with a display cap asks row 1 of CHT-4.7 with its limit N. When fewer than N rows
     come back, their number is the count and no other query is made.
  2. Otherwise the count is a count query: row 1 without order and limit, asked as a set of
     pages of Accipiter, of which only the total is read (PVT-6.2). A cheaper count is a need
     (RDM-5.18). It is asked once per view state.
  3. Over the "most" of CHT-6.2 the chart is not drawn with a part of the data: the panel
     shows its table view, which pages through everything, says the count and the limit
     (`fallback`, reason `over_limit`, CHT-3.4) and offers a filter. The check tells the
     author. Nothing is cut, in silence or otherwise (PRI-1).
- **CHT-6.2.** The limits per type. "Shown" values are defaults of the design (CON-2.3) that
  the author may change up to "most"; the two marked constant are fixed by CHT-3.2. "Most"
  values are constants of the contract version (CON-38.5) that the administrator may lower
  [Default].

  | Type | Shown when the author sets nothing | Most [Default] |
  |---|---|---|
  | `bar` | 12 categories and "and M more" (CHT-4.2) | 500 categories |
  | `line`, `area` | 8 series (constant); every point of the range | 10 000 points per series, drawn reduced (VIS-9.3) |
  | `pie` | 6 parts (constant) | 6 parts (constant) |
  | `scatter` | Every member | 50 000 members |
  | `heatmap` | 30 by 30 | 100 by 100 |
  | `treemap` | 50 leaves | 500 leaves |
  | `flow` | 20 by 20 | 50 by 50 |
  | Small multiples | 12 | 48 |

- **CHT-6.3.** Whether a chart is drawn as vector or on a canvas, and when motion becomes a
  cross-fade, follow PRF-3.28 and PRF-3.29; this chapter holds no number for them.
- **CHT-6.4.** On a public link every "most" is also capped by the `max_rows` that Accipiter's
  capabilities state for the public identity (the external lane): the lower value holds.

## CHT-7 The same in every chart

- **CHT-7.1.** Selection and cross-filter follow 10.9 (SEL); drill follows TBL-9 and TBL-10;
  notes VIS-7.7; the detail window VIS-8; "looking closer" VIS-10; the keyboard VIS-14.5;
  print LAY-2.
- **CHT-7.2.** A scale other than linear (logarithmic) is a choice of the author for `line`
  and `scatter`, only with positive values, and the axis says it. It is never chosen by Ceyx.
- **CHT-7.3.** Negative values: bars grow from zero to both sides; the zero line is drawn with
  the stroke `stroke.2` of the tokens (DSG-5.10).
- **CHT-7.4.** The color of each member is the one DSG-3.7 assigns for the dashboard and the
  field; a chart never assigns colors on its own.

## Errors

| Code | When | Class | Message | Rule |
|---|---|---|---|---|
| `CYX_CHT_PLACE_INVALID` | A place holds an item of a kind it does not accept | `invalid_document` | This place does not accept this item. | CHT-3.1 |
| `CYX_CHT_COMPARISON_NO_RANGE` | A comparison with another period is asked with no date range in force on the time dimension | `invalid_document` | The comparison needs a date range. | CHT-4.8 |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Stacked bars, `parts_of_whole` true | Drawn stacked; total label from its own query | CHT-1.3, CHT-1.8 |
| 2 | Stacked bars of distinct customers, `parts_of_whole` not set | Drawn grouped, with "these values do not add up to the total"; no query of the whole compared with a sum | CHT-1.4, CHT-1.8 |
| 3 | Pie with a negative value, or 9 members | `bar` by value; `fallback` with `negative_values` or `too_many_parts` | CHT-3.3, CHT-3.4 |
| 4 | Bar chart, 300 categories, nothing set | 12 shown by value, "and 288 more" opening the table; no "Other" bar; no scroll | CHT-4.2 |
| 5 | A month without rows in a line | A gap at the month's place | CHT-4.3, CHT-4.10 |
| 6 | "Data as of" 28 Nov, reference time 9 Dec, monthly chart | November drawn "in progress"; December has no mark | CHT-4.4 |
| 7 | Same items chosen twice | Same suggested type, same panel bytes | CHT-5.3, CON-4.2 |
| 8 | Two panels with the same query | Sent once | CHT-4.1 |
| 9 | Small multiples by a field of 20 members | One marks query; the first 12 by the metric; "top 12 of 20" | CHT-2.1, CHT-4.7, CHT-6.2 |
| 10 | Scatter of 60 000 members | Table view, "60 000 members, limit 50 000", a filter offered; no point drawn | CHT-6.1 |
| 11 | A type moved from ECharts to the own engine | Passes the image comparison of VIS-13.2 | CHT-2.4 |
| 12 | Waterfall, `parts_of_whole` not set | Separate bars with "these steps do not explain the whole change"; no remainder figure | CHT-1.10 |
| 13 | Any chart, screen reader | Name and description of VIS-14.3; table view reachable as the next control | CHT-1.5 |
| 14 | Author's `limit` 10 on a bar chart of 300 customers | 10 bars, title says "top 10"; export has 10 rows | CHT-4.2 |
| 15 | Line by month split by a field of 31 members | Series query without the date; "top 8 of 31 by Sales over the range shown" | CHT-4.7 |
| 16 | `same_period_last_year` over 1 to 29 February 2028 | Second query over 1 to 28 February 2027 | CHT-4.8 |
| 17 | `previous_period` on "last 3 months", monthly | Range moved back 3 months; each month paired with the month 3 before | CHT-4.8 |
| 18 | Weekly chart, week 53 of 2026, same period last year | Paired with week 52 of 2025 | CHT-4.8 |
| 19 | Comparison on a KPI with no date range in force | Value shown; comparison absent with `CYX_CHT_COMPARISON_NO_RANGE` | CHT-4.8 |
| 20 | Reference "average of the bars" | Not offered; a metric without `by` draws one line | CHT-4.9 |
| 21 | One metric and a field of 5, then of 7 members | `pie` offered, then not offered | CHT-5.3 |
| 22 | One metric, a date and a field whose count fails | Small multiples of the first 12 | CHT-5.4 |
| 23 | A metric dropped on the `by` place of a bar chart | `CYX_CHT_PLACE_INVALID` | CHT-3.1 |
| 24 | Public link whose lane allows 100 000 rows; a "most" set to 500 000 | Limit applied is 100 000 | CHT-6.4 |
| 25 | Stacked area cut to 8 series, no "Other" from the model | Lines, with "not every part is shown" | CHT-1.8 |
| 26 | Bar chart of 9 categories, cap 12 | No count query | CHT-6.1 |

## To verify

- ECharts 6: accessibility of `flow`, `treemap` and `calendar` with keyboard, measured before
  their milestone; a type that cannot meet VIS-14 leaves the catalog rather than lower the bar.
