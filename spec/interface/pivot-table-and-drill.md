# 10.7 Pivot table and drill

This section fixes what the person sees and does. The queries behind it, the limits and the
cases are in chapter 15. Selection and cross-filter are 10.9.

## TBL-1 Pivot table: structure

- **TBL-1.1.** Four areas: rows, columns, values, filters. Any number of fields in rows and in columns;
  several metrics, laid across the columns or down the rows.
- **TBL-1.2.** Two forms for the rows: compact (one column, children indented) and by columns (one column
  per level).
- **TBL-1.3.** A node opens and closes; a whole level opens and closes ("open to level N"); the same on the
  columns. Opening everything first says how many rows it will bring. What was open is
  remembered in the personal view.
- **TBL-1.4.** The plain table is the same component with no field on columns: one engine, one behavior, one
  set of tests for table and pivot table.
- **TBL-1.5.** With several metrics the author chooses whether the metric is the first or the last level of
  the header.
- **TBL-1.6.** Comparison columns (previous period, same period of the previous year) come from the model's
  own comparisons (Menura CTX), asked from the query service; Ceyx adds only the difference and
  the percentage difference of PRI-2.
- **TBL-1.7.** The author sets the starting form. Where the author allows it, a reader can move fields
  between areas and add a field from a list the author approved; the result is the reader's
  personal view. Every move by dragging has a click and a keyboard alternative (9.4).

## TBL-2 Totals

- **TBL-2.1.** Every subtotal and every total is its own query; Ceyx never adds the cells on screen (PRI-2).
   So totals are right for metrics that cannot be added: distinct counts, ratios, averages.
- **TBL-2.2.** Subtotals per level, above or below their children; grand totals of rows and of columns.
   The author shows or hides each.
- **TBL-2.3.** A total is the total of what the filters define, not of the rows in view. When "top N" hides
   members, an "Other" row carries the rest (Menura 1.4.0), so the rows in view and the total
   agree; without "Other", the total says "of all, not only of the rows shown".
- **TBL-2.4.** A total that the query service cannot give for a metric is left empty with the reason; it
   is never replaced by a sum.

## TBL-3 Size

- **TBL-3.1.** The table is never cut (PRI-1). Rows and columns are drawn only while in view and loaded in blocks
   as the person scrolls, in both directions. Speed target of 4.1.
- **TBL-3.2.** The number of rows and of columns is asked first, so the scroll bar is true from the start.
- **TBL-3.3.** Cells on their way are skeleton cells; the table never jumps and never shows a blank area.
- **TBL-3.4.** A block that fails shows its error in place, with "Retry"; the rest of the table stays.
- **TBL-3.5.** Above a limit of columns Ceyx says so before asking and proposes a way out (fewer levels on
   columns, a filter, an export).
- **TBL-3.6.** Row height is fixed per density (10.1); a long name uses up to two lines, then is cut with
   the full name on pointer or touch.
- **TBL-3.7.** All the blocks of a table come from the same session of the query service, so the table is
   of one moment in time however long the person scrolls.
- **TBL-3.8.** Memory has a ceiling: blocks far from view are released and asked again when needed, so a
   phone can scroll a very large table without failing.
- **TBL-3.9.** The speed target is a test: a scripted scroll over the reference table of 4.1 must hold 60
   frames per second in CI.

## TBL-4 Freeze, order, columns

- **TBL-4.1.** Row headers and column headers are frozen always. The person can also freeze any column, to
  the left or to the right, and the row of grand total.
- **TBL-4.2.** Inside a long group the row of its parent stays in view under the header, so the person always
  knows which group the rows belong to.
- **TBL-4.3.** Order by several columns, in sequence (first by one, ties by the next).
- **TBL-4.4.** Pin rows to compare: any rows can be pinned under the header and stay in view while the rest
  scrolls. A pinned row keeps its path, and one action returns it to its place.
- **TBL-4.5.** Swap rows and columns in one action.
- **TBL-4.6.** A header of the rows has its own search and "keep only" / "exclude" for the members chosen.
- **TBL-4.7.** A group of columns closes into its subtotal and opens again.
- **TBL-4.8.** Order by any column, including one exact column of a nested header (for example the sales of
  one quarter), by name, or by the order of the model. Children stay under their parent. Order
  is done by the query service, never on the rows already loaded.
- **TBL-4.9.** "Top N" per level, with "Other" (Menura 1.4.0).
- **TBL-4.10.** Columns: width by dragging, fit to content by double click, reorder of metrics, hide. Widths
  set by the author belong to the dashboard; those of a reader to the personal view.
- **TBL-4.11.** Rows without data are hidden by default; the author can show every member.

## TBL-5 Cells

- **TBL-5.1.** Format of the number per metric (10.6). "No value" is an empty cell or a dash, the author
  chooses; never a zero.
- **TBL-5.2.** Format by value: bar in the cell, color scale, icons of state, rules with limits the author
  types or against another value of the row. The number is always shown beside it. The scale is
  per column and per level: subtotals and totals never enter the scale of the detail.
- **TBL-5.3.** A small trend chart in a cell is its own query, sent in the same batch as its block.
- **TBL-5.4.** Numbers align to the right on the decimal point, text to the left, and each header aligns
  with its data. The unit is said once in the header. A metric can be shown in thousands or
  millions; the receipt and the exports keep the exact value.
- **TBL-5.5.** Reading aid: the row and the column under the pointer or the focus are lightly marked.
- **TBL-5.6.** "What changed" marks the cells that changed (4.1). A note of the author can be tied to a cell
  (a member of the rows and one of the columns) and follows it (10.6).
- **TBL-5.7.** Calculations in cells, only those of PRI-2: difference and percentage difference against the
  previous column; percentage of the row total, the column total, the parent or the grand
  total; rank within the column or within the parent. Each is marked as calculated in Ceyx and
  listed in the receipt.
- **TBL-5.8.** Variance in the cell: a difference or a percentage difference (against the previous period,
  the previous year or a target) can be drawn as a bar from a common zero line, positive to one
  side and negative to the other, with the number beside it. The author says whether "more" is
  good or bad for the metric; the state colors of 10.1 follow that, always with the sign.
- **TBL-5.9.** Waiting for the model: running total, moving average, groups of members made by hand, rows
  defined by a formula (statements such as a profit and loss), irregular hierarchies.

## TBL-6 Working with the table

- **TBL-6.1.** Selection as in a spreadsheet: a cell, a range, several ranges, a whole row or column.
- **TBL-6.2.** Copy takes the selection with or without headers and pastes cleanly into a spreadsheet.
- **TBL-6.3.** Ceyx shows how many cells are selected. It does not show their sum or average (PRI-2).
- **TBL-6.4.** Menu of a cell: filter by, exclude, drill, order, "What changed", receipt of that number.
- **TBL-6.5.** Cells and headers are sources of cross-filter (10.9).
- **TBL-6.6.** Search inside the table finds members by name, also in parts not loaded yet.
- **TBL-6.7.** Every action on the table (open, order, freeze, width, move a field) is one step of undo.
- **TBL-6.8.** Keyboard: arrows, Home and End, Page Up and Down, with Ctrl to the edges; Enter opens or
  closes a node; the table is exposed as a tree grid, and a screen reader reads for each cell
  its row path, its column path and its value.

## TBL-7 Export and print

- **TBL-7.1.** Excel keeps the structure: nested headers, row groups that open and close, frozen panes,
  number formats, format by value. Totals are written as values with a note of their origin,
  not as formulas, because they are not sums.
- **TBL-7.2.** CSV and Parquet are flat, with one column per level.
- **TBL-7.3.** Always complete, with the limits and the ways out of SC-9. The receipt goes with it.
- **TBL-7.4.** Print repeats the headers on every page and never cuts a row.

## TBL-8 Pivot table on a phone

- **TBL-8.1.** The first column stays frozen while the person scrolls sideways.
- **TBL-8.2.** A touch on a cell opens a sheet with the full path of its row and column, the exact value and
  the actions.
- **TBL-8.3.** "Cards" view: each row as a card with its values one under another.

## TBL-9 Drill: how it looks and moves

The base rules of drill are TBL-10.

- **TBL-9.1.** **Three ways to go down.** In place (the chart or the node shows the next level); beside
   (the next level opens in a side panel and the original stays in view with the chosen mark
   emphasized); to a detail tab or another dashboard (10.4).
- **TBL-9.2.** **The path.** A row of buttons shows the levels passed. A button goes up to its level; its
   menu changes to a sibling member without going up and down again.
- **TBL-9.3.** **Break down by.** Besides the path the author defined, the person can choose the next
   field at the moment of drilling, from the fields the author approved. The path built this
   way is shown, kept in the address and can be saved in a personal view.
- **TBL-9.4.** **Linked panels.** The author can link panels that share a hierarchy: drilling in one moves
   the others.
- **TBL-9.5.** **Motion.** The chosen mark opens into its parts; going up, the parts join again into the
   mark (two steps of the long duration of 10.1 at most). The member keeps its color (TBL-10.7).
   With "reduce motion" the change is immediate.
- **TBL-9.6.** **Context is kept.** Order, "top N", the form of the chart and the scale mode are kept per
   level; coming back to a level already seen is immediate and asks nothing again (TBL-10.6).
- **TBL-9.7.** **Before going down.** Ceyx asks how many members the level has (TBL-10.5); above the limit for
   the type of chart it says so and offers a scrolling table.
- **TBL-9.8.** **Phone.** A touch shows a bar of actions at the bottom: Drill down, Break down by, Filter,
   Receipt. The path scrolls sideways.
- **TBL-9.9.** **Where it shows.** Chips (10.5), the address (10.4), undo, export of the level in view, the
   receipt.
- **TBL-9.10.** **Pivot table.** Opening a node is drilling in place; the columns drill the same way.
- **TBL-9.11.** **Knowing before going.** The action says what waits below: "Drill down · 14 cities" (the
    count of TBL-10.5). A mark that can go down shows it on pointer over and on focus. At
    the last level the action is not offered; a detail tab or another dashboard is, when the
    author defined one.
- **TBL-9.12.** **Several at once.** With several marks chosen, drilling shows the next level of all of them
    together, grouped by their parent.
- **TBL-9.13.** **Compare with a sibling.** From a level, "compare with…" puts a sibling beside it (North
    beside South) as small panels with one shared scale (10.6).
- **TBL-9.14.** **Time.** Drilling on time keeps one continuous axis: year, quarter, month, day, only the
    levels the model allows (TBL-10.3).
- **TBL-9.15.** **Failure.** When the next level cannot be brought, the chart stays at its level and says
    why; a drill is never left half done. A level with no data says so.
- **TBL-9.16.** **For the author.** A path a reader built with "break down by" can be kept by an author as
    the path of the panel; a level opened beside can be added to the dashboard as a new panel.

- **TBL-9.17.** **Breakdown tree.** The same drill, seen as a tree that grows to the side: the total, then
    its members at the first level, then the members of the one chosen, and so on, with every
    level passed in view at once. Each node shows its value and a bar on the scale of its own
    level. Choosing another member of a level changes the branches after it. The field of each
    next level is the author's path or "break down by". Each level is its own query (TBL-10.4). It
    is a way to show any panel with levels, and also a type of panel the author can place. On a
    phone the levels are stacked, the last one open.

## TBL-10 Drill: base rules

- **TBL-10.1.** Kinds: down on one member, up, open a whole level, and to a detail tab or another
  dashboard. Every chart with a "by" place, region maps and the pivot table can drill.
- **TBL-10.2.** One click selects (10.9). A double click, the arrow shown on pointer over and on focus, or
  Enter drills down; Escape and the browser's back drill up. The author may make one click
  drill on a panel that does not send a cross-filter.
- **TBL-10.3.** Levels. A date uses only the levels the model allows, fiscal calendars included when the
  model has them. For other fields the path is the author's, or the reader's "break down by"
  (TBL-9.3), always among fields the catalog says can be combined.
- **TBL-10.4.** Every level is its own query with its own receipt; its totals are their own queries. Ceyx
  never splits or adds figures to make a level.
- **TBL-10.5.** Before going down Ceyx asks how many members the level has (PVT-6.2); above the limit of the
  panel's type (CHT-6) it says so and offers the table.
- **TBL-10.6.** Levels already seen stay in the memory of the browser tab for the visit; going up asks
  nothing again, since the session fixes the moment of the data.
- **TBL-10.7.** A member keeps its color at every level and in every panel of the dashboard (VIS-4.1).
- **TBL-10.8.** The author may make a drill filter the whole dashboard: the member chosen becomes a
  selection (10.9) for the other panels.
- **TBL-10.9.** Drill to another dashboard: the target receives the filters and the path whose fields it
  has, matched by the model's stable identifier (DSH-3.6). The action is absent when the person
  may not see the target. On a public link a drill stays inside the pinned dashboard.
- **TBL-10.10.** The path and the level are chips (DSH-4), travel in the address and in personal views,
  and each step is one step of undo. An export exports the level in view, with its receipt.
- **TBL-10.11.** The path is a row of buttons; a change of level is announced once to a screen reader; with
  "reduce motion" the change is immediate.

Waiting: the list of rows one by one, when the model offers row listings; a proposal of which
field explains a change most (Nucifraga, 6.7).

## Reference mockup

Reference mockup, reviewed by the maintainer: https://claude.ai/artifact/EVGiEa7PiEzgRAyyr7skNP
