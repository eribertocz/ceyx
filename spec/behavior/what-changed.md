# 25. What changed

On request, Ceyx marks the figures that changed since the person's last visit to a dashboard
and shows each difference (4.1). It builds on PRI-2, Accipiter's sessions in the past (SES-4),
CON-9 (`compare_to`) and CON-19.

## CHG-1 Rules

- **CHG-1.1.** Only on request. A dashboard opens as always; "What changed" is an action of the
  dashboard and of each panel (DSH-5.2). It is offered for KPI cards, tables, pivot tables and
  the table view of any chart.
- **CHG-1.2.** "Then" is the person's last visit to that dashboard before the one in course, kept in
  `ceyx.person` (CON-19); the person may choose another moment. Ceyx keeps no figure of then.
- **CHG-1.3.** The server opens a second Accipiter session at that moment (SES-4) and asks again exactly
  the queries of what is on screen: same panels, same view state, same person, today's
  permissions. Both figures, now and then, are answers of Accipiter with their own receipt.
- **CHG-1.4.** Ceyx computes only the difference and the percentage difference of each pair, in exact
  decimals, marked "calculated in Ceyx" (PRI-2). A figure without a pair (a member that did not
  exist then, or does not exist now) is marked "new" or "gone", never compared with zero.
- **CHG-1.5.** What the person sees: a mark on each figure that differs, with the direction; pointing at
  it gives then, now, the difference and both "data as of". A summary lists the changes of the
  tab, largest first by percentage difference. Marks never rely on color alone.
- **CHG-1.6.** The session in the past uses today's model over the data of then (SES-4.3), and live tables
  have no past (SES-4.6). The summary says so in plain words when either applies, because the
  difference may come from the model and not from the data.
- **CHG-1.7.** When Accipiter no longer keeps the data of that moment, Ceyx says "the data of then is no
  longer kept" and offers the oldest moment still readable. It never compares against a figure
  it remembered.
- **CHG-1.8.** The comparison costs one more query per query on screen. It is asked for the panels in
  view, follows the limits of use (ADM-5) and is cancelled when the person leaves (CON-9.5).
- **CHG-1.9.** The receipts of both figures can be compared (RCT-4.3). An export made while "What changed"
  is on carries both columns, the two calculated ones and both receipts.
- **CHG-1.10.** Not offered on a public link: the public is not a person and has no last visit.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A KPI that went from 100 to 120 since the last visit | Marked; then 100, now 120, +20, +20 %; two receipts | CHG-1.3, CHG-1.4 |
| 2 | A row that did not exist then | "New"; no difference | CHG-1.4 |
| 3 | The data of the last visit is no longer kept | Says so; offers the oldest readable moment | CHG-1.7 |
| 4 | The model changed between then and now | The summary says the model of today was used for both | CHG-1.6 |
| 5 | First visit of a person | Not offered: there is no "then" | CHG-1.2 |
| 6 | A public link | Not offered | CHG-1.10 |
| 7 | Storage after using it | No figure stored | CHG-1.2 |
