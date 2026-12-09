# 10.9 Selection and cross-filter

What happens when a person chooses marks or cells on a panel. The chips are 10.5, the states of
a mark 10.6, the contract fields CON-3 (`cross_filter`) and CON-8 (`selections`).

## SEL-1 What can be selected

- **SEL-1.1.** Every mark of every chart is a source: bars, points, slices, legend entries, regions and
  points of a map, rows of a ranking; and the cells and headers of tables and pivot tables.
- **SEL-1.2.** One click or touch selects; a second click on the same mark clears it. Several marks with
  the modifier key; a range dragged on a date axis (10.6); a freehand area on scatter charts and
  maps; and "all except" from the menu of a mark.
- **SEL-1.3.** A click on a legend entry selects, like a mark. Hiding a series is a separate control (an
  eye), which changes only the drawing and asks nothing.
- **SEL-1.4.** "No value" is a member that can be selected, with a clear name.
- **SEL-1.5.** A cell of a pivot table selects its row member and its column member as one act, undone
  together.
- **SEL-1.6.** While the modifier key is held the screen marks the selection at once and Ceyx asks once,
  on release; requests it replaces are cancelled (CON-9.5).
- **SEL-1.7.** A selection larger than the limit [Default: 1 000 members] is refused with the limit, and
  a range or a filter is offered.

## SEL-2 How selections combine

- **SEL-2.1.** Members of one field add (or); different fields intersect (and). The same field chosen in
  two panels is one selection and one chip.
- **SEL-2.2.** A selection joins the filters in scope by "and" (DSH-2.22). One that the filters make
  impossible is marked "no longer applies" on its chip and offered for removal; a panel left
  empty by a selection says so and offers to remove it.
- **SEL-2.3.** Between panels of different datasets a selection applies where the same field exists,
  matched by the model's stable identifier (by name while the model has none, CON-3.2). A panel
  it does not reach says so (DSH-3.2).
- **SEL-2.4.** The source panel keeps all its members and emphasizes the chosen ones (10.6); it is never
  filtered by its own selection.
- **SEL-2.5.** The author may mark a panel as not sending, as not receiving, or change which panels a
  panel reaches; the defaults are automatic (every panel sends to and receives from the panels
  of its tab that have the field). The editor shows it as a map (EDT-11).

## SEL-3 The three modes

The reader chooses the mode; the author sets the one the dashboard starts in.

| Mode | The other panels show |
|---|---|
| Filter (default) | Only the selection |
| Highlight | Their figures for everything, dimmed, and the figures for the selection, as two marks compared |
| Compare | Two selections side by side, each with its figures |

- **SEL-3.1.** Every figure in every mode is the answer of its own query, with its receipt: one for
  everything, one per selection. Ceyx never splits a figure or estimates a part.
- **SEL-3.2.** Highlight draws the selection as a second mark beside the whole, never as a portion inside
  it, unless the catalog says the metric adds up (CHT-1.4).
- **SEL-3.3.** In Highlight and Compare the axes keep their scale, so the person compares against the
  same ruler (VIS-2.11).

## SEL-4 Where a selection shows and how long it lasts

- **SEL-4.1.** One chip per selection (DSH-4). Pointing at a chip outlines the panels it reaches.
- **SEL-4.2.** "Keep as filter" turns a selection into a value of the dashboard's filter on that field,
  when the dashboard has one; it then follows the filter's scope and travels in personal views.
- **SEL-4.3.** A selection is one step of undo and of the browser's back, and is cleared by "Reset". It
  travels in the address, in personal views, in exports and in print, and is listed in the
  receipt of each figure it changed (DSH-8.3).
- **SEL-4.4.** The screen reacts in under 100 ms (speed target of 4.1): the marks are emphasized at once
  and the panels reached go to "updating". Only they ask again, in one call (CON-9.3).
  Combinations already asked in the visit are shown again from the memory of the browser tab,
  never from storage.
- **SEL-4.5.** On a public link the server accepts a selection only on fields of the pinned version
  (CON-8.8).

## SEL-5 For everyone

- **SEL-5.1.** Never by color alone: the selection has an outline, the rest is dimmed (VIS-6).
- **SEL-5.2.** Keyboard: the arrows move between marks, Space selects, with the modifier key for several;
  each change is announced once.
- **SEL-5.3.** Touch: a long press starts a selection of several; a bar at the bottom offers Filter,
  Highlight, Compare, Exclude and Drill down.

Waiting for the model: selecting by a range of the values of a metric.
