# 25. What changed

On request, Ceyx marks the figures that changed since the person's last visit to a dashboard
and shows each difference (4.1). It builds on PRI-2, Accipiter's sessions in the past
(Accipiter SES-4), CON-9 (`compare_to`), CON-10 (`then`) and CON-19.

## CHG-1 Rules

- **CHG-1.1.** Only on request. A dashboard opens as always; "What changed" is an action of the
  dashboard and of each panel (DSH-5.2). It is offered for KPI cards, tables, pivot tables and
  the table view of any chart.
- **CHG-1.2.** "Then" is the publication the dashboard used at the person's last visit that
  used another publication than the current one. `ceyx.person` keeps, per dashboard, the
  instant and the `manifest_id` of the current visit, of the visit before it and of that last
  visit on another publication (CON-19); Ceyx keeps no figure of then. The person may name
  another moment. With no earlier visit (a first visit, or a dashboard that left the list of
  recent ones) the action is not offered until the person names a moment; asked anyway, it
  answers `CYX_CHG_NO_EARLIER_VISIT`.
- **CHG-1.3.** The server opens a second Accipiter session in the past, on the publication of
  then (Accipiter SES-4), and asks again exactly the queries of what is on screen: same
  panels, same view state, same person. When it opens that session it sends the
  `reference_time` and the `time_zone` of the current session (Accipiter SES-3.5), so "today"
  and every relative date ("last 30 days") mean the same dates on both sides. Both figures,
  now and then, are answers of Accipiter with their own receipt.
- **CHG-1.4.** Ceyx computes only the difference and the percentage difference of each pair,
  in exact decimals, marked "calculated in Ceyx" (PRI-2, CON-10.6). A figure without a pair (a
  member that did not exist then, or does not exist now) is marked "new" or "gone", never
  compared with zero.
- **CHG-1.5.** What the person sees: a mark on each figure that differs, with the direction;
  pointing at it or focusing it (DSG-6.1) gives then, now, the difference and both "data as
  of". A summary lists the changes found, largest first by percentage difference. The summary
  covers only what was compared so far and says so ("3 of 12 panels compared"). Marks never
  rely on color alone.
- **CHG-1.6.** The session in the past uses today's model and today's permissions over the
  data of then (Accipiter SES-4.3). The summary always says, in plain words: "Both sides use
  today's model, your permissions of today and the same dates. A difference may come from the
  model, not only from the data."
- **CHG-1.7.** When Accipiter no longer keeps the publication of that moment
  (`ACC_SES_PUBLICATION_NOT_AVAILABLE`, Accipiter SES-4.2), the answer is
  `CYX_CHG_THEN_NOT_KEPT` and Ceyx says "The data of then is no longer kept." The person may
  name another moment; Ceyx does not know which moments are still kept (RDM-5.17). It never
  compares against a figure it remembered.
- **CHG-1.8.** Cost and order. The comparison costs one more query per query compared, and the
  session of then is not in Accipiter's cache. It is asked only for the panels in view. Its
  queries are sent after the current ones of the tab, at most 4 at once, inside the queue of
  the person's limits (CON-9.3, ADM-5). They are cancelled when the person leaves
  (CON-9.5), and under load they are among the first work shed (PRF-6).
- **CHG-1.9.** The receipts of both figures can be compared (RCT-4.3). An export made while
  "What changed" is on (`compare_to`, CON-11.1) carries both columns, the two calculated ones
  and both receipts, and its statement names both moments (EXP-2.7).
- **CHG-1.10.** Not offered on a public link: the public is not a person and has no last
  visit. Asked anyway, it answers `CYX_CHG_NOT_OFFERED`.
- **CHG-1.11.** Same publication first. Before any query, Ceyx compares the `manifest_id` of
  then with the one of the current session. When every earlier visit used the current
  publication, or the moment the person named falls on it, Ceyx says "No new data since your
  last visit" and asks nothing. For a named moment, the `manifest_id` of then is read from the
  session opened in the past.
- **CHG-1.12.** Each pair has a status, delivered with `then` (CON-10): `same`, `changed`,
  `new`, `gone` or `not_compared`. `not_compared` carries one reason of this closed list:
  `live_table` (live tables have no past, Accipiter SES-4.6), `no_earlier_versions` (the data
  store keeps none, Accipiter SES-8.2), `too_many_rows` (CHG-1.13) or `failed` (the query of
  then failed; its error is attached). A figure that is `not_compared` shows its reason and
  never a difference.
- **CHG-1.13.** Pairing bound. Now and then are paired by member only between two results the
  server holds whole, each of at most 10 000 rows (PVT-5.6). A larger result is
  `not_compared` with `too_many_rows`, and the panel proposes a filter.
- **CHG-1.14.** A pivot table compares its totals, the subtotals in view and the blocks
  already loaded, block by block. It never claims to cover rows that were not loaded: its line
  of the summary says how many rows were compared of how many.
- **CHG-1.15.** When today's model cannot read the data of then
  (`ACC_SES_MODEL_INCOMPATIBLE`, Accipiter SES-4.4) the answer is
  `CYX_CHG_MODEL_INCOMPATIBLE` and Ceyx says "Today's model cannot read the data of then."
  Nothing is compared.
- **CHG-1.16.** The session of then serves only this comparison. Its figures are always shown
  as "then", with their own "data as of", never as current ones. It is not renewed when it
  ends, and it has its own session summary (RCT-4.4).

## Errors

| Code | When | Class | Message | Rule |
|---|---|---|---|---|
| `CYX_CHG_NO_EARLIER_VISIT` | "What changed" asked with no earlier visit and no moment named | `not_found` | There is no earlier visit to compare with. | CHG-1.2 |
| `CYX_CHG_THEN_NOT_KEPT` | Accipiter no longer keeps the publication of then | `not_found` | The data of then is no longer kept. | CHG-1.7 |
| `CYX_CHG_NOT_OFFERED` | `compare_to` sent through a public link | `not_allowed` | What changed is not offered here. | CHG-1.10 |
| `CYX_CHG_MODEL_INCOMPATIBLE` | Today's model cannot read the publication of then | `model_changed` | Today's model cannot read the data of then. | CHG-1.15 |

The two codes that come from a refusal of Accipiter keep it in `upstream` (ERR-3.6).

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A KPI that went from 100 to 120 since the last visit | Marked; then 100, now 120, +20, +20 %; two receipts | CHG-1.3, CHG-1.4 |
| 2 | A row that did not exist then | "New"; no difference | CHG-1.4, CHG-1.12 |
| 3 | The publication of the last visit is no longer kept | `CYX_CHG_THEN_NOT_KEPT`; the text; another moment can be named; no moment proposed | CHG-1.7 |
| 4 | The model changed between then and now | The summary says today's model was used for both sides | CHG-1.6 |
| 5 | First visit of a person | Not offered; asked through the program door, `CYX_CHG_NO_EARLIER_VISIT` | CHG-1.2 |
| 6 | A public link | Not offered; `compare_to` sent anyway gives `CYX_CHG_NOT_OFFERED` | CHG-1.10 |
| 7 | Storage after using it | Visits with instant and `manifest_id` only; no figure stored | CHG-1.2 |
| 8 | A panel filtered to "last 30 days"; the last visit was 10 days ago | Both queries cover the same 30 dates; the session of then was opened with the current `reference_time` | CHG-1.3 |
| 9 | Every earlier visit used the publication still in force | "No new data since your last visit"; no query and no second session | CHG-1.11 |
| 19 | Visits on publications A, B, B (current) | "Then" is A | CHG-1.2 |
| 10 | A tab of 12 panels, 3 in view | 3 compared; the summary says "3 of 12 panels compared" | CHG-1.5, CHG-1.8 |
| 11 | A tab whose current queries are still running | The queries of then start after them; never more than 4 at once | CHG-1.8 |
| 12 | A panel over a live table; one over a store without earlier versions | `not_compared` with `live_table` and `no_earlier_versions`; no difference shown | CHG-1.12 |
| 13 | A table view of 40 000 rows | `not_compared`, `too_many_rows`; a filter proposed | CHG-1.13 |
| 14 | A pivot table of 2 000 000 rows with two blocks loaded | Totals, subtotals in view and the two blocks compared; "400 of 2 000 000 rows compared" | CHG-1.14 |
| 15 | Accipiter answers `ACC_SES_MODEL_INCOMPATIBLE` | `CYX_CHG_MODEL_INCOMPATIBLE`; nothing compared; `upstream` keeps the code | CHG-1.15 |
| 16 | An export while "What changed" is on | Both columns, two calculated columns, both receipts, both moments in the statement | CHG-1.9 |
| 17 | The marks in a gray print and with a screen reader | Direction readable without color; then, now and difference read out | CHG-1.5 |
| 18 | The dashboard receipt after a comparison | One summary for the current session and one for the session of then | CHG-1.16 |
