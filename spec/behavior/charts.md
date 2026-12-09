# 14. Charts

The closed catalog of panel types that draw data, what each accepts, which queries each one
needs, and how Ceyx suggests one. How a chart must look and move is 10.6; the pivot table is
chapter 15 and maps chapter 16. It builds on PRI-2 and CON-3.

## CHT-1 Principles

- **CHT-1.1.** The catalog is closed (scope): a type exists only when this chapter names it.
- **CHT-1.2.** A chart draws only what a query answered or one of the four calculations of
  PRI-2. Positions that follow from drawing (one bar on top of another) are not figures: a
  figure shown as a number always comes from a query or from PRI-2.
- **CHT-1.3.** A total is its own query, never the sum of the parts (10.7). This holds for
  every label "total", every percentage of a whole and every "rest".
- **CHT-1.4.** Whole and parts. A type that shows parts of a whole (stacked, pie, treemap,
  waterfall, funnel, flow) is honest only when the parts add up to the whole. Ceyx asks for
  the whole and compares, with exact decimals. When they do not add up (a count of distinct
  customers), the chart is drawn as a comparison of parts, without the whole, and says
  "these values do not add up to the total". When the catalog says how a metric adds (RDM-5.3),
  the editor offers these types dimmed for a metric that does not.
- **CHT-1.5.** Every chart has a table view with the same figures, and is read by a screen
  reader as that table (10.6).
- **CHT-1.6.** Planning is a pure function (8.3): the same panel, view state and catalog
  give the same queries, in the same order.
- **CHT-1.7.** Each type has a reference mockup approved by the maintainer before its
  milestone and image tests in CI against it (10.6).

## CHT-2 The catalog

| Type | Shows | Places | Engine |
|---|---|---|---|
| `kpi` | One figure and its context (10.3) | value; comparison; target; trend by date | Own |
| `bar` | Values by category; grouped, stacked or stacked to 100 %; vertical or horizontal | value (1 to 4); by; split by | Own |
| `line` | Values over an ordered field, usually time | value (1 to 4); by; split by | Own |
| `area` | As line, filled; stacked or to 100 % | value; by; split by | Own |
| `combined` | Bars and a line on one time axis; the only type with a second scale (10.6) | bars; line; by | Own |
| `pie` | Parts of a whole; pie or ring; at most 6 parts | value; by | Own |
| `scatter` | Two metrics per member; a third as size | x; y; size; member; color by | Own |
| `waterfall` | How a start becomes an end through steps | value; steps (a field, or a list of metrics) | Own |
| `bullet` | A figure against a target and ranges | value; target; ranges | Own |
| `slope` | The change of each member between two moments | value; by; two moments | Own |
| `rank_over_time` | The rank of each member over time | value; by; date | Own |
| `heatmap` | A value by two fields, as color | value; rows; columns | ECharts |
| `calendar` | A value per day, as a calendar | value; date | ECharts |
| `treemap` | Parts of a whole in one or two levels | value; levels (1 or 2) | ECharts |
| `funnel` | Stages that narrow | value; stages (a field, or a list of metrics) | ECharts |
| `flow` | Amounts moving from a source to a destination | value; from; to | ECharts |
| `radar` | Up to 8 metrics of a few members, same unit | values; member | ECharts |
| `table` | Rows and columns as given; it is the pivot table without columns area (15) | — | Own |
| `breakdown_tree` | A drill seen as a tree (10.7) | value; levels | Own |

- **CHT-2.1.** Any type with a "by" place can be repeated as **small multiples** by one
  more field: same scales, same order, one small chart per member (10.6).
- **CHT-2.2.** The sparkline is not a type: it is what `line`, `area` and `bar` become at
  the smallest size class (10.2).
- **CHT-2.3.** Not in the catalog, and why: histogram and box plot (they need groups or
  percentiles the model must give; they come when the model offers them), gauge (the bullet
  says the same in less space and with less distortion), 3D of any kind, word cloud
  (size of words cannot be compared).
- **CHT-2.4.** A type moves from ECharts to the own engine only when the own version passes, measured
  in CI, the same image tests against the reference mockup, the speed budgets of 4.6 and the
  accessibility checks of 10.6. A dashboard does not change when a type moves: the definition
  names the type, never the engine.

## CHT-3 What each place accepts

- **CHT-3.1.** A place states the kind (metric, field, date field), how many, and
  conditions. Capabilities list them (CON-12); the editor and the check use that list.
- **CHT-3.2.** Conditions used by the catalog: "same unit" (metrics sharing a scale: bars,
  lines, radar); "few members" (pie 6, colors 8, radar 8); "ordered" (line needs a date, a
  number or a field the model orders); "not negative" (pie, treemap, funnel, area stacked);
  "adds up" (CHT-1.4).
- **CHT-3.3.** A condition that depends on data ("few members", "not negative") is checked
  on the result. When it fails the chart falls back to the type that stays honest (pie to
  bar, treemap to bar, stacked to grouped), says so in the panel, and the check reports it
  to the author. It never draws a shape that lies and never drops data to fit.

## CHT-4 Queries of a chart

| Need | Query |
|---|---|
| The marks | One query: the metrics, the fields of "by" and "split by", their date levels, the filters in scope, the order and the limit |
| The whole (CHT-1.3, CHT-1.4) | The same without the field that divides |
| Comparison (10.8) | The same with the dates moved, as the model's time rules say |
| Target, reference values | The metric named, with the same fields and filters |
| Small multiples | One query with the extra field, not one per member |
| Detail window made by the author | Its own query, asked on rest (10.8) |

- **CHT-4.1.** Queries of one panel that are identical to another panel's are sent once
  (8.3).
- **CHT-4.2.** Too many categories. The author sets how many to show, "top N" by a metric;
  the default is each type's (CHT-6). The query asks only those, with Menura's order and
  limit. What is left out is said as a count ("and 37 more"), asked as its own count; an
  "Other" bar with a value is drawn only when the model gives that group (10.7). Ceyx does
  not compute "Other" by subtracting, because that is wrong for metrics that do not add up.
- **CHT-4.3.** Missing is not zero. A date without a row is a gap in a line and an empty
  place in bars, unless the model says missing means zero. Ceyx never fills.
- **CHT-4.4.** The period in progress. When the last point of a time chart covers a period
  that has not ended at the session's reference time (PRI-12), it is drawn differently
  (dashed line, hatched bar) and named "in progress" in the detail window.
- **CHT-4.5.** The time axis is continuous: points are placed by their date, and the axis
  shows gaps as gaps.
- **CHT-4.6.** Order: time ascending; categories by value descending, or the model's own
  order when the field has one; the author may fix another (10.6).

## CHT-5 Suggesting a chart

From the items chosen and, when needed, how many members a field has (asked once per
session). The first rule that fits wins; the same input always gives the same type (CON-4.2).

| Chosen | Suggested | Also offered |
|---|---|---|
| One metric | `kpi` | — |
| One metric, a date | `line`; `bar` when the level is year or there are at most 6 points | `area`, `calendar` (by day) |
| One metric, one field | `bar`, horizontal, by value | `pie` (at most 6 members), `treemap` |
| One metric, a date, one field | `line` with one color per member up to 8; more: small multiples of the first 12 | `area` stacked, `rank_over_time`, `heatmap` |
| One metric, two fields | `bar` grouped when the second has at most 4 members; else `heatmap` | `bar` stacked, `flow`, `treemap` of two levels |
| Two metrics, same unit, one field | `bar` grouped | `slope`, `radar` |
| Two metrics, different units, a date | `combined` | two `line` charts, one above the other |
| Two or three metrics, one field with many members | `scatter` | `table` |
| A metric and a target | `bullet`; `kpi` when there is no field | — |
| A field the model marks as a place | map (16) | `bar` |
| More than that | `table` or pivot table (15) | — |

- **CHT-5.1.** The suggestion never picks a type whose conditions the data fail (CHT-3.3).
- **CHT-5.2.** The intent's `purpose` (CON-4.1) chooses among the types offered for the same
  items: `share` takes `pie` or `bar` to 100 %, `ranking` takes `bar` by value,
  `relationship` takes `scatter`.

## CHT-6 Limits [Default]

| Type | Shown by default | Most |
|---|---|---|
| `bar` | 12 categories; more scroll inside the panel | 500 |
| `line`, `area` | 8 series; every point of the range | 10 000 points per series, drawn reduced (10.6) |
| `pie` | 6 parts | 6 |
| `scatter` | Every member | 5 000 as vector, 50 000 on canvas |
| `heatmap` | 30 by 30 | 100 by 100 |
| `treemap` | 50 leaves | 500 |
| `flow` | 20 by 20 | 50 by 50 |
| Small multiples | 12 | 48 |

- **CHT-6.1.** The count of members is known before drawing (its own query, PVT-6.2). Over a "most" the
  chart is not drawn with a part of the data: the panel shows its table view, which pages
  through everything, says why (`fallback`, CON-10.1) and offers a filter. The check tells the
  author. Nothing is cut, in silence or otherwise (PRI-1).

## CHT-7 The same in every chart

- Select, cross-filter, drill, notes, detail window, "looking closer": 10.5 to 10.7.
- Scales other than linear (logarithmic) are a choice of the author for `line` and `scatter`,
  only with positive values, and the axis says it. Never chosen by Ceyx.
- Negative values: bars grow from zero to both sides; the zero line is drawn stronger.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Stacked bars of a metric that adds up | Drawn stacked; total label from its own query | CHT-1.3 |
| 2 | Stacked bars of distinct customers | Drawn grouped, with "do not add up to the total" | CHT-1.4 |
| 3 | Pie with a negative value, or 9 members | Falls back to bars and says why | CHT-3.3 |
| 4 | 300 categories, default | 12 shown by value, "and 288 more"; no "Other" bar | CHT-4.2 |
| 5 | A month without rows in a line | A gap | CHT-4.3 |
| 6 | Last month not ended at the reference time | Drawn as "in progress" | CHT-4.4 |
| 7 | Same items chosen twice | Same suggested type, same panel bytes | CHT-5, CON-4.2 |
| 8 | Two panels with the same query | Sent once | CHT-4.1 |
| 9 | Small multiples by a field of 20 members | One query; 12 shown, the rest offered | CHT-2.1, CHT-6 |
| 10 | Scatter of 60 000 members | Shown as its table, with the reason and a filter offered; no point drawn | CHT-6.1 |
| 11 | A type moved from ECharts to the own engine | Image tests equal within tolerance | CHT-2.4 |
| 12 | Waterfall whose steps do not reach the end value | A step "not explained by these steps" with the difference (PRI-2) | CHT-1.4 |
| 13 | Any chart, screen reader | Read as its table | CHT-1.5 |

## To verify

- Menura's rule for moving dates in a comparison ("same period last year" on leap days and
  incomplete periods), before the milestone of comparisons.
- Whether the model marks a field as ordered and as a place (CHT-3.2, CHT-5; RDM-5.9).
- ECharts 6: accessibility of `flow`, `treemap` and `calendar` with keyboard, measured before
  their milestone; a type that cannot meet 10.6 leaves the catalog rather than lower the bar.
