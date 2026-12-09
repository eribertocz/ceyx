# 11.4 Viewing: view state, panel request, panel result, export request

## CON-8 `ceyx.view_state`

- **CON-8.1.** What a reader has set on a dashboard, and nothing else. It is what the address
  holds, what a personal view saves, what the author's `default_view` is and what back and
  forward move through (10.4).
- **CON-8.2.** Only differences. A view state holds only what differs from the dashboard's
  `default_view`; the empty state is the author's dashboard. The same choices always give the
  same bytes (CON-1.5).

| Field | Detail |
|---|---|
| `dashboard` | The dashboard it belongs to |
| `tab` | The open tab; for a detail tab, also what it received |
| `as_of` | The earlier moment asked with "See as of" (SC-4); absent means the current data |
| `filters` | Per filter `id`: its values (typed, CON-3.6), "all except", a range, or relative dates |
| `choices` | Per choice `id`: the option taken (10.8) |
| `selections` | Marks chosen on panels (10.9): panel, field, members or "all except", and the mode (`filter`, `highlight`, `compare`) |
| `drill` | Per panel: the path walked (field and member at each step) and how it is open |
| `panels` | Per panel, what the reader changed without editing: order, date level, type, expanded members, swapped rows and columns, hidden or pinned items, the range looked at closer, the position and zoom of a map (SC-5, 10.6, 10.7, MAP-7) |
| `full_screen` | The panel shown full screen, if any |

- **CON-8.3.** A reader can set only what this contract names, each from closed lists. There
  is no field for a query, an expression or a free panel: exploring never widens what the
  dashboard may ask.
- **CON-8.4.** Never out of date in silence. A view state names items by stable `id`. When a
  newer version of the dashboard no longer has one (a filter removed), that part is dropped
  and the reader is told which; the rest applies.
- **CON-8.5.** In the address. The state travels in the fragment of the address (after `#`)
  when it is short, at most 1 500 characters [Default]; otherwise as a short identifier of a
  stored state. It is never in the path or the query string, so the values a person chose do
  not reach server logs, proxies or the `Referer` of another site.
- **CON-8.6.** A stored state is written once and named by its identity, so the same state
  gives the same short address. It can be opened only by someone who may view the dashboard,
  and Delivery (8.5) removes from it what that person's catalog does not have. It is kept
  while it is used and for 13 months after its last use [Default]; opening an expired one
  opens the dashboard as the author left it and says so.
- **CON-8.7.** A view state holds values a person chose (members of a field, dates), never a
  result. Whoever can open the view reads those values as text; the interface says so when a
  view is saved or shared, as it does for the author's texts (2.4).
- **CON-8.8.** On a public link the state may set only the filters and choices of the pinned
  version; anything else is refused.

## CON-9 `ceyx.panel_request`

- **CON-9.1.** The browser asks for data by naming things, never by sending a query (8.3):
  the dashboard, its version, the panels and the view state. The planner alone turns that into
  Menura queries.

| Field | Required | Detail |
|---|---|---|
| `contract`, `contract_version` | Yes | `ceyx.panel_request` |
| `open` | Yes | The identifier of this opening of the dashboard, given by the server; behind it the server keeps the Accipiter session |
| `dashboard`, `version` | Yes | A published version or the person's draft |
| `view` | Yes | A `ceyx.view_state`, or the identifier of a stored one |
| `asks` | Yes | One or more, each: `ask` (an identifier the browser gives), `panel`, `part` and `sequence` |
| `compare_to` | No | "What changed" (CHG): the person's last visit, or an instant. Each ask is then answered twice, for now and for then |

- **CON-9.2.** `part` is one of: `values`; `totals` (their own queries, 10.7); `block` (a
  range of rows and columns of a pivot table); `level` (the next level of a drill);
  `count` (how many members the next level has, before drilling); `members` (the values a
  filter offers, with search text and paging, marking the ones without data); `detail_window`
  (the small panel of 10.8).
- **CON-9.3.** One call, many panels. The server plans all the asks together, sends identical
  queries once, and passes them to Accipiter as one batch in the session (Accipiter API-5).
  More queries than a batch takes go as several batches, in the planner's fixed order: panels
  in view first, in reading order. Each answer comes back on its own as soon as it is ready; a
  slow panel never holds the others.
- **CON-9.4.** `sequence` grows per panel with each new ask. The server answers with the same
  number, and the browser discards an answer older than the last it asked (10.4).
- **CON-9.5.** Cancelling. The browser cancels by `ask`, or by closing the call. The server
  then cancels the queries nobody else waits for in Accipiter (Accipiter API-6.2). A panel that leaves
  the view, a changed filter and a closed tab all cancel.
- **CON-9.6.** The server refuses an ask for a panel that is not in that version, for a
  panel hidden by its condition, or with a view state the version does not allow. For the
  public, only published panels of the pinned version.
- **CON-9.7.** "Today" is never sent by the browser: relative dates are resolved by the
  planner against the reference time of the session (PRI-12).

## CON-10 `ceyx.panel_result`

- **CON-10.1.** One answer per ask. It is shown only after the server verified every receipt
  in it and that each result is the one its receipt signs (RCT-2); a result that fails becomes
  an error.

| Field | Detail |
|---|---|
| `ask`, `panel`, `part`, `sequence` | What it answers |
| `state` | `ready`, `no_results`, `waiting_for_filter`, `partial`, `not_current` or `error` (10.5; "loading" and "updating" are the browser's) |
| `columns` | Each: name, the item of the panel it answers (place and position), logical type as Accipiter gives it, label, unit and format |
| `rows` | The values, written exactly as Accipiter writes them (decimals as strings); never rounded or converted by the server |
| `calculated` | The columns Ceyx computed (PRI-2), each with its kind and the columns it used, so the interface marks them "calculated in Ceyx" |
| `receipts` | One per query that fed the answer: its role (`values`, `totals`, `comparison`...), the signed receipt as Accipiter gave it, and its identifier |
| `data_as_of`, `confidence`, `notices` | Taken from the receipts, the oldest and the weakest of them, for the panel's freshness mark |
| `partial` | When `state` is `partial`: which of the panel's queries have not answered or failed, and why. Every query that did answer is complete: `partial` never means rows cut by a limit (PRI-1) |
| `more` | For blocks and members: the total count and whether more remain |
| `error` | A `ceyx.error`, when `state` is `error` |
| `fallback` | When the panel must be shown as another type or as its table (CHT-3.3, CHT-6): the type and the reason |
| `then` | With `compare_to`: the same columns and rows for the earlier moment, with their own receipts (CHG) |
| `timing` | Milliseconds in Accipiter and in the Ceyx server, and which queries came from the cache (10.8, "Speed") |

- **CON-10.2.** Large answers (pivot blocks, long tables, map points) travel as an Arrow
  stream passed on from Accipiter without being rebuilt. First come the fields above that are
  known before the rows; then the rows; the last part carries `receipts`, the freshness fields
  and the verdict of RCT-2.3, `verified` or `failed`. The browser draws nothing from a stream
  before `verified`, and drops a failed one. The server's memory does not grow with the size
  of a result (8.2).
- **CON-10.3.** A result is never stored and never logged, by the server or by the browser
  beyond the open tab (8.1). Every answer forbids keeping it (`Cache-Control: no-store`).
- **CON-10.4.** `no_results` and `waiting_for_filter` are states, not errors: the first
  carries its receipt (the query ran and found nothing), the second no receipt (nothing ran).
- **CON-10.5.** The answer never carries the query, the SQL, physical names or anything of
  another person.
- **CON-10.6.** A calculated value uses the exact decimals of `rows`; the same rows give the
  same calculated values on every platform, on screen and in exports alike.

## CON-11 `ceyx.export_request`

- **CON-11.1.** An export is "what I see, as a file": a panel or a tab, with a view state,
  in a format. It is asked by naming things, like a panel request, and follows the same
  refusals (CON-9.6) and the permissions of section 2.

| Field | Detail |
|---|---|
| `open`, `dashboard`, `version`, `view` | As in CON-9 |
| `what` | A panel, or a tab (Excel only: one sheet per panel) |
| `format` | `csv`, `xlsx` or `parquet`; the ones allowed are in capabilities |
| `options` | Structure kept or flat (pivot, 10.7); language of names and of number and date formats; whether calculated columns are included |

- **CON-11.2.** The server runs the plan again in the same session, so the file has the
  figures of the screen: same publication, same "today". When the session has ended, the
  export says the data may differ from the screen and carries its own receipts.
- **CON-11.3.** Never cut. An export that would exceed a limit is refused with the limit and
  what would fit; a shortened file is never delivered (scope). A long export runs as a
  background job in Accipiter and the person is told when it is ready (`ceyx.event`).
- **CON-11.4.** Every file carries its receipts: in Excel, a sheet; in CSV, a receipt file
  beside it in the same download; in Parquet, in the file's metadata (EXP-5). Totals are written as values, never as
  formulas (10.7).
- **CON-11.5.** The server streams the file and stores nothing. The file name is fixed by
  rule from the dashboard, the panel and the data time, the same on every platform.

## Verification

- Accipiter's specification, read 2026-12-09: a batch takes up to 50 requests [Default] and
  needs a session (API-5.1); each result is collected on its own (API-5.3);
  `DELETE /v1/requests/{id}` cancels a request, and closing the connection cancels too
  (API-6.2, API-6.3): Accipiter does stop the work of a cancelled query.
