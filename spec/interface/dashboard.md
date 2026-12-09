# 10.5 The dashboard inside: filters, chips, panel states, receipt

## DSH-1 Parts of the dashboard screen

From top to bottom, always in this order:

- **DSH-1.1.** Header: path, title, personal views, "data as of" with its time zone, and the actions the
   person may use (share, export, receipt, edit).
- **DSH-1.2.** Filter bar.
- **DSH-1.3.** Chip row: everything that is changing what the person sees.
- **DSH-1.4.** Content: the panels on the grid of 10.2.

The header and the filter bar stay in view. When the person scrolls down, the filter bar shrinks
to one line. In presentation and in print the bar becomes a line of text with the applied values.

## DSH-2 Filters

**Scope.** Every filter has one scope, set by the author:

| Scope | Applies to | Where it is shown |
|---|---|---|
| Dashboard (default) | every tab | the filter bar, on every tab |
| Group | the tabs of one group | the filter bar, while inside the group |
| Tab | one tab | the filter bar, on that tab, drawn distinct |
| Panel | one panel | the header of that panel |

**Kinds of control.**

- **DSH-2.1.** List of values: one or several; search; "all"; "all except".
- **DSH-2.2.** Dates: a fixed range or a relative one ("last 30 days", "this month", "previous year").
  Relative ranges are resolved against the reference time of the session, never the clock of
  the browser. Weeks, fiscal periods and the first day of the week follow the calendar of the
  model. The control shows the resolved dates beside the relative phrase, and marks a period
  that is not complete yet.
- **DSH-2.3.** Range of numbers, on a field of the model.
- **DSH-2.4.** Yes or no.
- **DSH-2.5.** Cascade: the values of one filter are limited by another (country, then city).
- **DSH-2.6.** Top N and parameters, where the model gives them (Menura 1.4.0 and 1.6.0).
- **DSH-2.7.** Waiting: a filter on the result of a metric (RDM-5.6).

**Values of a list.**

- **DSH-2.8.** They come from a query, under the permissions of the person; a person never sees a value
  they could not see in the data.
- **DSH-2.9.** A long list is searched on the server and loaded in parts; it is never loaded whole.
- **DSH-2.10.** Values that have data under the other filters come first. Values that have none are not
  hidden: they are listed after, dimmed, and can still be chosen. So the person sees what
  exists and what the current filters leave out.
- **DSH-2.11.** "No value" is its own entry in the list, distinct from an empty text.
- **DSH-2.12.** Several values can be pasted at once (for example a column copied from a spreadsheet). Ceyx
  says how many were matched and lists the ones not found.
- **DSH-2.13.** A list of values is kept in the memory of the browser tab for the visit; it is not stored.
- **DSH-2.14.** A chosen value that no longer exists (a default of the author, an old address) stays in its
  chip marked "not found", and the panels say so; it is never dropped in silence.

**What the author can set.**

- **DSH-2.15.** A default value. A relative date is a valid default.
- **DSH-2.16.** Required: the panels that depend on it wait, with "choose X", and ask nothing until then.
- **DSH-2.17.** Locked: the reader sees the value but cannot change it.
- **DSH-2.18.** Which panels ignore the filter. A panel that ignores a filter says so in its header.
- **DSH-2.19.** One selection or several; whether "all except" is offered.

**Rules.**

- **DSH-2.20.** No invisible filters. Every filter that changes a number can be seen: in the bar, in the
   chips, in the panel or in the receipt. A filter fixed by the author is listed as fixed.
- **DSH-2.21.** A filter applies to a panel only when the panel's data has that field, as the model defines
   it. Where it does not apply, the panel says "X does not apply here"; it never shows a
   misleading result.
- **DSH-2.22.** A filter of a narrower scope adds to the broader ones. When the two leave nothing, the panel
   says which two filters exclude each other.
- **DSH-2.23.** A change applies at once. A list with several choices applies when it closes. The author can
   switch a heavy dashboard to an "Apply" button.
- **DSH-2.24.** One change, one request: all the panels a change affects travel together (batch of the
   query service, at most 50 per request; more are split).
- **DSH-2.25.** "Reset" returns to the author's default view, not to "no filters". Each filter also resets
   alone.
- **DSH-2.26.** Every change of a filter is one step of undo and of the browser's back (10.4).
- **DSH-2.27.** The permissions of the person are applied by the query service on top of everything. Ceyx
   states that they apply and never lists them.

## DSH-3 The reach of a filter, in view

A person must never wonder which panels a filter touches.

- **DSH-3.1.** While a filter is open or has the focus, the panels it reaches are outlined and the ones it
  does not reach are dimmed. Closing the filter returns everything to normal.
- **DSH-3.2.** A panel that a filter in use does not reach carries a permanent, quiet mark in its header:
  "Region does not apply" (the data has no such field) or "ignores Region" (the author decided).
  The two reasons are always told apart.
- **DSH-3.3.** The mark is a word and an icon, with the dimming as a complement; it never depends on color
  alone, and the panel stays fully readable.
- **DSH-3.4.** The reverse view: the count in a panel's header opens the list of what applies to it and
  what does not, with the reason.
- **DSH-3.5.** In the editor the same view is the interaction map (SEL-2.5), extended to filters: one place to
  see and change which filter reaches which panel.
- **DSH-3.6.** Moving to another dashboard by a link or a drill carries the filters whose field exists
  there; the ones that cannot be carried are listed once, not dropped in silence.

## DSH-4 Chips

One vocabulary for everything that narrows the data. Three kinds, told apart by color, by a
word and by an icon, never by color alone:

| Kind | Comes from |
|---|---|
| Filter | the filter bar |
| Selection | a mark or a cell the person chose (cross-filter, 10.9) |
| Drill | the level the person went down to (TBL-10) |

- **DSH-4.1.** A chip reads as a short phrase: field, relation, values ("Region: North, South +3"; "Channel:
  all except Stores").
- **DSH-4.2.** Clicking a chip edits it; its × removes it. A locked chip has no ×.
- **DSH-4.3.** Order: from the broadest scope to the narrowest, then in the order they were added.
- **DSH-4.4.** Too many for one line: the line scrolls on a phone and folds into "+N" on a computer; nothing
  is hidden without a count.
- **DSH-4.5.** The header of every panel shows how many filters, selections and drill levels apply to it;
  opening it lists them all.

## DSH-5 Parts of a panel

- **DSH-5.1.** Header: title, optional description, the count of what applies, notes of the author, menu.
- **DSH-5.2.** Menu: full screen, show as table, export, "What changed", receipt, copy link. Every chart can
  be shown as a table.
- **DSH-5.3.** The menu shows on pointer over or focus; on touch a "more" button is always visible. All of
  it is reachable by keyboard.
- **DSH-5.4.** The header never pushes the content: its height is fixed per density (10.1).

## DSH-6 States of a panel

| State | What the person sees |
|---|---|
| First load | A skeleton with the shape of the panel's type. Only the first time. |
| Updating | The previous data, slightly dimmed, and a thin progress line. Never blank. |
| Ready | The data. New values enter with a transition (10.4). |
| No results | "No data with these filters", the filters, and one way out. Never drawn as zero. |
| Waiting for a filter | "Choose X to see this panel". No query is made. |
| Partial | The figures that answered, each complete, and in place of each missing one what happened and "Retry". Never rows cut by a limit (PRI-1). |
| Not current | The data, with its "as of" date marked, when it is older than the dashboard's. |
| Error | What happened, what to do, a code for support, "Retry". |

Rules:

- **DSH-6.1.** An answer faster than 200 ms shows no mark at all. After 10 s the panel shows the time passed
  and offers to cancel.
- **DSH-6.2.** A cancelled or abandoned request is dropped by Ceyx, and the query service stops the work
  too (verified in the chapter "Contracts", CON-9.5: Accipiter API-6.2).
- **DSH-6.3.** The error of one panel never affects another panel.
- **DSH-6.4.** Errors use fixed kinds, each with its own text: no permission, the model changed (a field no
  longer exists), time limit, over a limit (with the limit and a way to narrow), service not available, no
  connection. The text
  never contains a query, a value of the data or a technical trace (ERR codes of Ceyx).
- **DSH-6.5.** The size of a panel never changes between states, so nothing on the page moves.
- **DSH-6.6.** A spinner is used only inside a button for a short action; never in a panel.
- **DSH-6.7.** Order of loading: the panels in view first, in reading order; the ones below load when they
  come close to the screen.
- **DSH-6.8.** When a request for several panels fails in part, the panels that got their answer show it;
  only the others show an error.
- **DSH-6.9.** Every state is announced to a screen reader once, without interrupting.

## DSH-7 Freshness

- **DSH-7.1.** The header shows "data as of" (the reference time of the session) and the time zone.
- **DSH-7.2.** "Refresh" opens a new session and asks again for the panels in view.
- **DSH-7.3.** Ceyx refreshes by itself only in screen mode.
- **DSH-7.4.** When the Accipiter session ends while the dashboard is open, Ceyx opens another on the same
  publication (SES-4) and the person notices nothing. When that publication is no longer kept,
  the figures on screen stay, marked with their "data as of", and the next thing the person
  asks updates every panel together with the new moment. Figures of two moments are never
  shown as one.

## DSH-8 The receipt

- **DSH-8.1.** Every result shown has a signed receipt, verified by the Ceyx server before the result
  reaches the browser (8). A result whose receipt cannot be verified is not shown: the panel
  gives an error.
- **DSH-8.2.** The receipt of a panel opens from its menu; the receipt of the dashboard gathers those of all
  its panels in the state on screen.
- **DSH-8.3.** First in plain words: what was asked (metrics and fields by their business names), the
  filters, selections and drill applied, who asked and when, "data as of" and time zone, model
  and its version, what was calculated in Ceyx (PRI-2), number of rows, state of the signature.
- **DSH-8.4.** Technical detail one step further: identifier, signature, key. Copy and download.
- **DSH-8.5.** The receipt travels with exports and with print (SEL-4.3).
- **DSH-8.6.** Any number on screen leads to its receipt: the menu of the panel, or the menu of the value.
- **DSH-8.7.** "Why are these two numbers different?": two receipts can be compared (the one on screen with
  one from a file, from a colleague's link or from "What changed"). Ceyx lists the differences
  in plain words: filters, "data as of", version of the model, person, calculation. It compares
  receipts only; it never shows data of the other person.
- **DSH-8.8.** A receipt from a file can be opened in Ceyx to check its signature (4.1, verify a receipt).
- **DSH-8.9.** The exact fields are fixed in the chapter "Receipt", from the contract of the query service.

## DSH-9 Phone

- **DSH-9.1.** A "Filters" button with a count opens a sheet from the bottom with all filters; the chip row
  is one line that scrolls.
- **DSH-9.2.** The menu of a panel opens as a sheet from the bottom.
- **DSH-9.3.** Touch targets of 44 px (10.1).

## Reference mockup

Reference mockup, reviewed by the maintainer: https://claude.ai/artifact/SBcgYZ7s8Lyeg3PoKNbdvG
