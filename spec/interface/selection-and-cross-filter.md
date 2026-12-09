# 10.9 Selection and cross-filter

What happens when a person chooses marks or cells on a panel. The chips are DSH-4, the states of
a mark VIS-6, the keys VIS-14.5 and TBL-6.10. A selection is kept in `selections` of the view
state (CON-8.2); what the author sets is kept in `cross_filter` of the panel (CON-3) and in
`interactions` of the dashboard (CON-2.3).

## SEL-1 What can be selected

- **SEL-1.1.** Every mark that stands for a member of a field is a source: bars, points, slices,
  legend entries of a field, regions and points of a map, rows of a ranking; and the cells and
  headers of tables and pivot tables. What is not a member is SEL-1.8.
- **SEL-1.2.** One click or touch selects; a later click on the same mark clears it (SEL-1.6
  says when a second click is a double click instead). Several marks are chosen with the
  modifier key: Ctrl on Windows and Linux, Command on macOS; Shift and a click takes every mark
  from the last one chosen to this one, in the order drawn. A range is dragged on a date axis
  (VIS-10.1); an area is drawn freehand on scatter charts and maps; "all except" is in the menu
  of a mark. Each of these has a way with single clicks or taps and with the keyboard (DSG-5.9):
  a "Select several" button for the modifier key, a first and a last mark or "From… To…" for a
  range, and "select the marks in view" with add and remove per mark for an area.
- **SEL-1.3.** A click on a legend entry of a field selects, like a mark. Hiding a series is a
  separate control (an eye), which changes only the drawing and asks nothing.
- **SEL-1.4.** "No value" is a member that can be selected, named "(no value)" as in DSH-2.11.
- **SEL-1.5.** A cell of a pivot table selects its row member and its column member as one act,
  undone together.
- **SEL-1.6.** When a request is sent. The screen marks a selection at once (SEL-4.4). Its
  request is sent 300 ms (`delay.rest`, DSG-5.10) after the click; a second click on the same
  mark within those 300 ms is a double click, which sends only the drill (TBL-10.2) and no
  selection. Where the mark cannot drill, the request is sent at once. While the modifier key is
  held, or "Select several" is on, Ceyx asks once, on release or on "Done". A request that a
  newer one replaces is cancelled (CON-9.5).
- **SEL-1.7.** A selection of more members than the limit [Default: 1 000] is refused with the
  limit (`CYX_VIEW_SELECTION_TOO_LARGE`, CON-8), and a range or a filter is offered.
- **SEL-1.8.** A mark that is not a member of a field is not a source of cross-filter: "Other",
  the count of the rest ("and N more"), a total or a subtotal, and the series or legend entry of
  a metric. "Other" and "and N more" offer "show these members", which opens the table view. A
  click on the legend entry of a metric emphasizes that metric and asks nothing.
- **SEL-1.9.** The three forms of a selection, as `selections` of CON-8.2 holds them: members of
  a field (or "all except" them); a range of one field, dates or numbers, with its two ends,
  closed on dates and numbers and half-open on instants as DSH-2.30 says; and a box, which is
  two ranges, one per field (the two axes of a scatter chart, or latitude and longitude on a
  map, MAP-7). A freehand area selects the members drawn inside it, as members, within SEL-1.7;
  where the points are not members (a map of points without a "by" field) only the box is
  offered. A range chip reads "Date: 1 to 15 Mar 2026"; a box chip names both fields.

## SEL-2 How selections combine

- **SEL-2.1.** Members of one field add (or); different fields intersect (and). The same field
  chosen in two panels is one selection and one chip. In the Compare mode there are two sides,
  A and B (`group`, CON-8.2): this rule holds inside each side.
- **SEL-2.2.** A selection joins the filters in scope by "and" (DSH-2.22). One that the filters
  make impossible is marked "no longer applies" on its chip and offered for removal; a panel
  left empty by a selection says so and offers to remove it.
- **SEL-2.3.** Between panels of different datasets a selection applies where the same field
  exists, matched by the model's stable identifier (by name while the model has none, CON-3.2).
  A panel it does not reach says so (DSH-3.2).
- **SEL-2.4.** Every panel whose "by" or "split by" field is the selected field behaves as a
  source, whichever panel the person clicked: it keeps all its members and emphasizes the chosen
  ones (VIS-6.1); it is never filtered by that selection. Every other panel the selection
  reaches is filtered, or shows the mode of SEL-3.4.
- **SEL-2.5.** The author may mark a panel as not sending, as not receiving, or change which
  panels a panel reaches (`cross_filter`, CON-3; `interactions`, CON-2.3). The defaults are
  automatic: every panel sends to and receives from the panels of its tab that have the field.
  The editor shows it as a map (EDT-11).

## SEL-3 The three modes

- **SEL-3.1.** Every figure in every mode is the answer of its own query, with its receipt: one
  for everything, one per selection or side. Ceyx never splits a figure or estimates a part.
- **SEL-3.2.** Highlight draws the selection as a second mark beside the whole, never as a
  portion inside it, unless the panel is one of parts of a whole as CHT-1.4 defines it.
- **SEL-3.3.** In Highlight and Compare the axes keep their scale, so the person compares
  against the same ruler (VIS-2.11).
- **SEL-3.4.** The reader chooses among exactly these three modes (`mode`, CON-8.2); the author
  sets the one the dashboard starts in (`interactions`, CON-2.3):

| Mode | The other panels show |
|---|---|
| Filter (default) | Only the selection |
| Highlight | Their figures for everything, dimmed (VIS-6.1), and the figures for the selection, as two marks compared |
| Compare | Two sides, A and B, each a selection of its own, drawn next to each other, each with its figures |

- **SEL-3.5.** Compare. The first selection is side A. "Compare with…" starts side B; while it
  is on, what the person selects goes to B. Each chip carries the letter of its side, and each
  panel labels its two marks or columns "A" and "B" with the phrase of the chip. There are never
  more than two sides. The difference and the percentage difference between A and B may be
  shown, marked "calculated in Ceyx" (PRI-2). Leaving the mode keeps side A as the selection
  and removes B, as one step of undo.

## SEL-4 Where a selection shows and how long it lasts

- **SEL-4.1.** One chip per selection (DSH-4.6). Pointing at a chip, or giving it the focus,
  outlines the panels it reaches (DSH-3.1).
- **SEL-4.2.** "Keep as filter" turns a selection into a value of the dashboard's filter on that
  field, when the dashboard has one and it is not locked; it then follows the filter's scope and
  travels in personal views.
- **SEL-4.3.** A selection is one step of undo and of the browser's back, and is cleared by
  "Reset" (DSH-2.25). It travels in the address, in personal views, in exports and in print, and
  is listed in the receipt of each figure it changed (RCT-3).
- **SEL-4.4.** Within 100 ms of the click the chosen marks are emphasized (PRF-1); nothing else
  is promised in that time. The panels reached show "Updating" only as DSH-6.1 says. Only they
  ask again, in one call (CON-9.3), when SEL-1.6 says. A combination already asked in this
  opening is shown again from the memory of the browser tab, as DSH-6.12 allows, never from
  storage.
- **SEL-4.5.** On a public link selections are allowed (CON-8.8), on fields of the pinned
  version only and in any of the three modes. "Keep as filter" follows SEL-4.2. A state that
  names another field is refused (`CYX_VIEW_NOT_ALLOWED`).

## SEL-5 For everyone

- **SEL-5.1.** Never by color alone: the selection has an outline and the rest is dimmed
  (VIS-6.1, DSG-6.2).
- **SEL-5.2.** Keyboard. In a chart the keys are those of VIS-14.5, in a table those of
  TBL-6.10. Space selects the mark or cell with the focus and clears the others; while "Select
  several" is on (SEL-1.2), Space adds it or removes it and nothing is asked until "Done"; Shift
  with an arrow extends a range. A change is announced once, as DSH-6.10 says.
- **SEL-5.3.** Touch: a long press, or the "Select several" button (DSG-5.9), starts a selection
  of several; a bar at the bottom offers Filter, Highlight, Compare, Exclude and Drill down. The
  bar never covers the mark that has the focus (DSG-5.7).

## SEL-6 Waiting for the model

- **SEL-6.1.** Selecting by a range of the values of a metric is not offered until the model can
  filter on the result of a metric (RDM-5.6).

## Errors

This chapter defines no error code of its own. Its rules name these failures, whose codes are
defined in chapter 11.4 with the view state.

| Failure | Code | Class | Defined in | Rule |
|---|---|---|---|---|
| A selection with more members than the limit | `CYX_VIEW_SELECTION_TOO_LARGE` | `limit` | 11.4 | SEL-1.7 |
| A selection on a field the version does not have, or one a public link may not set | `CYX_VIEW_NOT_ALLOWED` | `not_allowed` | 11.4 | SEL-4.5 |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | One click on a bar that can drill | Bar emphasized within 100 ms; one call sent 300 ms later | SEL-1.6, SEL-4.4 |
| 2 | Two clicks on that bar 200 ms apart | No selection request; one drill request | SEL-1.6 |
| 3 | Two clicks on that bar 600 ms apart | Selected, then cleared | SEL-1.2 |
| 4 | Five bars chosen holding Ctrl (Command on macOS) | Marked one by one; one call on release | SEL-1.6 |
| 5 | The same five through "Select several" and "Done", no modifier key | Same view state as case 4 | SEL-1.2 |
| 6 | 1 001 cells selected | Refused, `CYX_VIEW_SELECTION_TOO_LARGE`, with 1 000; a range or a filter offered | SEL-1.7 |
| 7 | A click on "Other", on "and 37 more", on a total row | No selection; the first two offer "show these members" | SEL-1.8 |
| 8 | A click on the legend entry of a metric | That metric emphasized; no query | SEL-1.8 |
| 9 | A range dragged on a date axis, 1 to 15 March, then "Filter" | One `selections` entry of the range form; chip "Date: 1 to 15 Mar 2026" | SEL-1.9 |
| 10 | Region "North" selected in one of two panels by Region | Both keep all regions and emphasize North; a third panel by Product is filtered | SEL-2.4 |
| 11 | Highlight on a panel of distinct customers | Two marks side by side, not a portion inside the whole | SEL-3.2 |
| 12 | Compare: A = North, then "Compare with…" South | Two chips "A" and "B"; each panel shows two figures, each with its own receipt | SEL-3.5, SEL-3.1 |
| 13 | A public address with a selection on a field of the pinned version; another on a field it lacks | Applied; refused with `CYX_VIEW_NOT_ALLOWED` | SEL-4.5 |
| 14 | Space; Space with "Select several" on; Shift+Right | Select one; add one; extend the range; each announced once | SEL-5.2 |
| 15 | A selection made, then the same one again after clearing | The second time no call: shown from the memory of the tab | SEL-4.4 |
