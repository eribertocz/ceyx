# 15. Pivot table and drill

The queries, limits and cases behind 10.7. What the person sees and does is 10.7; this
chapter fixes how Ceyx brings the data. It builds on TBL-10, CON-9, CON-10 and Accipiter's
pages (JOB-6) and batch (API-5).

## PVT-1 Principles

- **PVT-1.1.** The table and the pivot table are one component (10.7) and one planner path.
- **PVT-1.2.** Every figure in a cell, a subtotal or a total is the answer of a query at
  that level. Ceyx adds nothing up (CHT-1.3).
- **PVT-1.3.** Everything a table shows comes from one Accipiter session, so it is of one
  moment however long the person scrolls (10.7).
- **PVT-1.4.** The server never holds a whole table in memory: it passes blocks on (8.2).
- **PVT-1.5.** The table is never cut in silence: what cannot be brought is said, with the
  reason and a way out.

## PVT-2 The queries of a table

| Part | Query |
|---|---|
| Column headers | The fields of the columns area alone, ordered; asked once |
| Row headers | The fields of the rows area alone, down to the level that is open, ordered, as a set of pages (JOB-6). Its total gives the number of rows before any cell is drawn |
| Cells of a block | The metrics by the row and column fields, limited to the rows of that block (PVT-2.2) |
| Subtotals of a level | The same metrics by the row fields down to that level: one query per level (RDM-5.4) |
| Column totals | The metrics by the row fields, without the column fields |
| Row totals at the foot | The metrics by the column fields, without the row fields |
| Grand total | The metrics alone |
| Comparison columns | The model's own comparison metrics (10.7); Ceyx adds difference and percentage difference (PRI-2) |

- **PVT-2.1.** A table with no columns area needs only one set of pages of the values
  query: a page is a block.
- **PVT-2.2.** Limiting a block to its rows. When the row fields can be filtered together,
  the block's query carries the exact range of its first and last row. When they cannot
  (Menura refuses a filter across datasets), the query is limited by the members of the
  first row field in that block and the server passes on only the block's rows. Identical
  queries of neighbouring blocks are sent once (8.3) and answered by Accipiter's cache.
- **PVT-2.3.** A node that opens asks only for its children: the query of the next level
  with the node's members as filters. Its own row was already the subtotal.
- **PVT-2.4.** "Open to level N" and "open everything" first read the total of the row
  headers at that level and say how many rows it brings (10.7); nothing else is asked until
  the person accepts.
- **PVT-2.5.** All the queries of what is in view go as one batch (API-5), headers first,
  then the blocks in view, then totals, then one block ahead in the direction of scroll.
- **PVT-2.6.** A set of pages ends after 30 minutes without use or 4 hours (JOB-6.6). Ceyx
  makes it again in the same session without the person noticing; when the session itself
  has ended the table says "not current" (10.5) and offers to update.

## PVT-3 Order and top N

- **PVT-3.1.** Order by a row field is the order of the row headers' query.
- **PVT-3.2.** Order by a value column: the row headers come from the query of that metric
  at that column, ordered by it. Rows that have no value in that column go last, by name.
  Offered up to 100 000 rows [Default]; above that Ceyx says so and offers a filter or an
  export.
- **PVT-3.3.** Several order keys apply in the order the person set; ties are always broken
  by the row fields, so the order is total and the same on every page (Menura requires it
  for a limit).
- **PVT-3.4.** Top N inside each parent is one query per open parent, with order and limit.
  The "Other" row follows CHT-4.2: with a value only when the model gives it; otherwise the
  parent's total says "of all, not only of the rows shown" (10.7).

## PVT-4 Limits [Default]

| What | Limit | When over it |
|---|---|---|
| Rows | None: brought by pages of 200 | — |
| Columns (members across) | 200 without asking; 1 000 at most | Says so before asking; proposes fewer levels, a filter or an export (10.7) |
| Fields in rows; in columns | 8; 4 | The editor does not offer more |
| Metrics | 20 | The editor does not offer more |
| Blocks kept in the browser | 60 on a computer, 20 on a phone | The farthest are released and asked again (10.7) |
| Cells copied at once | 100 000 | Offers an export |

## PVT-5 Cells

- **PVT-5.1.** A combination without data is an empty cell, never zero (CHT-4.3).
- **PVT-5.2.** A cell the person may not see by their permissions arrives as Accipiter
  delivers it; Ceyx never works it out from totals, and never shows a total minus the cells
  in view.
- **PVT-5.3.** Format by value, variance bars and marks are drawn from the cell's own value
  and, where the rule needs it, from the total of its own query; scales of bars inside a
  column use the largest value of the level, asked as its own query when it is not in view.
- **PVT-5.4.** Every cell has a receipt: that of the query it came from (CON-10).

## PVT-6 Drill

- **PVT-6.1.** A level down is one query: the same panel with the next field of the path and
  the members chosen so far as filters (TBL-10.4). The path is the author's or the reader's
  "break down by" (10.7), limited to the fields the catalog says can be combined (DIS-3.2).
- **PVT-6.2.** The count shown before drilling (10.7) is the total of a set of pages of the
  next level's members.
- **PVT-6.3.** Several marks drilled at once are one query with those members; "compare
  with sibling" is the same query for two members.
- **PVT-6.4.** Linked panels (10.7) receive the same step in their own view state; each
  asks its own query, all in one batch.
- **PVT-6.5.** The breakdown tree asks one query per level open, each filtered by the
  member chosen at the level before.
- **PVT-6.6.** "Go to detail" ends at the finest level the model groups by: the list of
  rows one by one waits for the model (RDM-5.5).
- **PVT-6.7.** A drill that cannot be brought leaves the panel at its level with the reason
  (10.7); the view state changes only when the answer arrives.

## PVT-7 Export of a table

- **PVT-7.1.** Excel keeps the structure (levels, merged headers, totals as values) while
  the table fits a sheet: 1 048 576 rows and 16 384 columns. Over it, the export is refused
  with the count and offers CSV or Parquet, flat (CON-11.3).
- **PVT-7.2.** An export brings every row, open or not, at the level the person chooses; it
  runs as a background job when long (CON-11.3).

## Waiting for the model

Running total, moving average, hand-made groups of members, statement rows, irregular
hierarchies and window calculations (RDM-5.7); subtotals in one request (RDM-5.4); rows one
by one (RDM-5.5); filter by the value of a metric (RDM-5.6).

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Subtotal of distinct customers | Equals its own query, not the sum of the children | PVT-1.2 |
| 2 | A table of 2 000 000 rows scrolled to the end | True scroll bar from the start; blocks arrive; memory under the ceiling | PVT-2, PVT-4 |
| 3 | Rows from two datasets with no common filter | Blocks limited by the first field; only the block's rows reach the browser | PVT-2.2 |
| 4 | "Open everything" on 80 000 rows | Says the count first; asks nothing until accepted | PVT-2.4 |
| 5 | The set of pages expired after 30 minutes | Made again; the person notices nothing | PVT-2.6 |
| 6 | Order by a value column with empty cells | Empty ones last, by name; same order on every page | PVT-3.2, PVT-3.3 |
| 7 | 1 500 members across | Says so before asking; proposes ways out | PVT-4 |
| 8 | Top 5 per region, a metric that does not add up | No computed "Other"; the total says "of all" | PVT-3.4 |
| 9 | A combination without data | Empty cell | PVT-5.1 |
| 10 | Drill on three marks at once | One query | PVT-6.3 |
| 11 | Drill whose query fails | Panel stays at its level with the reason; view state unchanged | PVT-6.7 |
| 12 | Excel export of 2 000 000 rows | Refused with the count; CSV and Parquet offered | PVT-7.1 |
| 13 | Scripted scroll over the reference table | 60 frames per second (10.7) | PVT-1.4 |

## To verify

- By measurement before the milestone: the cost of PVT-2.2's second way (limiting by the
  first field) on a table whose first field has one very large member.
- Accipiter: whether a set of pages can be made from a query with dimensions only, and its
  cost, since row headers and counts depend on it.
