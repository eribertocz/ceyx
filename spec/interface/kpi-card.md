# 10.3 KPI card

The panel that shows one figure and its context: comparisons, target, trend and status. In the
contract it is the type `kpi` (CON-3.21, CHT-2.5). Only the value is required; the author turns
every other part on or off.

## KPI-1 Rules

- **KPI-1.1.** Every figure of a card is its own Accipiter query, all asked in one call
  (`ceyx.panel_request`, CON-9) and sent within the person's limits (CON-9.3). Ceyx computes
  only what PRI-2 allows, marked "calculated in Ceyx" with its formula.
- **KPI-1.2.** Like with like. A period is "in progress" as CHT-4.4 says: by the `data_as_of` of
  the receipt, not by "today". Ceyx never cuts the other period itself. A comparison of a period
  in progress shows a difference or a percentage only when the author named a to-date context
  metric of the model for it (`context_metric`, CON-3.20; CHT-4.8); its label then states the
  two ranges as the receipts give them (for example "1–8 Dec against 1–8 Nov"). Without one,
  the card shows both values with the mark "in progress" and no difference or percentage.
  The percentage of a target whose period is in progress carries the same mark and the range.
- **KPI-1.3.** No base value, or a base of zero: "no basis for comparison"; never an infinite or
  zero percentage. A negative base: only the difference in value, with the reason. The
  arithmetic is that of 9.3 (CON-10). One that does not fit (`overflow`) is "—" with its reason.
- **KPI-1.4.** A metric whose unit, as the catalog gives it, is a percentage shows its change as a
  difference in percentage points ("pp"), never as a percentage of a percentage.
- **KPI-1.5.** Units of what is compared. A target or a compared metric whose unit or currency
  differs from the value's is refused by the check (`CYX_CHECK_TARGET_UNIT`, blocks publishing).
  Every constant the author types (a target, a threshold of the status, a reference) carries
  the unit and currency of the metric it was typed against (CON-3.10); when the catalog's unit
  for that metric differs, the constant is not drawn, the card says "reference in another
  unit", and the check blocks publishing.
- **KPI-1.6.** A figure that does not fit steps down through the type sizes 40, 28 and 18
  (DSG-4.2), then uses the short form of DSG-4.5; a number is never cut with an ellipsis, and
  the exact value stays reachable (KPI-1.22). When the author chose no short form it is the largest that the value
  reaches once rounded, with at most one decimal, or those KPI-1.21 needs.
- **KPI-1.7.** "No value" is never drawn as zero: the card shows "—" and the text "no value".
- **KPI-1.8.** A period in progress at the end of a trend is drawn dashed (CHT-4.4, VIS-5.5).
- **KPI-1.9.** A figure changes to its new value at once, with a cross-fade of `duration.open`
  (DSG-5.10) at most; no intermediate number is ever shown.
- **KPI-1.10.** Comparison labels come from a fixed vocabulary of the text catalog (ENG-3.17),
  never from the author: "vs previous period", "vs same period last year", "vs target", "vs
  <name of the metric>", each followed by the range compared when it has dates.
- **KPI-1.11.** In a row of cards, values, titles and trends align across cards. In a KPI grid
  and in a card repeated per member the author chooses a shared or an own scale for the trends
  (`trend_scale`, CON-3.21); only cards of one unit share theirs. By default the members of one metric
  share it, so that they compare, and different metrics have their own: a margin and a rate of returns,
  both in "%", would be two flat lines.
- **KPI-1.12.** When the parts do not fit the card without overlap, optional parts hide, one at a
  time, in this default order (first to go first): author note; mini ranking; secondary values;
  description; marks of minimum, maximum and last; the text of the status (its icon stays);
  third comparison; second comparison; trend; icon; target bar; first comparison; title. The
  author may change the order. The value never hides. In the size class `very_small` (LAY-1.12)
  the card shows the value and, when it fits, the title; a hidden title is still the accessible
  name. A hidden part stays in the sentence of KPI-1.14, in the table view and in the receipt.
- **KPI-1.13.** Variants: a single card; a KPI grid (several metrics in `value`); a card repeated
  per member (`repeat_by`), by the rules of small multiples (CHT-2.1).
- **KPI-1.14.** A screen reader reads the card as one sentence, built from the text catalog
  (ENG-3.17) in this fixed order, each part only when the card has it: "<title>: <value>
  <unit>." "<difference or percentage, read with 'up' or 'down'> <comparison label>." (one per
  comparison) "<percentage> of target <target value>." "Status: <status text>." "Trend over <n>
  <periods>: from <first value> to <last value>; lowest <value>, highest <value>." "Data as of
  <instant>." Every figure in it is one shown on the card with its receipt; the sentence never
  states a judgement, a cause or an average. The author's description, when present, is read
  after the first of them. What the card shows and has no part here (a mark, a reason, a secondary value, the
  ranking, the note) is read as its own text after the sentence, never twice.
- **KPI-1.15.** The editor shows how many queries the card costs, counted by KPI-1.25.
- **KPI-1.16.** A card reacts to cross-filter like any panel (SEL-2). A card repeated per member
  is a source of cross-filter on that field; a single card is not a source.
- **KPI-1.17.** A click or Enter on the card opens the action the author chose: drill (TBL-10),
  open a tab or another dashboard (CON-2.18), or show as a table; with none chosen, it opens
  the menu of the card. A click never copies (KPI-1.22).
- **KPI-1.18.** The card has the eight states of DSH-6.11 and no other. When some of its figures
  answered and others did not, it is "Partial": each figure that answered is shown, and in
  place of each missing one what happened and "Retry".
- **KPI-1.19.** "What changed" (CHG-1) and export (EXP-2) apply to a card; the table view lists
  every figure of the card, one per row, with its label, its range of dates and its receipt.
- **KPI-1.20.** Ranges of dates. The value, the comparisons, the target, the secondary values
  and the mini ranking follow the date filter that reaches the card (DSH-2). The trend has its
  own range: the author's number of periods (2 to 60; 12 when not set) at the trend's date
  level, ending with the period that holds the end of that date filter or, with no date filter
  in force, the session's reference time (PRI-12). The planner in the server resolves it; the
  card states it under the sparkline ("last 12 months") and its header does not repeat it.
- **KPI-1.21.** Rounding never crosses a threshold. The rules of the status (`format_rules`,
  CON-3.9) are evaluated on the exact value. A displayed number is never rounded across a bound
  of its own rules or across 100 % of a target: it shows the decimals needed to stay on its side
  (99.96 % of target is shown "99.96 %", not "100 %").
- **KPI-1.22.** The exact value is shown when the pointer or the focus is on the figure
  (DSG-6.1). "Copy value" is an action of the menu of the value, never the click; it puts the
  two forms of DSG-4.6 on the clipboard.
- **KPI-1.23.** The title is the name the catalog gives the metric, or the author's. The
  description is the one the catalog gives the metric (`description` of `accipiter.catalog`),
  or the author's when the author wrote one.
- **KPI-1.24.** Comparisons, at most three (`comparisons`, CON-3.20): against the previous
  period or the same period of the previous year, by the mechanism of CHT-4.8; against a target
  (CHT-4.9); against another metric, asked over the same filters. Each shows what the author
  chose among the compared value, the difference, the percentage difference and the percentage
  of one over the other (PRI-2). The direction (`up_is_good`, `down_is_good`, `neutral`) sets
  the state color of the change, always with its sign and an arrow icon (DSG-2.6).
- **KPI-1.25.** Queries of a card: one for the value; one per comparison (none more for a
  comparison that uses a context metric, which travels in the value's query); one for a target
  that is a metric; one for the trend; one per secondary value; one for the mini ranking, which in a card repeated per
  member is that of all the members, the same on each card.
  Identical queries are sent once (CHT-4.1).
- **KPI-1.26.** Forecast and anomalies in the trend are not offered until the model gives them
  (RDM-5).

## KPI-2 Parts

- **KPI-2.1.** A card has these parts and no other. Only the value is required:

| Part | Content | Rule |
|---|---|---|
| Value (required) | The figure, formatted by DSG-4.5, with its unit: a currency by its code, small, where `formats` puts it; a percentage as `formats` writes it; any other after the value | KPI-1.6, KPI-1.7, KPI-1.22 |
| Title, icon, description | Name and description of the metric, or the author's | KPI-1.23 |
| Comparisons (up to 3) | Previous period, same period of the previous year, a target, another metric | KPI-1.2 to KPI-1.5, KPI-1.24 |
| Target | A progress bar and the percentage of the target; the target is a metric of the model or a constant of the author, marked "author's reference" | KPI-1.5, KPI-1.21 |
| Trend | A sparkline (line, area or bars) with marks for minimum, maximum and last | KPI-1.8, KPI-1.20 |
| Status by thresholds | Ranges the author sets on the value, on the percentage of the target or on the change; shown with an icon and a text, the author's or the word of the status, never by color alone; a range on the change reads the one of KPI-1.4 or the percentage, and the difference when there is none | KPI-1.21 |
| Secondary values (up to 3) | Other metrics over the same filters | KPI-1.25 |
| Mini ranking | The first 3 members of one field by the value, asked with order and limit | KPI-1.25 |
| Author note | A text of the author (`notes`, CON-3) | — |
| "Data as of" and receipt | Always reachable from the menu of the card; the author chooses whether they show on the card | DSH-8 |

## Errors

This chapter defines no code of its own. Its failures use codes defined where their rule
lives: `CYX_CHECK_TARGET_UNIT` and `CYX_CHECK_CONSTANT_UNIT` (KPI-1.5; quality rules of the
check, CON-36.1, CON-3.10); `CYX_CON_LIMIT` for a fourth comparison (CON-3.20); the codes of a
query that failed, shown per figure (KPI-1.18, ERR-3).

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Card with value, two comparisons by moved dates, a metric target, a trend | 5 queries in one call; each figure has its receipt | KPI-1.1, KPI-1.25 |
| 2 | Filter "this month", "Data as of" 8 Dec, comparison with the previous period, no context metric | Both values, "in progress", no difference, no percentage | KPI-1.2 |
| 3 | The same with a to-date context metric named by the author | Difference and percentage; label "1–8 Dec against 1–8 Nov" from the receipts | KPI-1.2 |
| 4 | "Today" 9 Dec, "Data as of" 28 Nov, filter "previous month" | November is "in progress" | KPI-1.2 |
| 5 | Base 0; base absent; base −50 and value 20 | "No basis for comparison" twice; difference +70 only, with the reason | KPI-1.3 |
| 6 | Metric in %, 12.5 against 10.0 | "+2.5 pp" | KPI-1.4 |
| 7 | Value in EUR, target metric in USD | `CYX_CHECK_TARGET_UNIT`; publishing blocked | KPI-1.5 |
| 8 | Constant target typed against EUR; the catalog later says USD | Not drawn; "reference in another unit"; `CYX_CHECK_CONSTANT_UNIT` blocks publishing | KPI-1.5 |
| 9 | 1 234 567 890.12 in a card 3 columns wide | Smaller type, then the short form; never "1 234 5…" | KPI-1.6 |
| 10 | The value query returns no row | "—" and "no value"; not 0 | KPI-1.7 |
| 11 | A card that shrinks from `medium` to `very_small` | Parts leave in the order of KPI-1.12; the value stays | KPI-1.12 |
| 12 | Screen reader on a card with one comparison and a target | The sentence of KPI-1.14, in the interface language, with the figures on the card | KPI-1.14 |
| 13 | Dashboard filtered to "this month", trend by month not set by the author | Value of this month; sparkline of the 12 months ending this month, with "last 12 months" | KPI-1.20 |
| 14 | 99.96 % of target, status "below target" under 100 %, format with no decimals | "99.96 %" and "below target" | KPI-1.21 |
| 15 | Value 0.4999 with a status bound at 0.5, format with two decimals | Shown "0.4999", not "0.50" | KPI-1.21 |
| 16 | Click on the value; menu of the value, "Copy value" | The author's action or the menu, nothing copied; clipboard with the two forms of DSG-4.6 | KPI-1.17, KPI-1.22 |
| 17 | The trend query fails, the others answer | "Partial": figures shown, the trend replaced by the reason and "Retry" | KPI-1.18 |
| 18 | A card with the description absent in the catalog and none by the author | No description shown | KPI-1.23 |
| 19 | A card with four comparisons | Rejected by the contract (`CYX_CON_LIMIT`, CON-3.20) | KPI-1.24 |
| 20 | A card repeated per region; click on "North" | Selection Region = North for the other panels | KPI-1.16 |
| 21 | A target for December; "Data as of" 8 Dec | "40 % of target", with "in progress, 1–8 Dec" | KPI-1.2 |
