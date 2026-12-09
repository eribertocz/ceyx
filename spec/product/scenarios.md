# 3. Main scenarios

## SC-1 Sign in and find
- The person signs in with the company's identity provider.
- Home: favorites, recent, shared with me and a dashboard search; folders one step away. Only what the person may see appears.

## SC-2 Open a dashboard
- Ceyx opens one Accipiter session: every chart uses the same model, the same data and the same
  "today". The dashboard header shows "Data as of <date and time>" and the time zone.
- The queries of the visible charts are sent together; charts below the screen are requested when
  they come into view.
- Each chart appears when its result arrives, with a placeholder until then.
- A chart that fails shows its own error; the others continue.
- An empty result says "No data for these filters", which is never confused with an error.
- If some data is stale according to Mergus, the header says so.

## SC-3 Filter
- Filter bar of the dashboard: dates (relative, such as "last month", or fixed), lists of values,
  numeric ranges.
- Relative dates are computed from the "today" and time zone of the session, never from the
  device clock.
- List values come from Accipiter with the person's permissions; long lists have a search box.
- Dependent filters: choosing a country narrows the list of cities.
- A change applies at once; a list with several choices applies when it closes. The author can
  switch a heavy dashboard to an "Apply" button (10.5).
- The author decides which charts each filter affects.
- Clicking a bar, point or slice filters the other charts (cross-filter). The active
  cross-filter is visible and removed with one click. The author can turn it off per chart.
- The filter state is kept in the address: it can be saved as a personal view or shared.
- "Reset" returns to the author's filters.

## SC-4 New data and the past
- If Mergus publishes while someone is looking, the figures do not change. A notice "New data
  available" appears, and the person decides when to update; then the whole dashboard updates at
  once.
- When the Accipiter session ends, Ceyx opens another over the same publication while Accipiter
  still keeps it, and the person notices nothing. When that is no longer possible, the figures on
  screen stay, marked with their "Data as of", and the next thing the person asks updates the
  whole dashboard at once, saying that the data or the model changed (DSH-7).
- Screen mode (wall display): per dashboard, it updates by itself when there is new data.
- "See as of <date>": the person can open the dashboard over an earlier publication. It is marked
  "Past data" in a visible way.

## SC-5 Explore a chart
- From any chart: view as a table, change the date level (year, month, day), break down by
  another field, drill into a value, sort, change the chart type.
- Ceyx offers only the fields that can be combined with that metric, according to Accipiter.
- Exploring does not change the dashboard. An author can save the exploration as a new chart.
- Tooltips show the exact value, its unit (when the model declares it) and the number format of
  the person's language.

## SC-6 Check a number
- Every chart has "Receipt": what the metric is and what it means, data of which moment,
  freshness, trust status and warnings, in plain language.
- Ceyx verifies the signature before showing it. The receipt can be downloaded and verified
  outside Ceyx.
- Receipt of the whole dashboard: one signed document with all its charts.
- A result without a valid receipt is never shown: the chart gives an error.

## SC-7 Create and edit a dashboard (author, on a computer)
- The author searches the catalog: metrics and fields with description, unit and certification.
- The author picks a metric and the fields to see it by; Ceyx proposes a fitting chart, which the
  author can change.
- Charts are arranged on a grid by dragging; the dashboard can have tabs; text blocks with simple
  formatting (no free HTML or scripts), titles and filters.
- Real data from the first moment. Undo and redo. The draft saves itself.
- As the author works, Ceyx checks each panel with Accipiter and warns if it is invalid or very
  heavy (CON-6).
- The author publishes when ready; until then nobody else sees the draft.

## SC-8 Share
- Move the dashboard to a shared folder; copy its address; the administrator may create a public
  link (section 2).

## SC-9 Export
- From a chart or table: CSV or Excel with the same question as the screen (the author's limit
  included), every row of its answer even when the screen draws fewer, plus its receipt.
- Excel accepts at most 1 048 576 sheet rows, of which the header and the lines above the table
  take some, 16 384 columns and 32 767 characters in a cell. Ceyx knows the size of what is shown before exporting: if it
  exceeds a limit, it never cuts it; it says which limit and offers CSV or Parquet (EXP).
- Large export: prepared in the background; Ceyx shows a notice when it is ready.

## SC-10 On a phone
- The reader opens the same address. Charts stack in the order of the dashboard; filters, receipt
  and basic exploration work by touch. Editing is not offered.

## SC-11 Public visitor
- Opens the public link; types the password if the link has one.
- Sees the pinned version of the dashboard, filters it and sees receipts. Exports only if the link
  allows it. Selects and drills on the author's path and sees any chart as a table; no other
  exploration and no personal views (DSH-10, CON-8.8).

## SC-12 When something fails
- Every error says in plain language what happened and what the person can do, with the request
  identifier for support.
- Without permission: "Not available with your permissions", with no names or reasons.
- Accipiter busy or unavailable: Ceyx waits the time Accipiter states and retries within the
  limits of PRF-5; a quota spent is said with the time it resets; it never shows an old figure
  as if it were current.
- Connection lost: a visible notice; figures already shown keep their "Data as of".
- An unsupported Accipiter version: Ceyx tells the administrator and shows a maintenance notice.

## SC-13 When the model changes
- If a metric or field is renamed or removed, the affected chart says so, and each author sees a
  list of their dashboards with broken charts, to fix them. With the stable identifiers of
  Menura (its `id` extension, from Menura 1.4.0), a rename breaks nothing; with an earlier model,
  a rename shows as one field removed and another added.
