# 10.7 Pivot table and drill

This chapter fixes what the person sees and does. The queries behind it, the limits and their
codes are in chapter 15 (PVT). Selection and cross-filter are 10.9. Where a reader may change
something, TBL-11 names the contract field that keeps it (PRI-24). The review link at the end of
the file is never authority: the authority is the approved reference image (CHT-1.7).

## TBL-1 Pivot table: structure

- **TBL-1.1.** Four areas: rows, columns, values, filters. Any number of fields in rows and in
  columns, within the limits of PVT-4; several metrics, laid across the columns or down the
  rows. It is the panel type `pivot` of the chart catalog (CHT-2).
- **TBL-1.2.** Two forms for the rows: compact (one column, children indented) and by columns
  (one column per level).
- **TBL-1.3.** A node opens and closes; a whole level opens and closes ("open to level N"); the
  same on the columns. Before opening everything Ceyx says how many rows it will bring (the
  count of PVT-6.2). What was open is kept in the view state (TBL-11).
- **TBL-1.4.** The plain table (type `table`) is the same component with no field on columns:
  one engine, one behavior, one set of tests for table and pivot table.
- **TBL-1.5.** With several metrics the author chooses whether the metric is the first or the
  last level of the header.
- **TBL-1.6.** Comparison columns (previous period, same period of the previous year) are asked
  to Accipiter in one of the two ways CHT-4 fixes: a second query with the dates moved by the
  planner, or a context metric of the model that the author picks, which needs the time field in
  the table (Menura CTX-3.1). Ceyx adds only the difference and the percentage difference of
  PRI-2.
- **TBL-1.7.** The author sets the starting form. Where the author allows it, a reader can move
  fields between areas and add a field from a list the author approved; the result is kept in
  the view state (TBL-11). Every move by dragging has a way with single clicks and with the
  keyboard (DSG-5.9; 9.5).
- **TBL-1.8.** Levels of a date. They are day, ISO week, month, quarter and year (Menura
  QRY-4.1); fiscal periods are not offered until the model has them (RDM-5.13). A query takes one
  level per date field, so a table with Year above Month asks the month level: the header "year"
  is the year of each month, a label and not a value asked, and the subtotal of a year is its
  own query at the year level (TBL-2.1). The same holds for Quarter above Month and for Day
  under any of them. Week is never placed under another level of the same field, because an ISO
  week can belong to two months or two years.

## TBL-2 Totals

- **TBL-2.1.** Every subtotal and every total is its own query; Ceyx never adds the cells on
  screen (PRI-2). So totals are right for metrics that cannot be added: distinct counts, ratios,
  averages.
- **TBL-2.2.** Subtotals per level, above or below their children; grand totals of rows and of
  columns. The author shows or hides each.
- **TBL-2.3.** A total is the total of what the filters define, not of the rows in view. When a
  limit ("top N") hides members, the total says "of all, not only of the rows shown". An "Other"
  row that carries the rest, so that the rows in view and the total agree, exists only when the
  model computes that remainder; it is a need (RDM-5.7), not something Ceyx makes.
- **TBL-2.4.** A total that Accipiter cannot give for a metric is left empty with the reason; it
  is never replaced by a sum.

## TBL-3 Size

- **TBL-3.1.** The table is never cut (PRI-1). Rows and columns are drawn only while in view and
  loaded in blocks as the person scrolls, in both directions, within the budgets of PRF-1.
- **TBL-3.2.** The number of rows and of columns is asked first (PVT-2), so the scroll bar is
  true from the start.
- **TBL-3.3.** Cells on their way are skeleton cells; the table never jumps and never shows a
  blank area.
- **TBL-3.4.** A block that fails shows its error in place, with "Retry"; the rest of the table
  stays.
- **TBL-3.5.** Above the limit of columns of PVT-4 Ceyx says so before asking and proposes a way
  out (fewer levels on columns, a filter, an export).
- **TBL-3.6.** Row height is the `row` value of the density (DSG-5.10), as a minimum (DSG-4.7).
  A name longer than its cell uses two lines in the comfortable density and one in the compact
  one, then is cut, with the full name given as DSG-6.1 says.
- **TBL-3.7.** All the blocks of a table come from the same Accipiter session, so the table is
  of one moment however long the person scrolls. With live tables this cannot hold, and the
  table says "includes live data" (DSH-7.10).
- **TBL-3.8.** Memory has the ceiling PRF-3 fixes: blocks far from view are released and asked
  again when needed, so a phone can scroll a table of any length without failing. The block
  that holds the cell with the focus is never released (TBL-6.9).
- **TBL-3.9.** The speed target is a test: a scripted scroll over the reference table of PRF-2
  must hold the frame rate of PRF-1 in CI (PRF-7).

## TBL-4 Freeze, order, columns

- **TBL-4.1.** Row headers and column headers are frozen always. The person can also freeze any
  column, to the left or to the right, and the row of grand total. A frozen area never covers
  the cell with the focus (DSG-5.7).
- **TBL-4.2.** Where the children of a parent are more than the view holds, the row of the parent
  stays in view under the header, so the person always knows which parent the rows belong to.
- **TBL-4.3.** Order by several columns, in sequence (first by one, ties by the next, PVT-3.3).
- **TBL-4.4.** Pin rows to compare: any rows can be pinned under the header and stay in view
  while the rest scrolls. A pinned row keeps its path, and one action returns it to its place.
- **TBL-4.5.** Swap rows and columns in one action.
- **TBL-4.6.** A header of the rows has its own search and "keep only" / "exclude" for the
  members chosen.
- **TBL-4.7.** The columns under one header close into its subtotal and open again.
- **TBL-4.8.** Order by any column that Accipiter delivered, including one exact column of a
  nested header (for example the sales of one quarter), by name, or by the order of the model.
  Children stay under their parent. Order is done by Accipiter, never on the rows already
  loaded. So a column calculated in Ceyx (TBL-5.7) cannot be a key of order or of "top N", and
  its header says why; order by a variance or a share is offered only when the model gives it as
  a metric. Order by name is Menura's order of text, by Unicode code point (Menura QRY-4.5): the
  same for every reader, not the order of a language.
- **TBL-4.9.** "Top N" per level: the first N members of each parent by a metric Accipiter
  delivers (PVT-3.4). The rest is told as TBL-2.3 says.
- **TBL-4.10.** Columns: width by dragging or by the "Width…" action (TBL-6.10), fit to content
  by double click or by the same action, reorder of metrics, hide. Widths set by the author
  belong to the dashboard; those of a reader to the view state (TBL-11).
- **TBL-4.11.** Rows without data are hidden by default; the author can show every member.

## TBL-5 Cells

- **TBL-5.1.** The format of a number is decided as DSG-4.5 says, per metric. "No value" is an
  empty cell or a dash, the author chooses; never a zero.
- **TBL-5.2.** Format by value: bar in the cell, color scale, icons of state, rules with limits
  the author types or against another value of the row (`format_rules`, CON-3). The number is
  always shown beside it. The scale is per column and per level: subtotals and totals never
  enter the scale of the detail. A rule is evaluated on the exact value, and the number shown is
  never rounded across a limit of its own rules: it keeps the decimals needed to stay on its
  side (99.96 %, not 100 %). Text over a color scale uses the text color DSG-3.9 gives for that
  step.
- **TBL-5.3.** A trend chart in a cell is its own query, sent in the same call as its block.
- **TBL-5.4.** Numbers align to the right on the decimal point, text to the left, and each
  header aligns with its data. The unit is said once in the header. A metric can be shown in
  thousands or millions (DSG-4.5); the receipt and the exports keep the exact value.
- **TBL-5.5.** Reading aid: the row and the column under the pointer or the focus take the
  `surface-dimmed` value of DSG-6.2.
- **TBL-5.6.** "What changed" marks the cells that changed (chapter 25). A note of the author
  can be tied to a cell (a member of the rows and one of the columns) and follows it (VIS-7.7).
- **TBL-5.7.** Calculations in cells, only those of PRI-2, each marked "calculated in Ceyx" and
  listed in the receipt (RCT-3.3), computed by the server with the exact division of CON-10.6:
  the difference and the percentage difference against the previous column; the percentage of
  the cell over the row total, the column total, the parent or the grand total, where the total
  is its own query (TBL-2.1); and the rank of TBL-5.10. When the catalog does not say that the
  metric adds up, the header of a percentage of a total says "share of total; shares do not add
  to 100 %". No percentage of a total is offered for a metric whose unit is itself a percentage
  or a ratio. They are offered within the bound of rows CON-10 sets for calculated values.
- **TBL-5.8.** Variance in the cell: a difference or a percentage difference (against the
  previous period, the previous year or a target) can be drawn as a bar from a common zero line,
  positive to one side and negative to the other, with the number beside it. The author says
  whether "more" is good or bad for the metric; the state colors (DSG-2.3) follow that, always
  with the sign.
- **TBL-5.9.** Waiting for the model (RDM-5.7, RDM-5.37): running total, moving average, groups of members
  made by hand, rows defined by a formula (statements such as a profit and loss), irregular
  hierarchies. None is offered.
- **TBL-5.10.** Rank. Ceyx ranks only over a complete set that the server holds: all the
  members of one query, with no limit ("top N") and at most 10 000 rows (the bound of calculated
  values, CON-10). Otherwise rank is not offered and its header says "Rank needs the whole list"
  (the model's rank waits, RDM-5.7). Ties and order are those of PVT-5.5: equal values share a
  rank and the next rank is skipped (1, 2, 2, 4); "no value" has no rank; rank 1 is the largest
  value unless the author set "smallest first". "Within the parent" ranks the children of each
  parent apart.

## TBL-6 Working with the table

- **TBL-6.1.** Selection as in a spreadsheet: a cell, a range, several ranges, a whole row or
  column. A range is also made by a click and then Shift and a click (DSG-5.9).
- **TBL-6.2.** Copy takes the selection with or without headers and puts on the clipboard the
  two forms of DSG-4.6, so that it pastes into a spreadsheet as numbers.
- **TBL-6.3.** Ceyx shows how many cells are selected. It does not show their sum or average
  (PRI-2).
- **TBL-6.4.** Menu of a cell: filter by, exclude, drill, order, "What changed", receipt of that
  number. It opens with Enter and with Shift+F10 (TBL-6.10).
- **TBL-6.5.** Cells and headers are sources of cross-filter (SEL-1.1); totals are not (SEL-1.8).
- **TBL-6.6.** Search inside the table finds members by name, also in parts not loaded yet: it
  is asked to Accipiter, and it matches as CNV-4 says.
- **TBL-6.7.** Every action on the table (open, order, freeze, width, move a field) is one step
  of undo.
- **TBL-6.8.** The table is used whole with the keyboard: the keys are TBL-6.10, what a screen
  reader is told is TBL-6.9, and for each cell it reads the row path, the column path and the
  value.
- **TBL-6.9.** Grid semantics. The table is exposed as a tree grid with the true size:
  `aria-rowcount` and `aria-colcount` from the counts of TBL-3.2; `aria-rowindex` and
  `aria-colindex` on every cell; `aria-level`, `aria-expanded`, `aria-setsize` and
  `aria-posinset` on rows; `aria-sort` on headers; `aria-busy` on skeleton cells. The cell with
  the focus is never released by TBL-3.8; when a block arrives the focus stays on the same cell
  of the data, not on the same place of the screen.
- **TBL-6.10.** Keys. The table is one tab stop. Arrows move by one cell; Home and End go to the
  ends of the row; Page Up and Page Down move by one view; with Ctrl, to the edges of the table.
  Shift with an arrow extends a range; Ctrl+Space selects the column and Shift+Space the row.
  Enter opens the menu of the cell, and so does Shift+F10 (NAV-10.1). Enter on a header orders
  by it, and Shift+Enter adds it as a further key. Alt+Down opens a node and Alt+Up closes it,
  the same keys as drill (TBL-9.10, TBL-10.2). The menu of a header offers "Width…" (a number,
  narrower, wider, fit to content), freeze, hide, pin, and move left or right. Escape closes the
  innermost open layer only (NAV-10.2).
- **TBL-6.11.** A flat reading mode is offered in the menu of the panel, for screen readers that
  do not support tree grids: one header row, the row path as the first columns, the same cells
  and the same blocks.

## TBL-7 Export and print

- **TBL-7.1.** Excel keeps the structure: nested headers, row outlines that open and close, frozen
  panes, number formats, format by value. Totals are written as values with a note of their
  origin, not as formulas, because they are not sums.
- **TBL-7.2.** CSV and Parquet are flat, with one column per level.
- **TBL-7.3.** Always complete, or refused with the limit and the ways out of chapter 18 (EXP);
  never a first part. The receipt goes with it (EXP-5).
- **TBL-7.4.** Print follows LAY-2: the headers repeat on every page, no row is cut between two
  pages, and a table over the limit of rows of LAY-2 is not printed in part.

## TBL-8 Pivot table on a phone

"Phone" has the meaning of LAY-1.11.

- **TBL-8.1.** The first column stays frozen while the person scrolls sideways.
- **TBL-8.2.** A touch on a cell opens a sheet with the full path of its row and column, the
  exact value and the actions.
- **TBL-8.3.** "Cards" view: each row as a card with its values one under another.

## TBL-9 Drill: how it looks and moves

The base rules of drill are TBL-10.

- **TBL-9.1.** **Three ways to go down.** In place (the chart or the node shows the next level);
  beside (the next level opens in a side panel and the original stays in view with the chosen
  mark emphasized); to a detail tab or another dashboard (NAV-3). The targets are held by the
  dashboard, in `interactions`, never by the panel (CON-3.5).
- **TBL-9.2.** **The path.** A row of buttons shows the levels passed. A button goes up to its
  level; its menu changes to a sibling member without going up and down again.
- **TBL-9.3.** **Break down by.** Besides the path the author defined, the person can choose the
  next field at the moment of drilling, from the fields the author approved (`drill`, CON-3). The
  path built this way is shown, kept in the address and can be saved in a personal view
  (TBL-11).
- **TBL-9.4.** **Linked panels.** The author can link panels that share a hierarchy
  (`interactions`, CON-2.3): drilling in one moves the others.
- **TBL-9.5.** **Motion.** The chosen mark opens into its parts; going up, the parts join again
  into the mark, in at most two transform durations of DSG-7.1. The member keeps its color
  (TBL-10.7). With reduced motion the change follows DSG-7.3.
- **TBL-9.6.** **Context is kept.** Order, "top N", the form of the chart and the scale mode are
  kept per level (TBL-11); coming back to a level already seen asks nothing again (TBL-10.6).
- **TBL-9.7.** **Before going down.** Ceyx knows how many members the level has (TBL-10.5);
  above the limit for the type of chart (CHT-6) it says so and offers the table view.
- **TBL-9.8.** **Phone.** A touch shows a bar of actions at the bottom: Drill down, Break down
  by, Filter, Receipt. The path scrolls sideways. A double tap never drills.
- **TBL-9.9.** **Where it shows.** Chips (DSH-4.6), the address (NAV-8), undo, export of the
  level in view, the receipt.
- **TBL-9.10.** **Pivot table.** Opening a node is drilling in place; the columns drill the
  same way.
- **TBL-9.11.** **Knowing before going.** A mark that can go down shows it on pointer over and
  on focus, with an arrow and no count. The count is asked only when the menu of actions or the
  fixed detail window opens, once per mark and opening of the dashboard; the action then reads
  "Drill down · City: 14" (ENG-3.17). At the last level the action is not offered; a detail tab
  or another dashboard is, when the author defined one.
- **TBL-9.12.** **Several at once.** With several marks chosen, drilling shows the next level of
  all of them together, grouped by their parent.
- **TBL-9.13.** **Compare with a sibling.** From a level, "compare with…" puts a sibling beside
  it (North beside South) as small multiples with one shared scale (VIS-2.10).
- **TBL-9.14.** **Time.** Drilling on time keeps one continuous axis and uses the levels of
  TBL-1.8, in the order year, quarter, month, day (TBL-10.3).
- **TBL-9.15.** **Failure.** When the next level cannot be brought, the chart stays at its level
  and says why; a drill is never left half done (PVT-6.7). A level with no data says so.
- **TBL-9.16.** **For the author.** A path a reader built with "break down by" can be kept by an
  author as the path of the panel; a level opened beside can be added to the dashboard as a new
  panel (DSH-10.5).
- **TBL-9.17.** **Breakdown tree.** The same drill, seen as a tree that grows to the side: the
  total, then its members at the first level, then the members of the one chosen, and so on,
  with every level passed in view at once.
- **TBL-9.18.** In the breakdown tree each node shows its value and a bar on the scale of its
  own level, and each level is its own query (TBL-10.4, PVT-6.5).
- **TBL-9.19.** In the breakdown tree, choosing another member of a level changes the branches
  after it. The field of each next level is the author's path or "break down by" (TBL-9.3).
- **TBL-9.20.** The breakdown tree is a way to show any panel with levels, and also a type of
  panel the author can place (CHT-2).
- **TBL-9.21.** On a phone the levels of the breakdown tree are stacked, the last one open.

## TBL-10 Drill: base rules

- **TBL-10.1.** Kinds: down on one member, up, open a whole level, and to a detail tab or
  another dashboard. Every chart with a "by" place, region maps and the pivot table can drill.
- **TBL-10.2.** One click selects (SEL-1.2). With a pointer, a double click (two clicks on the
  same mark within the 300 ms of SEL-1.6) or the arrow of TBL-9.11 drills down. With the
  keyboard, Alt+Down drills down and Alt+Up drills up; Enter opens the actions of the mark,
  which include "Drill down" (NAV-10.1). Escape never drills: it only closes the innermost open
  layer (NAV-10.2). The browser's back undoes a step of drill (NAV-8.2). On touch, drill is only
  through the bar of actions (TBL-9.8). The author may make one click drill on a panel that
  does not send a cross-filter.
- **TBL-10.3.** Levels. A date uses only the levels of TBL-1.8. For other fields the path is the
  author's, or the reader's "break down by" (TBL-9.3), always among fields the catalog says can
  be combined.
- **TBL-10.4.** Every level is its own query with its own receipt; its totals are their own
  queries. Ceyx never splits or adds figures to make a level.
- **TBL-10.5.** The number of members of the next level is its own query (PVT-6.2), asked when
  TBL-9.11 says and before the level is drawn; above the limit of the panel's type (CHT-6) Ceyx
  says so and offers the table view.
- **TBL-10.6.** Levels already seen stay in the memory of the browser tab while DSH-6.12 allows;
  going up then asks nothing again, since the session fixes the moment of the data.
- **TBL-10.7.** A member keeps its color at every level and in every panel of the dashboard
  (VIS-4.1).
- **TBL-10.8.** The author may make a drill filter the whole dashboard: the member chosen
  becomes a selection (SEL-2) for the other panels.
- **TBL-10.9.** Drill to another dashboard: the target receives the filters and the path whose
  fields it has, matched by the model's stable identifier, or by name while the model has none
  (CON-3.2, DSH-3.6). The action is absent when the person may not see the target (PRI-8). On a
  public link a drill stays on the author's path inside the pinned dashboard: no "break down
  by" and no other dashboard (CON-8.8, DSH-10.6).
- **TBL-10.10.** The path and the level are chips (DSH-4.6), travel in the address and in
  personal views (`drill`, CON-8.2), and each step is one step of undo. An export exports the
  level in view, with its receipt.
- **TBL-10.11.** The path is a row of buttons, each named with its level and member; a change of
  level is announced once (DSH-6.10); with reduced motion the change follows DSG-7.3.
- **TBL-10.12.** Waiting: the list of rows one by one, when the model offers row listings
  (RDM-5.5); a proposal of which field explains a change most (Nucifraga, 6.7). Neither is
  offered.

## TBL-11 Where a reader's change is kept

- **TBL-11.1.** Every change a reader makes to a table or to a drill is either kept in the view
  state (CON-8.2), and so in the address and in personal views, under the field this table
  names, or it is not kept. What the author allows is a field of the panel (CON-3). There is no
  third place (CON-8.3, PRI-24).

| Change of the reader | Rule | Author's field (CON-3) | Kept in (CON-8.2) |
|---|---|---|---|
| Nodes and levels open, rows and columns | TBL-1.3, TBL-4.7 | — | `panels`: `expanded` |
| Fields moved between areas; a field added | TBL-1.7 | `reader_may` (CON-3.22) | `panels`: `areas` |
| Form of the rows (compact, by columns) | TBL-1.2 | `row_form` (the start, CON-38.7) | `panels`: `row_form` |
| Order, one or several keys | TBL-4.3, TBL-4.8 | `order` (the start) | `panels`: `order` |
| Rows and columns swapped | TBL-4.5 | — | `panels`: `swapped` |
| Frozen columns and total row | TBL-4.1 | `frozen` (the start, CON-38.7) | `panels`: `frozen` |
| Pinned rows | TBL-4.4 | — | `panels`: `pinned` |
| Keep only, exclude, hidden columns | TBL-4.6, TBL-4.10 | — | `panels`: `hidden` |
| Column widths, order of metrics | TBL-4.10 | `column_widths`, `metric_order` (CON-38.7) | `panels`: `column_widths`, `metric_order` |
| "Top N" per level | TBL-4.9 | `limit` (the start) | `panels`: `limit` |
| Drill path, with "break down by" | TBL-9.3, TBL-10.10 | `drill`: path, approved fields | `drill`: the steps |
| How a drill is open (in place, beside, tree) | TBL-9.1, TBL-9.17 | `drill`: `opens` | `drill`: `open` |
| Order, "top N", form and scale per level | TBL-9.6 | — | `drill`: per step |
| Compare with a sibling | TBL-9.13 | — | `drill`: `compare_with` |
| Flat reading mode; "Cards" view; selection of cells for copy | TBL-6.11, TBL-8.3, TBL-6.1 | — | Not kept |

## Errors

This chapter defines no error code of its own. Its rules name these failures, whose codes are
defined in the file shown.

| Failure | Code | Class | Defined in | Rule |
|---|---|---|---|---|
| More columns than the limit | `CYX_PVT_TOO_MANY_COLUMNS` | `limit` | 15 | TBL-3.5 |
| An export over a limit | `CYX_EXP_TOO_LARGE` | `limit` | 18 | TBL-7.3 |
| A view state that orders or limits by a column calculated in Ceyx, or asks a rank over an incomplete set | `CYX_VIEW_NOT_ALLOWED` | `not_allowed` | 11.4 | TBL-4.8, TBL-5.10 |
| A drill outside the author's path on a public link | `CYX_VIEW_NOT_ALLOWED` | `not_allowed` | 11.4 | TBL-10.9 |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Rows Year above Month, two years of data | One query at the month level; 24 month rows under two year labels; each year subtotal from its own query at the year level | TBL-1.8 |
| 2 | An author places Week under Month | Refused by the check; not offered in the editor | TBL-1.8 |
| 3 | "Top 5" customers per region, model without a remainder | Five rows per region, no "Other" row; total marked "of all, not only of the rows shown" | TBL-2.3, TBL-4.9 |
| 4 | Order by a "difference against previous column" column | Not offered; the header says why; a state that sets it is refused | TBL-4.8 |
| 5 | Order by name with "Zamora", "avila", "Ávila" | That order, in every language | TBL-4.8 |
| 6 | A value of 99.96 % with a rule "below 100 %" and a format of no decimals | Shown "99.96 %" with the "below" state | TBL-5.2 |
| 7 | Share of total for a distinct count | Header "share of total; shares do not add to 100 %" | TBL-5.7 |
| 8 | Share of total for a metric whose unit is % | Not offered | TBL-5.7 |
| 9 | Rank over values 50, 40, 40, 10 and one "no value" | 1, 2, 2, 4; no rank for "no value" | TBL-5.10 |
| 10 | Rank asked on a table under "top 10", or of 10 001 rows | Not offered; the header says "Rank needs the whole list" | TBL-5.10 |
| 11 | Copy of a cell shown as "−1,2 M" | Clipboard holds the two forms of DSG-4.6; the plain one is the exact value | TBL-6.2 |
| 12 | A table of 2 000 000 rows read by the accessibility tree | `aria-rowcount` 2 000 000 plus header rows; every drawn cell has its indexes | TBL-6.9 |
| 13 | Focus on a cell; scroll 10 000 rows away and back | The block of that cell was not released; the focus is on the same cell | TBL-3.8, TBL-6.9 |
| 14 | Keys: Shift+Right, Ctrl+Space, Enter on a cell, Enter on a header, Alt+Down on a node, Escape with a menu open | Range, column selected, menu, order, node open, menu closed and nothing else | TBL-6.10 |
| 15 | "Width…" set to a number with the keyboard | Same view state as the same width by dragging | TBL-4.10, TBL-11.1 |
| 16 | Flat reading mode on a table with three row levels | One header row; three leading columns with the path; same values | TBL-6.11 |
| 17 | Pointer over 20 marks that can drill, one after another | Arrow shown on each; no count query | TBL-9.11 |
| 18 | The menu of one of them opens twice | One count query; "Drill down · City: 14" both times | TBL-9.11 |
| 19 | Double click on a bar; Alt+Down on a bar; Enter on a bar; Escape after a drill | Drill; drill; actions open; nothing goes up | TBL-10.2 |
| 20 | Double tap on a bar on a phone | No drill; the bar of actions offers "Drill down" | TBL-9.8, TBL-10.2 |
| 21 | Public link: a drill on the author's path; a state with "break down by" | Applied; refused with `CYX_VIEW_NOT_ALLOWED` | TBL-10.9 |
| 22 | A reader freezes a column, pins a row and reloads the address | Both restored from `panels` | TBL-11.1 |
| 23 | Scripted scroll over the reference table | Frame rate of PRF-1 held | TBL-3.9 |
| 24 | A session with live tables | The table says "includes live data" | TBL-3.7 |

Review link (never authority): https://claude.ai/artifact/EVGiEa7PiEzgRAyyr7skNP
