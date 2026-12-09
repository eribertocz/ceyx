# Requests to Accipiter (draft log)

Batch 1 (R-1 to R-9), answered 2026-12-07. Recorded in eribertocz/accipiter#182; spec change in
PR eribertocz/accipiter#183 (open, decision 0088).

| ID | Need | Answer | Effect on Ceyx |
|---|---|---|---|
| R-1 | Metric `class` vs Menura `kind` | Defect accepted: catalog carries `kind` (`base`, `derived`, `context`) | Ceyx reads `kind` |
| R-2 | Additivity in the catalog | Forwarded to Menura; passed through once `describe` delivers it | Totals are always a separate query; additivity only explains them |
| R-3 | Subtotals in one request (Menura F3) | Menura backlog, no version | Pivot: one query per total level, in one batch |
| R-4 | Row listings (Menura F4) | Menura backlog, no version | "Go to detail" stops at the finest grouped level |
| R-5 | Filter by metric value (Menura F2) | Menura backlog, no version | Not offered |
| R-6 | Windows, ranking, top N (Menura F1) | Arrives with the Menura version Accipiter adopts | Not offered until then |
| R-7 | Context modifiers in the query (Menura F34) | Menura backlog, no version | Context metrics only as model metrics |
| R-8 | Values narrowed by other filters | Accepted: optional `filter` on `POST /v1/values`, Accipiter 0.8.0 | Dependent filters use it |
| R-9 | Lane for public traffic | No change: a separate issuer with `user_type = external` uses the `external` lane (0.9.0) | Installation needs a separate issuer for the public identity, with `allow_external_machines = true` (IDN-8.3) |

Batch 2 (follow-up F-1 to F-3), answered 2026-12-07 on eribertocz/accipiter#182; spec change
in PR eribertocz/accipiter#185 (decision 0090).

| ID | Point | Answer | Effect on Ceyx |
|---|---|---|---|
| F-1 | Version of Menura F1 | Menura 1.4.0; reaches clients in the first Accipiter minor version after it (RDM-5.3) | Windows, ranking and top N wait for that Accipiter version |
| F-2 | Version of `id` and `business` | Menura 1.4.0; Accipiter corrected DIS-2.7, DIS-10.1, RCP-2.6, roadmap | Units, certification and safe renames wait for Menura 1.4.0 |
| F-3 | Public machine client | Own issuer with `user_type = external`, `allow_external_machines = true`, `client_id` in `machine_clients`; lane `external` | Installation requirement (section 6.5) |

## Pending, not yet sent (to send through the maintainer)
- P-1 (2026-12-08): expose a metric's additivity in the catalog (`describe` today gives only
  `kind`), so Ceyx may draw a selection as a portion of the total only for additive metrics
  (decision D-10).

### P-2 (for Menura, through the maintainer): calculations and structures the pivot table waits for
Not yet sent. Ceyx does not compute these (PRI-2); it shows them when the model gives them:
1. Window calculations over a result: running total, moving average, percentage of a running total.
2. Groups of members defined by a person ("these three cities as one"), with correct totals.
3. Statement rows: rows defined by a formula over other rows (gross profit = sales - cost), sign
   reversal for display, and fixed row order.
4. Irregular hierarchies (parent and child, such as a chart of accounts).

## P-3 (pending, for Menura): structured filter in the query
Menura's wide-table query takes `filter` as text in its expression language. Every producer
(Ceyx's planner among them) must write that text and quote values correctly. Request: an
optional structured form (field, operator, typed values) alongside the text form, so that
values never travel inside expression text. Also: does `LIKE` accept an `ESCAPE` character?
Until answered, Ceyx's planner is the single writer of that text, with a hostile-value test
suite (CON-3.7).

## P-4 (pending, for Mergus): the host contracts
Ceyx is the host (D-18). Its contracts are in 11.7: `ceyx.ui_manifest`, `ceyx.ui_message`,
`ceyx.design_tokens`, `ceyx.search_entry`, `ceyx.reference`. Three points need Mergus's
agreement: (1) inside Ceyx a piece runs only in a sandboxed frame without its own origin (not
as a custom element in the host's page); (2) a piece never calls the Mergus API directly: it
asks the host, and the Ceyx server relays the request; (3) "the host's answer" of MG-REQ-1410
is a statement signed by Ceyx (actor, permissions held, at most 60 seconds), verified by Mergus
against Ceyx's published keys and checked at every action.
