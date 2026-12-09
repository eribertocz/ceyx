# 15. Pivot table and drill

The queries, limits and cases behind 10.7. What the person sees and does is 10.7; this
chapter fixes how Ceyx brings the data. It builds on TBL-10, CON-9, CON-10, Accipiter's sets
of pages (Accipiter JOB-6) and Accipiter's batch (Accipiter API-5).

## PVT-1 Principles

- **PVT-1.1.** The table and the pivot table are one component (10.7) and one planner path.
- **PVT-1.2.** Every figure in a cell, a subtotal or a total is the answer of a query at
  that level. Ceyx adds nothing up (PRI-2, CHT-1.3).
- **PVT-1.3.** Everything a table shows comes from one Accipiter session, so it is of one
  moment however long the person scrolls (10.7). The one exception is a session with
  `has_live_tables` (`accipiter.session`, Accipiter SES-8.1): two queries over a live table
  may differ, so the table carries the notice "includes live data: figures may change while
  you scroll" for as long as it is open.
- **PVT-1.4.** The server never holds a whole table in memory: it passes blocks on (8.2),
  within the bounds per request of PRF-3.
- **PVT-1.5.** The table is never cut in silence: what cannot be brought is said, with the
  reason and a way out (PRI-1).

## PVT-2 The queries of a table

- **PVT-2.1.** A table with no columns area needs only one set of pages of the values
  query: a page is a block.
- **PVT-2.2.** Limiting a block to its rows. When the row fields can be filtered together,
  the block's query carries the exact range of its first and last row. When they cannot
  (Menura refuses a filter across datasets), there are two ways, chosen by the planner
  before asking:
  1. the query is limited by the members of the first row field in that block and the
     server passes on only the block's rows. This way is used only when Accipiter's "check
     and estimate" (Accipiter JOB-7) gives at most 10 000 rows for that query;
  2. otherwise the cells are one set of pages of the cells query in the order of the rows,
     and a block is a page of it.

  Identical queries of neighbouring blocks are sent once per call (8.3).
- **PVT-2.3.** A node that opens asks only for its children: the query of the next level
  with the node's members as filters. Its own row was already the subtotal.
- **PVT-2.4.** "Open to level N" and "open everything" first read the total of the row
  headers at that level and say how many rows it brings (10.7); nothing else is asked until
  the person accepts.
- **PVT-2.5.** All the queries of what is in view go in one call (CON-9.3), which the server
  sends to Accipiter as batches (Accipiter API-5) inside the queue of the person's limits.
  The order is fixed: headers, then the blocks in view, then subtotals and totals, then one
  block ahead in the direction of scroll.
- **PVT-2.6.** A set of pages ends after 30 minutes without use or 4 hours after it was made
  (Accipiter JOB-6.6). While the session lives, Ceyx makes the set again in the same session
  and discards the blocks it held from the old set; the person notices nothing, except in a
  session with live tables, where PVT-1.3 applies. When the session itself has ended, the
  table follows DSH-7.4 like every panel and has no rule of its own.
- **PVT-2.7.** The parts of a table, the `part` of CON-9.2 that asks for each, and the query
  of each:

  | Part of the table | `part` | Query |
  |---|---|---|
  | Column headers | `headers` | The fields of the columns area alone, ordered; asked once |
  | Row headers | `headers` | The fields of the rows area alone, down to the level that is open, ordered, as a set of pages. Its total is the number of rows, known before any cell is drawn |
  | Cells of a block | `block` | The metrics by the row and column fields, limited to the rows of that block (PVT-2.2) |
  | Subtotals of a level | `totals` | The same metrics by the row fields down to that level: one query per level (RDM-5.4) |
  | Column totals | `totals` | The metrics by the row fields, without the column fields |
  | Row totals at the foot | `totals` | The metrics by the column fields, without the row fields |
  | Grand total | `totals` | The metrics alone |
  | Comparison columns | `block` | The model's own comparison metrics (10.7), in the block's query; Ceyx adds difference and percentage difference (PVT-5.6) |

- **PVT-2.8.** A query with fields and no metric is valid (Menura QRY-3.1; Accipiter
  DIS-5.1) and a set of pages is made from it like from any query (Accipiter JOB-6.2). Row
  headers and counts are such queries.
- **PVT-2.9.** Fan-out. Opening a table plans at most 20 queries, and a scroll step at most
  4. When a table would need more at open, the planner leaves out, in this order: the block
  ahead, the largest-value queries of PVT-5.3, then the subtotals of levels not in view; each
  is asked when it comes into view. The block ahead is the first work dropped under load
  (PRF-6).
- **PVT-2.10.** Cost of a set of pages. Accipiter computes and stores the whole result of a
  set of pages once (Accipiter JOB-6.1), and the stored results of a person have a quota
  (Accipiter JOB-1.4). So Ceyx makes a set only for a table or a count the person has in
  view, never ahead, and reuses the set of a count as the row headers of that level. When
  Accipiter refuses a set with `ACC_JOB_USER_QUOTA`, the table shows the quota text of
  ERR-3.5 and offers a filter or fewer open tables; Ceyx does not try again by itself.
- **PVT-2.11.** Permissions changed while scrolling. Every page is delivered with the
  permissions of that moment (Accipiter JOB-6.7, JOB-3.2). When a page fails with
  `ACC_JOB_PERMISSIONS_CHANGED`, Ceyx discards every block, header and total of that table,
  asks for the whole table again and says "Your permissions changed. The table was loaded
  again." It never mixes blocks of before and after.
- **PVT-2.12.** A table over the limit of the lane. A set of pages is one result, so it obeys
  the `max_rows` of the person's lane (`accipiter.capabilities.limits`). When Accipiter
  refuses it, the table shows the limit (class `limit`, ERR-3) and offers a filter, fewer
  open levels or an export (EXP-6). No part of the table is shown (PRI-1).
- **PVT-2.13.** A set of pages that takes longer than the interactive time continues in
  Accipiter as a job (Accipiter JOB-6.2). The table then stays in "loading" with the time
  passed (DSH-6.1) and the server waits for the job as EXP-6.3 says. Ceyx asks for the scope
  `accipiter:background` (SGN-2) so that this is allowed (RDM-5.22).
- **PVT-2.14.** One grain per date field. A query takes a date field at one grain only
  (Menura QRY-4.1). A table with two levels of the same date field (Year above Month) asks
  the finer grain; the header of the coarser level is the label of the period each finer
  member lies in, written by the server, and its subtotal is its own query at the coarser
  grain (PVT-2.7). Weeks are ISO weeks, Monday first; because an ISO week can lie in two
  months or two years, Week is not offered under Month, Quarter or Year of the same field.

## PVT-3 Order and top N

- **PVT-3.1.** Order by a row field is the order of the row headers' query. Text is ordered
  as Menura orders it: by Unicode code point (Menura QRY-4.5), the same for every reader
  and every language. "By name" in this chapter always means that order.
- **PVT-3.2.** Order by a value column: the row headers come from the query of that metric
  at that column, ordered by it. Rows that have no value in that column go last, by name.
  Offered up to 100 000 rows [Default]; above that the order is refused with
  `CYX_PVT_ORDER_TOO_LARGE`, and the table keeps its order and offers a filter or an export.
- **PVT-3.3.** Several order keys apply in the order the person set; ties are always broken
  by the row fields, so the order is total and the same on every page (Menura requires it
  for a limit).
- **PVT-3.4.** Top N inside each parent is one query per open parent, with order and limit.
  The "Other" row follows CHT-4.2: with a value only when the model gives it (RDM-5.7);
  otherwise the parent's total says "of all, not only of the rows shown" (10.7).
- **PVT-3.5.** A column calculated in Ceyx is never an order key or a top N key: the order
  is Accipiter's, and Ceyx does not order rows it has not loaded. Its header says so (10.7).

## PVT-4 Limits

- **PVT-4.1.** The limits of a table, and what happens over each:

  | What | Limit | When over it |
  |---|---|---|
  | Rows | None of Ceyx's: brought by pages of 200 rows [Default], within PVT-2.12 | — |
  | Cells of one block; cells kept in the browser | The bounds of PRF-3. A block has fewer rows than a page when its columns and metrics would pass the bound | The farthest blocks are released and asked again (10.7) |
  | Columns (members across) | 200 without asking; 1 000 at most [Default] | Between the two, says the count before asking. Over the second, `CYX_PVT_TOO_MANY_COLUMNS`: proposes fewer levels, a filter or an export (10.7) |
  | Fields in rows; in columns | 8; 4 (constants of the contract, CON-3) | The editor does not offer more |
  | Metrics | 20 (constant of the contract, CON-3) | The editor does not offer more |
  | Cells copied at once | 100 000 [Default] | `CYX_PVT_COPY_TOO_LARGE`: nothing is copied; offers an export |

- **PVT-4.2.** A `block` ask whose range lies outside the rows or columns of the table, or
  names more cells than PRF-3 allows in a block, is refused with `CYX_PVT_BLOCK_RANGE`.

## PVT-5 Cells

- **PVT-5.1.** A combination without data is an empty cell, never zero (CHT-4.3).
- **PVT-5.2.** A cell the person may not see by their permissions arrives as Accipiter
  delivers it; Ceyx never works it out from totals, and never shows a total minus the cells
  in view (PRI-2, PRI-8).
- **PVT-5.3.** Format by value, variance bars and marks are drawn from the cell's own value
  and, where the rule needs it, from the total of its own query; scales of bars inside a
  column use the largest value of the level, asked as its own query when it is not in view.
- **PVT-5.4.** Every cell has a receipt: that of the query it came from (CON-10).
- **PVT-5.5.** Rank. Ceyx ranks only over a complete set it holds whole: every member of the
  query, no top N, at most 10 000 rows (PRI-2). Otherwise rank is not offered and its place
  says "rank needs the whole list" (the model's rank waits, RDM-5.7). Equal values share a
  rank and the next rank is skipped (1, 2, 2, 4). A cell with no value has no rank. Rank 1
  is the largest value unless the author sets "smallest first".
- **PVT-5.6.** Calculated columns and pairings. Difference, percentage difference and
  percentage of one over another are computed by the server only between results it holds
  whole, each of at most 10 000 rows, within the memory bounds of PRF-3. In a table this is
  one block at a time, from the block's own queries. When a result that a calculation needs
  is larger, the answer carries the values without the calculated columns and the reason
  (`fallback`, CON-10), and the header of the column says why. Division follows CON-10.6.

## PVT-6 Drill

- **PVT-6.1.** A level down is one query: the same panel with the next field of the path and
  the members chosen so far as filters (TBL-10.4). The path is the author's or the reader's
  "break down by" (10.7), limited to the fields the catalog says can be combined (Accipiter
  DIS-3.2).
- **PVT-6.2.** The count shown before drilling (10.7) is the total of a set of pages of the
  next level's members (PVT-2.8). It costs Accipiter the whole result (PVT-2.10), so it is
  asked once per mark and visit, when the action menu or the detail window of the mark opens
  (TBL-9.11), never on pointer over. A cheaper count waits for Accipiter (RDM-5.18).
- **PVT-6.3.** Several marks drilled at once are one query with those members; "compare
  with sibling" is the same query for two members.
- **PVT-6.4.** Linked panels (10.7) receive the same step in their own view state; each
  asks its own query, all in one call (CON-9.3).
- **PVT-6.5.** The breakdown tree asks one query per level open, each filtered by the
  member chosen at the level before.
- **PVT-6.6.** "Go to detail" ends at the finest level the model groups by: the list of
  rows one by one waits for the model (RDM-5.5).
- **PVT-6.7.** A drill that cannot be brought leaves the panel at its level with the reason
  (10.7); the view state changes only when the answer arrives.

## PVT-7 Export of a table

- **PVT-7.1.** Excel keeps the structure (levels, merged headers, totals as values) while
  the table fits the limits of EXP-4.5. Over them the export is refused with
  `CYX_EXP_TOO_LARGE`, which states the number of data rows that fit, and CSV or Parquet,
  flat, is offered (CON-11.3).
- **PVT-7.2.** An export brings every row, open or not, at the level the person chooses
  (`options.level`, CON-11.1); it runs as a background job when it is long (EXP-6.3).

## PVT-8 Waiting for the model

- **PVT-8.1.** Ceyx does not offer, and never imitates by its own arithmetic, what the model
  does not give yet: running total, moving average, hand-made groups of members, statement
  rows, irregular hierarchies, window calculations and the model's rank (RDM-5.7); subtotals
  in one request (RDM-5.4); rows one by one (RDM-5.5); filter by the value of a metric
  (RDM-5.6); fiscal periods (RDM-5.13).

## Errors

| Code | When | Class | Message | Rule |
|---|---|---|---|---|
| `CYX_PVT_ORDER_TOO_LARGE` | Order by a value column asked on more rows than the limit | `limit` | The table has too many rows to be ordered by a value column. | PVT-3.2 |
| `CYX_PVT_TOO_MANY_COLUMNS` | The columns area has more members across than the limit | `limit` | The table has too many columns. | PVT-4.1 |
| `CYX_PVT_COPY_TOO_LARGE` | More cells selected for copying than the limit | `limit` | The selection has too many cells to copy. | PVT-4.1 |
| `CYX_PVT_BLOCK_RANGE` | A `block` ask outside the table or over the cells of a block | `invalid_document` | The block asked is outside the table. | PVT-4.2 |

Failures of Accipiter keep their own code (ERR-3): `ACC_JOB_USER_QUOTA` (PVT-2.10),
`ACC_JOB_PERMISSIONS_CHANGED` (PVT-2.11) and the lane's row limit (PVT-2.12).

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Subtotal of distinct customers | Equals its own query, not the sum of the children | PVT-1.2 |
| 2 | A table of 2 000 000 rows scrolled to the end, in a lane whose `max_rows` allows it | True scroll bar from the start; blocks arrive; server and browser within the bounds of PRF-3 | PVT-2.7, PVT-4.1 |
| 3 | Rows from two datasets with no common filter; estimate of 4 000 rows | Blocks limited by the first field; only the block's rows reach the browser | PVT-2.2 |
| 4 | "Open everything" on 80 000 rows | Says the count first; asks nothing until accepted | PVT-2.4 |
| 5 | The set of pages expired after 30 minutes; versioned data | Made again; the person notices nothing | PVT-2.6 |
| 6 | Order by a value column with empty cells | Empty ones last, by name; same order on every page | PVT-3.2, PVT-3.3 |
| 7 | 1 500 members across | `CYX_PVT_TOO_MANY_COLUMNS` before any cell is asked; ways out proposed | PVT-4.1 |
| 8 | Top 5 per region, a metric that does not add up | No computed "Other"; the total says "of all" | PVT-3.4 |
| 9 | A combination without data | Empty cell | PVT-5.1 |
| 10 | Drill on three marks at once | One query | PVT-6.3 |
| 11 | Drill whose query fails | Panel stays at its level with the reason; view state unchanged | PVT-6.7 |
| 12 | Excel export of 2 000 000 rows | `CYX_EXP_TOO_LARGE` with the rows that fit; CSV and Parquet offered | PVT-7.1 |
| 13 | Scripted scroll over the reference table (PRF-2) | The frame target of PRF-1 holds | TBL-3.9, PRF-1 |
| 14 | Rows from two datasets with no common filter; estimate of 400 000 rows | One set of pages in row order; no query brings a whole member | PVT-2.2 |
| 15 | A table with four row levels and a columns area is opened; then one scroll step | At most 20 queries at open and 4 for the step, counted by the Accipiter test implementation | PVT-2.9 |
| 16 | Accipiter answers `ACC_JOB_USER_QUOTA` to a set of pages | Quota text with the time; no automatic retry | PVT-2.10 |
| 17 | A page fails with `ACC_JOB_PERMISSIONS_CHANGED` at row 4 000 | Every block discarded; the table loaded again; the notice shown | PVT-2.11 |
| 18 | A table of 1 200 000 rows in a lane with `max_rows` 1 000 000 | Nothing shown; the limit and the ways out | PVT-2.12 |
| 19 | Rows Year above Month | One query at the month grain; year headers as labels; the year subtotal equals the query at the year grain | PVT-2.14 |
| 20 | Row headers of a table with fields only | One set of pages from a query without metrics; its total is the row count | PVT-2.8 |
| 21 | Two members named "a" and "Z", ordered by name | "Z" before "a", in Spanish and in English | PVT-3.1 |
| 22 | Order asked on a column calculated in Ceyx | Not offered; the header says why | PVT-3.5 |
| 23 | A cell Accipiter delivers without value for this person, with its total in view | The cell as delivered; no figure derived from the total anywhere | PVT-5.2 |
| 24 | Rank on 30 members with a tie in second place | 1, 2, 2, 4; the empty cell has no rank | PVT-5.5 |
| 25 | Rank on a table of 50 000 rows, or under top 10 | Not offered; "rank needs the whole list" | PVT-5.5 |
| 26 | A session with live tables, scrolled | The live-data notice stays on the table | PVT-1.3 |
| 27 | Order by a value column on 150 000 rows | `CYX_PVT_ORDER_TOO_LARGE`; order unchanged | PVT-3.2 |
| 28 | Pointer over ten marks, then the action menu of one | One count query, for that mark | PVT-6.2 |
| 29 | A `block` ask for rows beyond the total | `CYX_PVT_BLOCK_RANGE` | PVT-4.2 |

## To verify

- Accipiter: whether a set of pages that becomes a job needs the scope `accipiter:background`
  (RDM-5.22). Until answered, PVT-2.13 holds.
