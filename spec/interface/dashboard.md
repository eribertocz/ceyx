# 10.5 The dashboard inside: filters, chips, panel states, receipt

What a person sees and does inside an open dashboard: its parts, its filters, the chips, the
parts and states of a panel, freshness, the receipt, the phone, and exploring without saving.
The grid is 10.2, the screens 10.4, selection 10.9, the contracts chapter 11.4 (CON-8 to CON-10).
The review link at the end of the file is never authority: the authority is the approved
reference image (CHT-1.7).

## DSH-1 Parts of the dashboard screen

From top to bottom, always in this order:

- **DSH-1.1.** Header: path, title, personal views (NAV-11), "Data as of" with "today" and the
  time zone (DSH-7.1), and the actions the person may use (share, export, receipt, edit).
- **DSH-1.2.** Filter bar.
- **DSH-1.3.** Chip row: everything that is changing what the person sees.
- **DSH-1.4.** Content: the panels on the grid of 10.2.
- **DSH-1.5.** The header and the filter bar stay in view. When the person scrolls down, the
  filter bar shrinks to one line. They stop staying in view when together they would take more
  than 30 % of the height of the viewport (LAY-1.11), and they never cover the element that has
  the focus (DSG-5.7).
- **DSH-1.6.** In a presentation (NAV-2) and in print (LAY-2) the filter bar becomes one line of
  text with the applied values, the chips included.

## DSH-2 Filters

**Kinds of control.**

- **DSH-2.1.** List of values: one or several (DSH-2.19); search (DSH-2.9); "All"; "all
  except". A list with no value chosen means no condition and reads "All"; it never means
  "nothing".
- **DSH-2.2.** Dates: a fixed range or a relative one ("last 30 days", "this month", "previous
  year"), from the closed list of CON-2.6. The planner resolves a relative range against the
  reference time of the Accipiter session (CON-9.7, PRI-12), never against the clock of the
  browser. The control shows the resolved dates beside the relative phrase, and marks as "in
  progress" a period whose end is later than the "Data as of" of the header (DSH-7.1). The
  calendar is DSH-2.30.
- **DSH-2.3.** Range of numbers, on a field of the model. Both ends are included; either end
  may be left open.
- **DSH-2.4.** Yes or no.
- **DSH-2.5.** Cascade: the values of one filter are limited by another (country, then city),
  as DSH-2.31 says.
- **DSH-2.6.** A parameter of the model, when the model gives parameters (Menura 1.6.0, once
  Accipiter carries it). "Top N" is not a filter control: it is part of the question of a panel
  (CHT-4.2) and, as a control for the reader, waits for the model (RDM-5.7).
- **DSH-2.7.** Waiting: a filter on the result of a metric (RDM-5.6). It is not offered.

**Values of a list.**

- **DSH-2.8.** They come from Accipiter's values function (Accipiter DIS-5.1): a normal query,
  under the permissions of the person, with its receipt, counted against that person's limits. A
  person never sees a value they could not see in the data.
- **DSH-2.9.** A list is never loaded whole. Accipiter returns at most its limit of values (1 000
  by default) and says whether there are more; it has no way to ask for the next part (Accipiter
  DIS-5.3). So Ceyx shows the first part, in the order Accipiter gives, and when there are more it
  says "Showing the first N values. Type to find others". Search is asked to Accipiter, 250 ms
  after the last key (DSH-2.23), as a text the value must contain, matched as CON-3.6 and CNV-4
  say. Each search shows at most the same limit and says when there are more.
- **DSH-2.10.** Values that have data under the other filters come first. Values that have none
  are not hidden: they are listed after, drawn with the dimmed values of DSG-6.2 and the words
  "no data", and can still be chosen. "Has data" means that the member appears in the filter's
  own dataset under the other filters in scope; no metric is involved. It costs a second values
  query per list (one with the other filters, one without), asked only when the list opens or a
  search is made, once per state of the other filters. This rule does not apply to the child of
  a cascade (DSH-2.31).
- **DSH-2.11.** "No value" is its own entry in the list, shown as "(no value)" and distinct from
  an empty text, which is a value and is shown as "(empty text)". It selects the rows where the
  field has no value (`is_empty`, CON-3.6).
- **DSH-2.12.** Several values can be pasted at once (for example a column copied from a
  spreadsheet), one per line or separated by tabs, up to the limit of values of a filter (CON-8).
  Each is matched exactly after removing spaces at both ends, by one values query narrowed to
  them. Ceyx says how many were matched and lists the ones not found; only the matched ones are
  applied.
- **DSH-2.13.** A list of values is kept in the memory of the browser tab for the opening of the
  dashboard (DSH-6.12), within the bound of PRF-3; it is never stored (PRI-14).
- **DSH-2.14.** A chosen value that no longer exists (a default of the author, an old address, a
  personal view) stays in its chip marked "not found", and the panels say so; it is never
  dropped in silence.

**What the author can set** (each is a field of CON-2.6).

- **DSH-2.15.** A default value. A relative date is a valid default.
- **DSH-2.16.** Required: while it has no value, the panels that depend on it are "Waiting for a
  filter" (DSH-6.11), say "Choose X to see this panel", and ask nothing.
- **DSH-2.17.** Locked: the reader sees the value but cannot change it.
- **DSH-2.18.** Which panels ignore the filter. A panel that ignores a filter says so in its
  header (DSH-3.2).
- **DSH-2.19.** One selection or several; whether "all except" is offered.

**Rules.**

- **DSH-2.20.** No invisible filters. Every filter that changes a number can be seen: in the bar,
  in the chips, in the panel or in the receipt. A filter fixed by the author is listed as fixed.
- **DSH-2.21.** A filter applies to a panel only when the panel's data has that field, as the
  model defines it. Where it does not apply, the panel says "X does not apply here" (DSH-3.2); it
  never shows a misleading result.
- **DSH-2.22.** A filter of a narrower scope adds to the broader ones ("and"). When the two leave
  nothing, the panel says which two filters exclude each other. The one exception is DSH-2.34.
- **DSH-2.23.** A change applies at once. Continuous input (typing, dragging a range, stepping a
  number) applies 250 ms after the last change, so one gesture is one request. A list with
  several choices applies when it closes. The author can switch a dashboard to an "Apply" button
  (`interactions.apply_button`, CON-2.3): changes then wait for it.
- **DSH-2.24.** One change, one call: all the panels a change affects travel together (CON-9.3).
  The server sends them to Accipiter within the limits of the person (CON-9.3) and never sends a
  request it knows will be rejected.
- **DSH-2.25.** "Reset" returns to the author's default view, not to "no filters"; while a
  personal view is open it returns to that view as saved, and "Author's view" is a separate
  action (NAV-11). Each filter also resets alone, to its default.
- **DSH-2.26.** Every change of a filter is one step of undo and of the browser's back (NAV-8.2).
- **DSH-2.27.** The permissions of the person are applied by Accipiter on top of everything. Ceyx
  states that they apply and never lists them (PRI-8).
- **DSH-2.28.** Every filter has exactly one scope, set by the author, one of these four:

| Scope | Applies to | Where it is shown |
|---|---|---|
| Dashboard (default) | every tab | the filter bar, on every tab |
| Tab group | the tabs of one tab group | the filter bar, while inside the tab group |
| Tab | one tab | the filter bar, on that tab, with the name of the tab before its label |
| Panel | one panel | the header of that panel |

- **DSH-2.29.** Text and "no value" follow CON-3.6, which is the authority: "contains", "starts
  with", "ends with" and the search of a list ignore case; "is" and "one of" are exact; "is
  empty" matches no value only; "is not", "none of" and "all except" keep the rows with no value.
- **DSH-2.30.** Dates. A range of dates is closed: it includes its first and its last day. On a
  field that holds instants it runs from 00:00 of the first day to 00:00 of the day after the
  last, the end excluded, in the time zone of the session (DSH-7.1). Years, quarters and months
  are those of the calendar; weeks are ISO weeks, Monday first, as Menura fixes them (Menura
  QRY-4.1). Fiscal periods are not offered until the model has them (RDM-5.13); from then on
  every relative phrase names its calendar ("this fiscal year"). Under "See as of" relative
  ranges are resolved against the reference time of the past session (DSH-7.7).
- **DSH-2.31.** In a cascade, the list of the child holds only the values that exist under the
  chosen parents; a search that finds values under other parents says "in other <parent field>:
  N" and does not list them. When the parent changes, the chosen children that fall outside it
  are removed in the same step of undo, and the chip of the child says which were removed.
- **DSH-2.32.** A list of values that cannot be brought shows its error in place, with "Retry";
  the filter keeps its value and the panels keep their figures.
- **DSH-2.33.** A filter whose field no longer exists in the model is shown in the bar as "no
  longer available" and applies to nothing. If it was required it stops being required, and the
  panels it reached say "shown without filter X".
- **DSH-2.34.** A panel with its own range of dates (`date_range`, CON-3) on a date field uses
  that range instead of the dashboard's filter on the same field, and says so in its header:
  "ignores Date: shows last 12 months" (DSH-3.2). The ranges of a KPI card are in KPI-1.
- **DSH-2.35.** A filter whose control is open, and a required filter without a value, are named
  to assistive technology by their label, their scope and their state ("required", "locked").

## DSH-3 The reach of a filter, in view

A person must never wonder which panels a filter touches.

- **DSH-3.1.** While a filter is open or has the focus, the panels it reaches get an outline of
  2 px in the action color and the ones it does not reach take the dimmed values of DSG-6.2.
  Closing the filter returns everything to normal.
- **DSH-3.2.** A panel that a filter in use does not reach carries a permanent mark in its
  header, an icon and words in the dimmed text value (DSG-6.2): "Region does not apply" (the data
  has no such field), "ignores Region" (the author decided) or the words of DSH-2.34. The reasons
  are always told apart.
- **DSH-3.3.** The mark is words and an icon, with the dimming as a complement; it never depends
  on color alone, and the panel stays fully readable.
- **DSH-3.4.** The reverse view: the count in a panel's header (DSH-4.5) opens the list of what
  applies to it and what does not, with the reason.
- **DSH-3.5.** In the editor the same view is the interaction map (EDT-11), extended to filters:
  one place to see and change which filter reaches which panel.
- **DSH-3.6.** Moving to another dashboard by a link or a drill carries the filters whose field
  exists there, matched as TBL-10.9 says; the ones that cannot be carried are listed once, not
  dropped in silence.

## DSH-4 Chips

- **DSH-4.1.** A chip reads as a short phrase: field, relation, values ("Region: North, South
  +3"; "Channel: all except Stores"). The phrase is a message of the text catalog (ENG-3.17).
- **DSH-4.2.** Activating a chip edits it; its × removes it and the focus moves as DSG-5.8 says.
  A locked chip has no ×. The × is a target of the size DSG-5.4 fixes.
- **DSH-4.3.** Order: from the broadest scope to the narrowest, then in the order they were added.
- **DSH-4.4.** Too many for one line: the line scrolls on a phone and folds into "+N" on a
  computer; nothing is hidden without a count.
- **DSH-4.5.** The header of every panel shows how many filters, selections and drill levels
  apply to it; opening it lists them all.
- **DSH-4.6.** One vocabulary for everything that narrows the data: exactly these three kinds of
  chip, told apart by a word and an icon, with color as a complement only:

| Kind | Comes from |
|---|---|
| Filter | the filter bar |
| Selection | a mark or a cell the person chose (SEL-4.1) |
| Drill | the level the person went down to (TBL-10.10) |

## DSH-5 Parts of a panel

- **DSH-5.1.** Header: title, optional description, the count of what applies (DSH-4.5), notes
  of the author, the freshness mark when it differs from the header's (RCT-3.4), menu.
- **DSH-5.2.** Menu: full screen, show as table, export, "What changed", receipt, copy link.
  Every chart can be shown as a table (PRI-21). An action the person may not use is absent
  (DSH-10.6 for a public link).
- **DSH-5.3.** The menu shows on pointer over or focus (DSG-6.1); on a coarse pointer a "more"
  button is always visible. All of it is reachable by keyboard.
- **DSH-5.4.** The header never pushes the content: its height is the `panel-header` value of
  the density (DSG-5.10). That height is a minimum: it grows only with the text settings of the
  person (DSG-4.7).
- **DSH-5.5.** Beside the menu, the header has a "Full screen" icon button (Lucide
  `maximize-2`, its name "Full screen", "Pantalla completa", in its tooltip and its accessible
  name), shown like the menu (DSH-5.3), that opens the panel full screen (LAY-1.8, NAV-5.3). The
  panel full screen has at the end of its top bar a button "Back to the dashboard", "Volver al
  tablero" (Lucide `minimize-2` before the text), then copy link and the menu; it closes the full
  screen as Escape does (NAV-10.2), and the focus returns to the "Full screen" button of the
  panel. Opening and closing use the view transition of NAV-9.1: the panel grows from its place
  in the grid and shrinks back to it, with no motion under reduced motion.

## DSH-6 States of a panel

- **DSH-6.1.** Within 100 ms of an act of the person the thing acted on reacts (PRF-1). The
  "Updating" mark appears only when 200 ms (`delay.feedback`, DSG-5.10) pass without the answer;
  an answer that arrives before shows no mark at all. After 10 s (`delay.long-wait`) the panel
  shows the time passed and offers to cancel.
- **DSH-6.2.** A cancelled or abandoned request is dropped by Ceyx, and the server cancels in
  Accipiter the queries nobody else waits for (CON-9.5; Accipiter API-6.2).
- **DSH-6.3.** The error of one panel never affects another panel (PRI-18).
- **DSH-6.4.** An error is shown as ERR-5.1 says, with one fixed text per class of ERR-2: no
  permission (`not_allowed`), the model changed (`model_changed`), time limit (`timeout`), over a
  limit, with the limit and a way to narrow (`limit`), limit of use (`too_many_requests`), not
  verified (`receipt_invalid`), service not available (`unavailable`), unexpected (`internal`);
  and "no connection", which the browser sets itself (ERR-5.4). The text never contains a query,
  a value of the data or a technical trace (ERR-1.4).
- **DSH-6.5.** The size of a panel never changes between states, so nothing on the page moves.
  This holds for states, not for the text settings of DSG-4.7.
- **DSH-6.6.** A spinner is used only inside a button, while the action of that button runs;
  never in a panel.
- **DSH-6.7.** Order of loading: the panels in view first, in reading order. A panel out of view
  asks when it has been for 150 ms within one viewport height of the visible area. A query
  already sent is not cancelled because its panel left the view during the next 2 s.
- **DSH-6.8.** When a call for several panels fails in part, the panels that got their answer
  show it; only the others show an error.
- **DSH-6.9.** Every change of state reaches assistive technology once, as DSH-6.10 says.
- **DSH-6.10.** Announcements, through the live region of NAV-6.9. A change that affects
  several panels is announced once when it starts ("Updating 12 panels") and once when all have
  settled ("12 panels updated, 1 with no results, 1 failed: <titles>"). The state of a single
  panel is announced on its own only while that panel has the focus.
- **DSH-6.11.** A panel is in exactly one of these eight states. "Set by" says who decides it:
  the server, through `state` of the panel result (CON-10.1), or the browser.

| State | Set by | When | What the person sees |
|---|---|---|---|
| First load | Browser | The panel has no result in this opening and one was asked | A skeleton with the shape of the panel's type, static under reduced motion (DSG-7.3) |
| Updating | Browser | A new result was asked while one is on screen, and DSH-6.1 has passed | The previous figures in the dimmed values of DSG-6.2 and a progress line 2 px high along the top of the panel. Never blank |
| Ready | Server, `ready` | The result arrived and was verified (RCT-2) | The data. New values enter as VIS-12 says |
| No results | Server, `no_results` | The query ran and found nothing | "No data with these filters", the filters that apply, and one way out. Never drawn as zero |
| Waiting for a filter | Server, `waiting_for_filter` | A required filter has no value (DSH-2.16) | "Choose X to see this panel". No query is made |
| Partial | Server, `partial` | Some queries of the panel answered and others did not | The figures that answered, each complete, and in place of each missing one what happened and "Retry". Never rows cut by a limit (PRI-1) |
| Not current | Server, `not_current`; then the browser for every panel of the opening | The session behind the figures ended and the same moment can no longer be asked (DSH-7.4) | The figures that were on screen, each panel marked "Not current" with its "Data as of"; the next thing the person asks updates every panel (DSH-7.4) |
| Error | Server, `error`; the browser for "no connection" | The panel could not be answered | What happened, what to do, a code for support, "Retry" (DSH-6.4) |

- **DSH-6.12.** A result kept in the memory of the browser tab is shown again only when it
  belongs to the current opening (`open`, CON-9.1) and to the same view state. "Refresh", "Update",
  a session that could not be continued (DSH-7.4) and "See as of" discard every result kept;
  the panels out of view go back to "First load". The memory is bounded by PRF-3 and the result
  shown longest ago is released first.
- **DSH-6.13.** "Not current" is never set because newer data exists: a newer publication raises
  the notice of DSH-7.5 and changes no panel.

## DSH-7 Freshness

- **DSH-7.1.** The header shows "Data as of <instant>": the oldest `data_as_of` among the results
  on screen (CON-10.1), never the reference time. "N sources" beside it opens the list per
  dataset, with the moment of each. It shows "Today is <date>", from the reference time of the
  Accipiter session, when that date differs from the date of the device and always under "See as
  of". Every instant is written in the time zone of the Accipiter session, which is named: the
  business time zone Accipiter states (Accipiter SES-3.3; Ceyx asks for none), never that of the
  person or of the device. The local time of the person is given on pointer over and on focus
  (DSG-6.1).
- **DSH-7.2.** "Refresh" opens a new Accipiter session on the most recent publication and model,
  discards the results kept (DSH-6.12) and asks again for the panels in view; the others ask when
  they come into view (DSH-6.7). Ceyx says what changed: data, model or both (Accipiter SES-5.3).
- **DSH-7.3.** Ceyx refreshes by itself only in screen mode (NAV-3.21), where the author allows
  it (`screen_mode.refresh`, CON-2.3), and then after a random wait of 0 to 60 s from the notice
  of DSH-7.5, so that many screens do not ask at once.
- **DSH-7.4.** End of the Accipiter session. Ceyx asks for the longest session the capabilities
  of Accipiter allow (Accipiter SES-3.6). When the session ends while the dashboard is open, the
  server opens another by the same `manifest_id`, sending the original `reference_time` and
  `time_zone` (Accipiter SES-4.1, SES-3.5). When the new session has the same publication and
  the same version of the model, and is not of kind `past`, the person notices nothing and the
  results kept stay valid. In every other case (kind `past`, another version of the model,
  `ACC_SES_PUBLICATION_NOT_AVAILABLE`, `ACC_SES_MODEL_INCOMPATIBLE`, a withdrawn publication or
  model) no figure of another moment is mixed in: the panels become "Not current" (DSH-6.11), the
  figures on screen stay, marked with their "Data as of", and the next thing the person asks
  updates every panel as "Refresh" does, saying what changed. Figures of two moments are never
  shown as one. The end of the person's own Ceyx session is not this case: then every figure
  leaves the page (SGN-4.11).
- **DSH-7.5.** New data notice. When the server learns from Accipiter that there is a newer
  publication or a newer model than the one the dashboard uses (CON-14, `data_published`), the
  header shows "New data available" (or "The model changed", or both) with the action "Update".
  No figure changes and no panel is marked. The notice follows DSH-6.10.
- **DSH-7.6.** "Update" does what "Refresh" does, for the whole dashboard at once. Until its new
  result arrives each panel in view is "Updating": a figure of the earlier moment is never shown
  undimmed beside a figure of the new one. The header shows the new "Data as of" from the first
  new result.
- **DSH-7.7.** "See as of". From the header a person names an earlier date and time. The server
  opens a session in the past at that instant (Accipiter SES-4.1) and sends that same instant as
  `reference_time`, so relative dates mean what they meant then; the header says "Today was
  <date>" and names the publication in use. It uses today's model and today's permissions, and
  live tables are read as they are now (Accipiter SES-4.3, SES-4.6); the header says so. The
  moment travels in the address (`as_of`, CON-8.2). When Accipiter cannot open that moment, the
  dashboard stays as it was and says why: "the data of that moment is no longer kept"
  (`ACC_SES_PUBLICATION_NOT_AVAILABLE`) or "today's model cannot read the data of that moment"
  (`ACC_SES_MODEL_INCOMPATIBLE`). Ceyx offers no list of moments until Accipiter gives one
  (RDM-5.17). "Back to current data" is one action. It is not offered on a public link (DSH-10.6).
- **DSH-7.8.** Past mark. While "See as of" is in use, a band under the header says "Past data:
  as of <instant>", with an icon and words and never by color alone. It shows on every tab, in a
  panel in full screen, in a presentation and in print (LAY-2).
- **DSH-7.9.** Stale mark. When a result on screen carries the warning `data_stale` of its
  receipt (Accipiter RCP-2.5), the "Data as of" of the header carries the words "Stale data" and
  an icon, the list of sources says which dataset is late against its target, and the panel shows
  it in its freshness mark (RCT-3.4). Ceyx never decides staleness from a clock of its own.
- **DSH-7.10.** Live data. When the session has live tables (`has_live_tables`, Accipiter
  SES-8.1), the header says "includes live data"; a dataset over live tables has no "Data as of"
  and is listed as "live" among the sources. Two asks over live tables may differ within one
  session, and every rule that promises the same figures says so for this case.
- **DSH-7.11.** "Copy link" offers two addresses: "live view" (the view state as it is: relative
  dates, current data) and "these exact figures", which adds `as_of` with the reference time of
  the session. PRI-13 holds for the second while its data can still be read.

## DSH-8 The receipt

What a receipt holds and what a person can do with it is fixed in chapter 17; these rules say
only where it shows in a dashboard.

- **DSH-8.1.** Every result shown has a signed receipt, verified by the Ceyx server before the
  result reaches the browser (RCT-2, PRI-4). A result whose receipt cannot be verified is not
  shown: the panel gives an error.
- **DSH-8.2.** The receipt of a panel opens from its menu; the receipt of the dashboard, from the
  header, is the one RCT-4.4 defines.
- **DSH-8.3.** It is shown first in plain words, with the lines and in the order RCT-3 fixes.
- **DSH-8.4.** Technical detail is one step further, with copy and download (RCT-4.1).
- **DSH-8.5.** The receipt travels with exports (CON-11.4, EXP-5) and with print (RCT-4.6, LAY-2).
- **DSH-8.6.** Any number on screen leads to its receipt: the menu of the panel, or the menu of
  the value.
- **DSH-8.7.** "Why are these two numbers different?": two receipts can be compared, as RCT-4.3
  says and with the differences it lists. Ceyx compares receipts only; it never shows data of
  another person.
- **DSH-8.8.** A receipt from a file can be opened in Ceyx to check it (RCT-4.2; scope 4.4).
- **DSH-8.9.** The exact fields are fixed in chapter 17 (RCT-3), from the contract of Accipiter.

## DSH-9 Phone

"Phone" has the meaning of LAY-1.11.

- **DSH-9.1.** A "Filters" button with a count opens a sheet from the bottom with all filters; the
  chip row is one line that scrolls.
- **DSH-9.2.** The menu of a panel opens as a sheet from the bottom. A sheet keeps the focus
  inside and returns it on closing (DSG-5.8).
- **DSH-9.3.** Targets have the size DSG-5.4 fixes for a coarse pointer.

## DSH-10 Exploration by a reader

- **DSH-10.1.** To explore is to change one panel for oneself, without editing. Each change is
  kept in the view state (`panels` and `drill`, CON-8.2) and nowhere else: it is one step of undo,
  travels in the address and can be saved in a personal view (NAV-11). The dashboard does not
  change.
- **DSH-10.2.** A reader may change exactly this, each from a closed list:

| Change | Offered | Rule |
|---|---|---|
| Show as table, and back | Always | DSH-5.2 |
| Full screen | Always | LAY-1.8 |
| Order | Always | VIS-3.2, TBL-4.8 |
| Hide a series; look closer at a range | Always; they ask nothing | SEL-1.3, VIS-10 |
| Drill | On the author's path | TBL-10 |
| Date level | Among the levels of TBL-1.8, unless the author fixed it | TBL-10.3 |
| Break down by another field | Among the fields the author approved | TBL-9.3 |
| Type of chart | Among the types whose places the panel's items fill (CHT-3), unless the author fixed it | CHT-5 |
| Move fields of a pivot table | Where the author allows it | TBL-1.7 |

- **DSH-10.3.** Exploring never widens what the dashboard may ask (CON-8.3): there is no free
  query or expression. Ceyx offers only fields the catalog says can be combined with the metric
  (SC-5). Every explored figure is its own query with its receipt.
- **DSH-10.4.** A panel changed by the reader says so in its header ("changed by you") and
  offers "Back to the author's panel", which removes the changes of that panel in one step.
- **DSH-10.5.** An author with "Edit" on the dashboard can keep an explored panel as a new panel
  of the draft ("Save as chart"): one edit (CON-5), undone like any other.
- **DSH-10.6.** On a public link the visitor may set exactly what CON-8.8 lists: the tab, the
  filters that are not locked, the choices, full screen, table view and order, selections
  (SEL-4.5) and drill on the author's path (TBL-10.9). Date level, breakdown, type of chart,
  moving fields, personal views, "See as of" and "What changed" (CHG-1.10) are absent, and a
  state that sets them is refused (CON-8.8). Export follows the link (CON-18) and the receipt
  follows ROL-2.
- **DSH-10.7.** **The place to explore.** A panel in full screen (LAY-1.8) shows every change of
  DSH-10.2 that is offered for it around the chart, where the editor's workshop has its places
  (EDT-27.2): the field it is broken down by under it, the date level beside the field, the types
  in a row under the chart, order and "show as table" above it. A change not offered is absent.
  The reader does there, with what the author allowed, what the author does in the workshop;
  Escape returns to the dashboard with the changes kept (DSH-10.1).
- **DSH-10.8.** **Keep it in a dashboard of mine.** A person with "Edit" on any dashboard can keep
  an explored panel as a new panel of a draft they choose among those: one edit there (CON-5),
  with the origin of EDT-28.6. What is kept is the definition, with the filters in view as panel
  filters; never a figure (PRI-14). "Save as chart" (DSH-10.5) is the same act on this dashboard.

## Errors

This chapter defines no error code of its own. Its rules name these failures, whose codes are
defined in the file shown.

| Failure | Code | Class | Defined in | Rule |
|---|---|---|---|---|
| A state that sets what a public link may not set | `CYX_VIEW_NOT_ALLOWED` | `not_allowed` | 11.4 | DSH-10.6 |
| More values in a filter than its limit | `CYX_VIEW_TOO_MANY_VALUES` | `limit` | 11.4 | DSH-2.12 |
| The moment of "See as of" is no longer kept | `ACC_SES_PUBLICATION_NOT_AVAILABLE` | Accipiter's, passed on (ERR-3) | Accipiter | DSH-7.7 |
| Today's model cannot read that moment | `ACC_SES_MODEL_INCOMPATIBLE` | Accipiter's, passed on (ERR-3) | Accipiter | DSH-7.4, DSH-7.7 |
| A result whose receipt does not hold | `CYX_RCT_INVALID` | `receipt_invalid` | 17 | DSH-8.1 |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A list filter with no value chosen | Reads "All"; the queries carry no condition on that field | DSH-2.1 |
| 2 | A field with 4 000 values; the list opens | Up to 1 000 shown and "Showing the first 1 000 values. Type to find others"; typing asks Accipiter once, 250 ms after the last key | DSH-2.9, DSH-2.23 |
| 3 | A value with no rows under the other filters, filter not in a cascade | Listed after the others, dimmed, with "no data"; can be chosen | DSH-2.10 |
| 4 | A field with rows of no value and rows of empty text | Two entries: "(no value)" and "(empty text)" | DSH-2.11 |
| 5 | 12 values pasted, 2 of them unknown | "10 matched", the 2 listed; 10 applied | DSH-2.12 |
| 6 | "Channel: all except Stores" over rows with no channel | The rows with no channel stay | DSH-2.29 |
| 7 | Range 1 to 31 March on a field of instants, session zone Europe/Madrid | From 1 March 00:00 to 1 April 00:00, end excluded, in that zone | DSH-2.30 |
| 8 | "This week" with reference time on a Sunday | Monday to that Sunday | DSH-2.30 |
| 9 | Country changes from Spain to France with "Seville" chosen as city | "Seville" removed in the same undo step; the chip says so | DSH-2.31 |
| 10 | The field of a required filter is removed from the model | Filter shown as "no longer available"; panels drawn with "shown without filter X" | DSH-2.33 |
| 11 | A line with `date_range` of 12 months under the dashboard filter "this month" | Twelve months drawn; header "ignores Date: shows last 12 months" | DSH-2.34 |
| 12 | Dragging a numeric range for 2 s | One call, 250 ms after the drag ends | DSH-2.23 |
| 13 | An answer that arrives in 150 ms; another in 400 ms | No mark for the first; "Updating" from 200 ms for the second | DSH-6.1 |
| 14 | One filter change that reaches 12 panels, one of them failing | Two announcements: "Updating 12 panels" and the summary with the failed title | DSH-6.10 |
| 15 | A newer publication appears while the dashboard is open | Notice "New data available"; no figure changes; no panel "Not current" | DSH-7.5, DSH-6.13 |
| 16 | "Update" on that notice | Panels in view "Updating" then new figures; results kept discarded; new "Data as of" | DSH-7.6, DSH-6.12 |
| 17 | The session ends; same publication and model can be reopened | Nothing visible changes; next ask answered | DSH-7.4 |
| 18 | The session ends; the reopened session is `past` | Asks answered `not_current`; every panel "Not current"; the next ask updates all and says what changed | DSH-7.4, DSH-6.11 |
| 19 | Results with `data_as_of` 28 Nov and 30 Nov; reference time 9 Dec | "Data as of 28 Nov", "2 sources"; "Today is 9 Dec" only if the device date differs | DSH-7.1 |
| 20 | "See as of 1 Oct 09:00" with a filter "last 30 days" | Session in the past with that reference time; range 2 Sep to 1 Oct; band "Past data"; "Today was 1 Oct" | DSH-7.7, DSH-7.8 |
| 21 | "See as of" a moment Accipiter no longer keeps | Dashboard unchanged; "the data of that moment is no longer kept" | DSH-7.7 |
| 22 | A receipt with the warning `data_stale` | "Stale data" with icon in the header; the dataset named among the sources | DSH-7.9 |
| 23 | A session with live tables | Header "includes live data"; that dataset listed as "live" | DSH-7.10 |
| 24 | "Copy link", "these exact figures", opened the next day | Same figures; band "Past data" | DSH-7.11 |
| 25 | A reader changes the date level of a panel | Panel "changed by you"; address changes; the dashboard definition does not | DSH-10.1, DSH-10.4 |
| 26 | A public address whose state sets a date level | Refused, `CYX_VIEW_NOT_ALLOWED` | DSH-10.6 |
| 27 | Each of the eight states of each panel type | Same panel size in all; image equal to the approved one | DSH-6.5, DSH-6.11 |
| 28 | A panel in full screen whose author fixed the type and approved two fields | The two fields and the date level around the chart; no row of types; Escape keeps the changes | DSH-10.7 |
| 29 | "Keep it in a dashboard of mine" by a person with "Edit" on one other dashboard | One edit on that draft; the panel with its origin and the filters as panel filters; no figure stored | DSH-10.8 |
| 30 | Pointer over a panel, then a click on its "Full screen" button; then "Back to the dashboard" | The panel full screen at its own address; back in the dashboard, the focus on the panel's "Full screen" button; with reduced motion, no growing or shrinking | DSH-5.5 |

## To verify

- Whether a session opened by the `manifest_id` of the publication that is still current is of
  kind `past` (Accipiter SES-4.1 does not say). DSH-7.4 is written to be right in both cases.
  Before 0.6.0.
- The body of "open a session in the past" with `reference_time` (RDM-5.19). Before 0.6.0.

Review link (never authority): https://claude.ai/artifact/SBcgYZ7s8Lyeg3PoKNbdvG
