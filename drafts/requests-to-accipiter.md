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

## Pending, to send through the maintainer

Read again on 2026-12-29 against Menura 1.8.0 and its roadmap, Accipiter 0.9.0 and Mergus 0.9.1.
**Two requests remain: P-2 with P-3 to Menura, and P-6 to Accipiter.**

- **P-1, closed: not sent.** Menura 1.9.0 states in `describe` whether each metric adds (DSC-3.13),
  and Accipiter passes it on once it is delivered (R-2).
- **P-4, closed: not sent.** Mergus follows the published contracts of Ceyx (its decisions 0147 and
  0150): the frame without an origin of its own, the requests through the server of Ceyx, and the signed
  statement of CON-22.11 in its phase 1.1, before Ceyx 0.17.0.

### P-2 (for Menura): two structures the pivot table waits for
Ceyx does not compute these (PRI-2); it shows them when the model gives them:
1. **Groups of members defined by a person** ("these three cities as one"), given in the query, with
   correct totals for metrics that do not add.
2. **Irregular hierarchies**, of parent and child, such as a chart of accounts, with their totals.

Already in Menura, so not asked: running totals, moving windows and ranking (1.5.0), and subtotals of
several levels in one request (1.8.0). Planned there: statement rows (F39, 1.10.0); Ceyx also needs from
it a fixed order of the rows and the sign with which each is shown.

### P-3 (for Menura): a structured filter in the query
The wide-table query takes `filter` as text in the expression language. Every producer (Ceyx's
planner among them) must write that text and quote values correctly. Request: an optional
structured form (field, operator, typed values) beside the text form, so that a value never travels
inside the text of an expression; and an escape character for `LIKE`, which has none today, so that a
search for `%` or `_` is possible. Until then the planner is the single writer of that text, with a
suite of hostile values (CON-3.7).

## P-6 (pending, for Accipiter): the model editor, and the wait in the queue
Written 2026-12-19; still valid with Accipiter 0.9.0, which validates only what it registers.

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

5. **The longest wait in the queue.** `queue_wait_seconds` of the lane of the request among the `limits` of the
   capabilities (DIS-7.1a), beside `timeout_seconds`: without it a client cannot know when an answer is late,
   and Ceyx uses a constant of 10 seconds.

Until answered, Ceyx offers no model editor: the model is written as a file and registered with
Accipiter's own command. Nothing is asked of Menura or of Mergus: Ceyx talks to neither. A
published version can be downloaded from Ceyx as a file for the project Mergus reads.

## P-7 (pending, for Accipiter): a cheaper fingerprint of a result (RDM-5.23)
Written 2026-12-30, with Accipiter 0.9.0.

Ceyx recomputes `acc-fp1` (Accipiter RCP-3.3b) of every result before anybody sees it. HKDF-SHA-512
expanded to 4 096 bytes costs 47 µs of the 50 µs each row takes on one core (measured on an Intel
Xeon at 2.10 GHz, which is not the reference machine), so 1 000 000 rows take 25 s with 2 workers.
Accipiter pays the same cost when it signs. Ceyx needs 6 s (PRF-1.6).

Request: a second algorithm with its own prefix, whose hash of a row costs at most 10 µs on one core
and keeps what RCP-3 promises: no order of rows, constant memory, repeated rows counted, at least 200
bits against collisions. The receipt names the algorithm by its prefix, the capabilities say which
ones a server signs with, and Accipiter publishes vectors of it, as it does for `acc-fp1`.
