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
| F-1 | Version of Menura F1 | Menura 1.5.0, released, which Accipiter 0.4.0 pins; reaches clients in the first Accipiter minor version after it (RDM-5.3) | Windows, ranking and top N wait for that Accipiter version |
| F-2 | Version of `id` and `business` | Menura 1.5.0, released; Accipiter corrected DIS-2.7, DIS-10.1, RCP-2.6, roadmap | Units, certification and safe renames wait for the catalog of Accipiter 0.8.0 |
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

## P-6 (pending, for Accipiter): the model editor
Written 2026-12-19, against Accipiter 0.4.0, Menura 1.5.0 and Mergus 0.7.0. Not yet sent.

Ceyx owns the screens that write the OSSIE model (Ceyx 6.9, PRI-25, PRI-26) and depends on one
module, Accipiter (Ceyx 6.3). Menura alone validates. A person writes a draft of the model in
Ceyx; Ceyx stores the draft and its history and shows what Menura says of it. Publishing a
version already works with what Accipiter 0.3.0 gives: Ceyx registers it and proposes it with
the person's token (ADM-3.1, ADM-3.4). Writing the draft does not: `validate` needs the catalog
schema of the adopted publication, which only Accipiter holds, and Accipiter validates only when
it registers a version, which it then keeps for the retention of the audit log (ADM-3.9). A draft
is checked after each saved edit, so it must not be registered.

Requests, each asked with the token of the person who writes, in a version Accipiter names:
1. **Validate without registering.** A function that takes a model document (at most the 10 MiB
   of ADM-3.1), runs Menura's `validate` against the catalog schema of the adopted publication
   and answers Menura's validation report unchanged. It registers nothing and keeps nothing.
   Which scope it needs (`accipiter:admin`, or one of its own for people who write the model and
   do not activate it), its limits of use and its audit record are Accipiter's to say.
2. **Compare without registering.** The same for Menura's `diff` between that document and the
   active version, answered as Menura's document, for the review a person sees before publishing.
3. **The tables and columns to build on.** The catalog schema of the adopted publication, or the
   part of it the person may use: tables, columns and their types, with no value of data. The
   editor lists them and completes their names. If Accipiter prefers not to give the schema, say
   what a person who writes a model may see of it.
4. **Confirm** that registering, proposing, approving and activating (ADM-3.1, ADM-3.4) take the
   access token of a person who holds `accipiter:admin`, obtained by Ceyx at that person's
   sign-in, exactly as the queries of that person do; and whether Ceyx must ask the identity
   provider for that scope only for the people who publish models.

Until answered, Ceyx offers no model editor: the model is written as a file and registered with
Accipiter's own command. Nothing is asked of Menura or of Mergus: Ceyx talks to neither. A
published version can be downloaded from Ceyx as a file for the project Mergus reads.
