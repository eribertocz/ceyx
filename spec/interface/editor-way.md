# 10.8 The dashboard editor (third part): the way of building

The third part of 10.8, split from `interface/editor.md` only for length (CNV-1). It says how a
dashboard is built from the first question to the finished arrangement. Its rules build on the
first two parts; the identifiers continue. Every step is an edit operation that already exists
(EDT-25); what the contracts still lack is listed at the end.

## EDT-26 The way of building

- **EDT-26.1.** **One object, three distances.** There is one thing to build, the dashboard, and
  nothing to assemble first: no separate charts, sheets or pages that are later put together. A
  panel is born in its dashboard and is seen at three distances, each with one key (EDT-7.12): the
  whole tab (`0`), the reader's size (`1`) and the panel alone, in the workshop (`2`, EDT-27). It
  is the same panel, the same data and the same definition at the three.
- **EDT-26.2.** **It starts from a question, never from a blank page.** The empty canvas (EDT-3.1)
  shows the box of "add by typing" (EDT-4.5) with focus, and under it "from a metric" (EDT-3.3),
  the patterns (EDT-3.2) and "what exists" (EDT-28). The first panel is one sentence or one
  choice away.
- **EDT-26.3.** **Nothing is built twice.** Every panel the author may see, in any dashboard, is a
  source for a new one, without anybody having saved it for that purpose (EDT-28).
- **EDT-26.4.** **The arrangement is Ceyx's work until the author takes it.** A panel added finds
  its place and size (CON-5.4); the others make room (EDT-7.3); "Arrange" proposes whole
  arrangements (EDT-29); tablet and phone follow by themselves (EDT-18). The author changes what
  they want and nothing else.
- **EDT-26.5.** **Every answer suggests the next question.** From a panel or from one of its marks
  the author asks the next question in one step, and the answer is a new panel beside it
  (EDT-30). Analysis leaves a trail of panels, not a memory of clicks.
- **EDT-26.6.** **Fixed rules, no assistant.** Everything of this chapter is decided by the rules
  written here: the same draft, catalog, language and rules version give the same proposal, the
  same order and the same panel. Nothing is guessed and nothing is learned from use (EDT-24).
- **EDT-26.7.** Every action of this chapter has a button and a keyboard path (EDT-7.11, DSG-5.9)
  and is undone with one step (EDT-20.2).
- **EDT-26.8.** **Ease is measured, not claimed.** Each task below is done within its number of
  actions, from its starting state, and an end-to-end test does it and counts them; a change of
  the editor that needs more actions fails that test. An action is a click, a tap, a key or a
  key chord, or one text typed in one box; moving the pointer, scrolling and the keys that only
  move the focus are not counted. Every task is also done with the keyboard alone (EDT-26.7).

  | # | Starting state | Task | Actions at most |
  |---|---|---|---|
  | 1 | A new empty dashboard; the catalog has the metric Sales and the field Region | A panel of Sales by Region (EDT-26.2, EDT-4.5) | 2 |
  | 2 | A panel selected on the canvas | Its workshop open (EDT-27.1) | 1 |
  | 3 | The workshop of a bar chart | Values shown on the bars (EDT-27.23) | 2 |
  | 4 | A panel reached by the dashboard filter Region, selected on the canvas | The filter no longer reaches it (EDT-27.11) | 3 |
  | 5 | A table of customers selected on the canvas; a detail tab that receives Customer | A row opens that tab in a window (EDT-15.12) | 6 |
  | 6 | The workshop of a bar chart whose row of alternatives offers the table | The reader may switch between bar and table (EDT-27.22) | 2 |
  | 7 | The workshop of any panel | Any option of it found by its name (EDT-27.21) | 3 |
  | 8 | Any change just made | It is undone (EDT-20.2) | 1 |

## EDT-27 The workshop: the panel alone

- **EDT-27.1.** **Opening.** A double click on a panel, the button "Work on it" of its small bar
  (EDT-7.4) or the key `2` opens the selected panel in the workshop: the panel grows from its
  place to take the canvas, with the motion of VIS-12. Escape, the button "Back to the dashboard"
  or the key `1` return it to its place, and focus returns to the panel. Opening and closing
  change nothing in the draft (EDT-25.2). A double click on a text that is edited where it is
  (EDT-7.2) edits that text and opens nothing. The workshop opens for the types that have
  places (CHT-2.5, MAP-2.3); for the others, and with several panels selected, "Work on it" is
  dimmed with the reason (DSG-6.2).
- **EDT-27.2.** **The places around the chart.** The places of the type (CHT-2.5) are drawn beside
  the chart: the value places at its left, "By" under it, "Split by" and the small multiples at
  its right, the panel filters above it. Each shows its items as chips, says what it accepts
  (CHT-3.1) and takes an item by dragging, by its "+" button or by Enter on a catalog item
  (EDT-5.1). They are the same places Properties lists under Data; both stay in step.
- **EDT-27.3.** **Same figures.** The panel in the workshop is the panel of the dashboard: the
  filters, choices and selections that reach it keep applying, and the filter bar stays in view
  with the ones that reach it outlined (EDT-10.2). No figure differs from the one the dashboard
  shows.
- **EDT-27.4.** **Two sizes.** The workshop shows the panel either large or "at its size in the
  dashboard", the exact box of its placement; the author switches with one button. The states and
  size classes of EDT-7.10 are offered here too.
- **EDT-27.5.** **Alternatives in view.** The fitting types of EDT-5.3 are a row under the chart.
  An alternative whose queries are the ones the panel already made (CHT-4) is drawn with that
  result; any other shows its icon and name, and asks its data only when chosen. No alternative
  is drawn with sample data (EDT-1.5).
- **EDT-27.6.** **Before and after.** "Compare with how it was" shows, side by side, the panel as
  it was when the workshop opened and as it is now, each with its own query and receipt. "Leave
  it as it was" undoes every change made since the workshop opened, as one step of undo.
- **EDT-27.7.** **Without leaving.** "Previous panel" and "Next panel" move through the panels of
  the tab in reading order; a new panel can be started in the workshop and is placed by CON-5.4
  when the author returns.
- **EDT-27.8.** **Keyboard.** F6 walks the parts in this order: editor bar, Add, the places, the
  chart, the alternatives, "For the reader", Properties. Inside the places, the arrows move
  between places and chips; Delete removes the chip in focus; Alt+Shift+Arrows moves it to the next place that
  accepts it. Every change is announced with the place and the item (DSH-6.10).
- **EDT-27.9.** The workshop needs a computer (EDT-1.7). It keeps every function at 400 % zoom:
  the places then stack above the chart, in the order of EDT-27.2.
- **EDT-27.10.** **One rule of place.** What belongs to the panel alone is set in the workshop;
  what joins it to other panels is set on the dashboard. The workshop holds every option of the
  panel body (CON-3.9) and what the dashboard holds about this panel only: no such option needs
  the canvas. It has four parts, and nothing else: the places (EDT-27.2) for Data, the chart
  itself for what is edited where it is (EDT-7.2) and for notes (EDT-19.4), "For the reader"
  (EDT-27.11) for Behavior, and Properties with its groups Data and Look (EDT-8.4). In the
  workshop the group Behavior of Properties is "For the reader"; on the canvas it stays in
  Properties, with the same options.
- **EDT-27.11.** **"For the reader".** Under the alternatives, a row of cards says what a reader
  can do with this panel and what reaches it. The list is closed and in this order; a card the
  type does not have (capabilities, CON-3.1) is absent, and every other card is in view even
  when its option is off:

  | Card | What the author sets | Kept in |
  |---|---|---|
  | Filters | For each filter of the dashboard, in the order of the bar, the switch "Reaches this panel"; the panel's own filters, the same ones the place above the chart holds | The scope of the filter (`add`, `remove`, CON-2.16); `data.filters` |
  | Selection | "Choosing here filters the others" and "The others filter it"; and the list of the other panels of the dashboard, by tab, each with the two switches and, per tab, "All" and "None": the whole of what this panel sends and receives in one list, never pair by pair in another mode | `behavior.cross_filter`; `interactions.cross_filter` |
  | Drill | How it opens (in place, beside, as a tree, a detail tab, in a window (EDT-15.5), another dashboard) and, for the last three, the target; whether one click drills; whether a drill filters the dashboard (TBL-10.8). The path itself is the row "Then" (EDT-27.17) | `behavior.drill`; `interactions.drill_targets` |
  | Detail window | Up to three more values and the small panel (EDT-15) | `behavior.detail_window` |
  | The reader may change | Of the changes of DSH-10.2, the ones the author decides: the date level and the type, each free or fixed; the fields offered for "break down by" (TBL-9.3) and to add; moving the fields of a pivot table. And the choices (EDT-12) that sit in this panel or act on it; a new one is born with this panel as its target | `reader_may` (CON-3.22); `choices` (CON-2.17) |

- **EDT-27.12.** **Each card says its state** in one phrase, without being opened ("Drill:
  Region, then City; opens beside"; "5 of 6 filters reach it"; "Selection: off"). Opening a card
  shows its options beside the chart, never over it; a change redraws the chart at once
  (EDT-5.5) and is one step of undo. A filter that cannot reach the datasets of the panel (CON-2.6)
  says so in its row and has no switch; a required one (EDT-10.3) says that the panel will wait
  for its value.
- **EDT-27.13.** **Try it.** The switch "Try as a reader" makes the chart of the workshop answer
  as the reader's does: detail window, selection, drill, exploring and choices. What the author
  does while trying is a view state of the workshop alone: it changes nothing in the draft
  (EDT-25.2), and it is dropped when the switch goes off or the workshop closes. A drill that
  opens a detail tab or another dashboard does not leave the workshop: it says where it would
  go and what it would carry ("Opens the tab Orders with Region: North"). A drill that opens
  in a window opens the window itself (EDT-15.12). Every figure seen
  while trying is its own query with its receipt (EDT-27.3). With the switch off, the pointer
  and the keys edit.
- **EDT-27.14.** **Shown here, set on the dashboard.** What joins this panel to other panels, or
  is seen only among them, is never changed in the workshop. The closed list: its placement,
  size, lock and tab, and the arrangements of tablet and phone (EDT-7, EDT-18); its condition
  (EDT-13); the relations with named panels, which are the sets that drill
  together and the linked scales (EDT-11); the level, the default values and the
  cascades of a dashboard filter (EDT-10.3); the other targets of a choice. Those that touch
  this panel are listed under "In the dashboard", after the cards, each as one line with its
  state ("Shown only on a computer"; "Shares its scale with 2 panels") and the action "See on
  the dashboard", which closes the workshop with the panel selected and the matching mode or
  properties open. A line with nothing to say is absent.
- **EDT-27.15.** **Never an option of a panel.** The theme, the density, the palette and the
  colors by member (EDT-16.1, EDT-16.2), the mode of cross-filter readers start in and the
  "Apply" button (EDT-11.2), the navigation (EDT-9.2) and the views (EDT-14.3) belong to the
  whole dashboard: they are in the dashboard's properties and are neither set nor listed in the
  workshop.
- **EDT-27.16.** **A linked panel.** For a linked library panel the places, the cards and
  Properties show the options of the body as they are, locked, with the two actions of EDT-6.3.
  What the dashboard holds stays open (CON-3.8): the title, the switch "Reaches this panel",
  the target of a drill and the choices. "Try as a reader" works as for any panel.
- **EDT-27.17.** **The drill is built where the field is.** Under the place "By", a row "Then"
  holds the path of the drill as chips, in order: a field dropped there, added with its "+" or
  with Enter becomes the next level; its "+" lists the fields the catalog says can be combined,
  in the order of the catalog, and the chart shows at once that its marks can go down
  (TBL-9.11). Dragging a chip reorders the path; Delete removes the level. The row is the path
  of the card "Drill", which keeps only how the drill opens; both stay in step. Only fields the
  catalog says can be combined are accepted (TBL-10.3). A type without drill has no row.
- **EDT-27.18.** **Nothing needs to be set.** A panel whose cards were never opened behaves by
  the defaults of the rules each card names, and each card says that default in its phrase. A
  card holds at most what fits without scrolling at the reader's size of the editor; every
  option is a switch or a choice from a list, with its effect in view on the chart (EDT-27.12),
  and none is typed. An option changed from its default carries the mark and "return to
  default" of EDT-8.2.
- **EDT-27.19.** **The question in words.** Above the chart the workshop states, in one sentence
  made by a fixed template of the text catalog (ENG-3.17), what the panel asks: its metrics, the
  field it is seen by, the levels of its drill, its own filters, and the filters of the
  dashboard that reach it with the value each has now ("Sales by Region, then City; only
  Beverages; Date: this year; Channel does not reach it"). Each part of the sentence is a
  button that goes to the place, the row or the card that sets it. The sentence changes with
  every change, and is the same for the same definition and view state (EDT-26.6).
- **EDT-27.20.** **Why it is empty.** A panel with the state "No results" (DSH-6) offers "Why is
  it empty?". Ceyx then asks the panel's query again without one of the things that narrow it,
  one at a time: first the panel's own filters, then the filters of the dashboard from the
  narrowest scope to the broadest (DSH-4.3), at most ten in all, and stops at the first that
  brings a result. It names it ("Without Channel: Web there is data") and offers to go to it;
  when none alone brings a result it says that more than one together leaves the panel empty.
  Each of these is an ordinary query with its receipt and its cost (EDT-5.6); no figure of them
  is shown, only whether there is data, and nothing changes in the draft or in the filters.
- **EDT-27.21.** **Find an option.** One box in the workshop finds
  any option of the panel by the name the text catalog gives it in the language of the
  interface: the options of the places, of the cards and of Properties, in that order, and
  those of EDT-27.14 with the action "See on the dashboard". Choosing a result opens its place
  with focus on the option. An option the type does not have is not found; nothing outside the
  panel is searched. While the workshop is open the command palette (NAV-10) lists the same
  options, so no new key is needed.
- **EDT-27.22.** **One gesture gives the reader a choice.** Every alternative of the row
  (EDT-27.5) and every chip of a place has the action "Let the reader choose". On an
  alternative it makes a choice of type (EDT-12.3) between the type of the panel and that
  alternative, and each further alternative marked joins it; on a chip it opens the list of
  the metrics or fields that can take its place (EDT-12.5) and makes a choice of them, or, on
  a date field, of its levels. The choice is born with this panel as its only target, sits in
  its header (EDT-12.6) and is seen at once on the chart of the workshop. Taking the mark off
  the last alternative, or the last option off the list, removes the choice. Each of these is
  one edit (`add_choice`, `set_choice`, `remove_choice`) and one step of undo; the card "The
  reader may change" lists the same choices.
- **EDT-27.23.** **The look is changed on the part.** A click on a part of the chart (the
  title, an axis, the legend, a series or one of its marks, the value labels, a reference
  value, a note) selects that part and opens, beside it and never over the marks, a small bar
  with the options of that part and nothing else. Each option is a switch or a choice whose
  effect is seen at once; a text is edited where it is (EDT-7.2). Escape closes the bar; with
  the keyboard, Enter on the chart walks its parts in the order of EDT-27.24 (EDT-7.12).
- **EDT-27.24.** **The same parts in Properties.** The group Look of Properties has one section
  per part, with the names the parts have on the chart, in this order, each saying its state in
  one phrase and holding the same options as its bar; a part the type does not have is absent.
  Pointing at a section, or giving it focus, outlines its part on the chart, and selecting a
  part on the chart opens its section. The sections, like the cards of EDT-27.11, start closed
  and one is open at a time, so nothing is shown at once but the phrases; a section or a card
  with a changed option carries the mark of EDT-27.18 while closed. The closed list:

  | Part | What the author decides | Kept in |
  |---|---|---|
  | Title | Title, subtitle, description (VIS-1.1) | `title`, `subtitle`, `description` |
  | Values axis | Its name; thousands or millions and decimals (EDT-5.9); the scale and the cut axis where the type has them (CHT-7.2, VIS-2.12) | The `label`, `short` and `decimals` of the item; `options` (CON-38.4) |
  | Categories axis | Its name; the order and the limit; how many are shown and whether the rest scroll; the orientation; the date level | `data.order`, `data.limit`; `options` (CON-38.4); `date_level` |
  | Series | Grouped, stacked or to 100 %, and the shape of the type; the color of each member, a slot of the palette, for the whole dashboard (EDT-16.2) | `options` (CON-38.4); `member_colors` of the dashboard |
  | Value labels | The selected ones or all (VIS-7.2) | `options.value_labels` |
  | Reference values | Each one: its name, a metric or a constant (VIS-11) | `data.reference_values` |
  | Format by value | The rules of EDT-16.3 | `look.format_rules` |
  | When small | What hides first (LAY-1.4); the sentence for "no results" | `look.hide_order`, `look.empty_text` |

- **EDT-27.25.** **What is not an option.** The place of the legend, the grid, the thickness of
  lines, the width and corners of bars, the typefaces, the sizes and any color outside the
  palette are decided by the rules of 10.6 and the design system, the same for every panel, and
  are offered nowhere (EDT-8.2). A color is chosen among the slots of the palette, each shown
  with its name; no color code is typed (CON-3.4). The search of EDT-27.21 answers one of these
  with the sentence that says who decides it, so the author does not look for it twice.
- **EDT-27.26.** **The range bar.** For a chart on a time axis the author may turn on "Range
  bar": a thin drawing of the whole series under the axis, with two handles. Moving a handle or
  the window between them is looking closer (VIS-10.2): it changes no data and no other panel,
  asks nothing, is kept in the view state and is returned by the same action. The bar is one
  tab stop: the arrows move the window, Shift with the arrows moves one handle, Home and End
  go to the ends, and the range is announced (DSH-6.10). It is among the parts that hide when
  the panel is small (LAY-1.4). It needs the addition listed below.

## EDT-28 What exists is the source

- **EDT-28.1.** **A fourth list.** "Add" holds a fourth list, "Existing" (EDT-2.1): the panels of
  every dashboard and every library panel the author may view (PRI-8). It is searched with the
  search of the library (CON-16.5): by the title of the panel, the name of its dashboard and the
  names of the metrics and fields it uses, with the silence of CON-16.15. Results are grouped by
  dashboard, library panels first, in the order `changed` of CON-16.4.
- **EDT-28.2.** **What a result shows.** The icon of its type, its title, its metrics and fields
  as chips, its dashboard and who published it and when. The panel itself is drawn, with the
  author's identity and its receipt, only for the result in focus or under the pointer after
  `delay.rest` (DSG-5.10): one query at a time, never one per result. Only published versions are
  listed, and the author's own drafts.
- **EDT-28.3.** **From the catalog too.** "Where is it used" (EDT-4.6) lists, after the panels of
  this dashboard, the panels of the other dashboards the author may view that use the item; each
  can be taken like a result of "Existing". An author who picks a metric sees first how it was
  already shown.
- **EDT-28.4.** **Taking a panel.** A result is added by dragging it to the canvas or with Enter,
  like a catalog item (EDT-5.1). It arrives as a **copy**: independent, and it remembers its
  origin (EDT-28.6). A library panel offers linked or copy as EDT-6.2 says. Pasting a panel
  copied in another dashboard (EDT-7.5) is the same act with the same result.
- **EDT-28.5.** **The same one in both.** For a panel that is not yet a library panel, "Use the
  same one in both" is offered when the author has "Edit" on the dashboard it comes from and the
  action `library` on a folder: the panel becomes a library panel (`save_library_panel`) and both
  dashboards link to it (EDT-6.3), each by an edit of its draft. The author is told, before
  accepting, that the other dashboard changes when its draft is published. Without those
  permissions only the copy is offered, and nothing says why.
- **EDT-28.6.** **A copy remembers its origin:** the entry it came from, the panel, the published
  version taken and the identity of the body taken (CON-1.5). The origin belongs to the dashboard,
  not to the panel body. A copy taken from a draft, a panel duplicated inside its dashboard and a
  dashboard duplicated whole (EDT-3.4) carry no origin of their own; a duplicate keeps the origin
  its source had.
- **EDT-28.7.** **When the original changes.** When the editor opens a draft, it reads once the
  last published version of each origin. A copy whose original now has another body carries the
  mark "The original changed" in the canvas and in the structure, and offers:
  1. **See the difference:** the summary of changes (CON-7) between the body taken and the body
     of today; when the copy was changed too, the three versions (CON-7.4), with the body taken
     as the base.
  2. **Take the change:** the body of today replaces the copy's, as one step of undo. The title,
     the placement and everything the dashboard holds outside the body stay (CON-3.8). When the
     copy was changed too, the author is told first which of their changes are replaced.
  3. **Keep mine:** the mark goes, until the original changes again.
  4. **Forget the origin:** the copy is on its own from then on.
  Only authors see the mark; it is not a finding of the check and never blocks publishing.
- **EDT-28.8.** **Silent.** An origin the author may no longer view, one that no longer exists
  and one whose panel was removed look the same: no mark, no offer, and the copy keeps working
  (PRI-8). An original that Delivery does not hand over whole to this author (CON-1.25) is not
  compared.
- **EDT-28.9.** **From copies to one.** For a copy whose body still equals its original's, the
  editor offers "Make them one": the act of EDT-28.5. So panels that were copied and pasted for
  months become one linked panel in one step, and nobody had to plan it.
- **EDT-28.10.** Taking a panel never takes data: a copy is a definition, queried again with the
  author's identity (PRI-4, PRI-14). An item of the copy outside the author's catalog is a broken
  reference like any other (EDT-5.10).

## EDT-29 The arrangement

- **EDT-29.1.** **"Arrange"** proposes up to three arrangements of the open tab. Each is shown as
  a small drawing of the tab (boxes with the icon of the type and the title, no figures); the one
  in focus or under the pointer is previewed on the canvas with the real panels and the motion of
  VIS-12. Accepting one is one edit of `place_panel` operations and one step of undo; leaving
  changes nothing.
- **EDT-29.2.** **Common rules.** A proposal moves and resizes only the panels placed directly in
  the tab; a container moves as one panel and keeps its inside. A locked panel (EDT-7.9) keeps
  its box. Panels are placed one after another, in the order the proposal gives, at the first
  free gap of CON-5.4 on a tab that holds only the locked panels. No panel goes under the minimum
  of its type (LAY-1.12). The arrangements by hand of tablet and phone (EDT-18.2) are not
  touched.
- **EDT-29.3.** **"Tidy up":** every panel keeps its reading order and its size. Gaps close.
- **EDT-29.4.** **"By kind":** offered when every panel that is not locked is a chart of CHT-2.5
  or a map. The order is by group, and inside a group the reading order of today:
  1. `kpi` and `bullet`. The KPI cards share rows of at most six: with `k` cards in a row each is
     `24 ÷ k` columns wide, rounded down, and the columns left over go one each to the first
     cards; all take the suggested height.
  2. The panels whose first "By" is a time field, at 24 columns and their suggested height.
  3. Every other chart and the maps, at 12 columns and their suggested height; the last one takes
     24 columns when it would be alone in its row.
  4. `table` and `pivot`, at 24 columns and their suggested height.
- **EDT-29.5.** **"Main and side":** offered when exactly one panel is selected and the tab has
  two to seven panels that are not locked. The selected panel takes columns 1 to 16; the others
  take columns 17 to 24, one under another in reading order, each at the suggested height of its
  type, or its minimum width when that is more than 8 columns, in which case this proposal is not
  offered. The selected panel is as high as the others together, and at least its suggested
  height.
- **EDT-29.6.** A proposal equal to the arrangement of today, or to a proposal listed before it,
  is not offered. The order of the list is the order of these rules. When none is left, "Arrange"
  says the tab is already tidy.
- **EDT-29.7.** **As it grows.** Adding the first panels follows the same order: a KPI card added
  to a tab is placed after the last KPI card when the gap beside it is free, else by CON-5.4. No
  operation moves a panel the author placed by hand without being asked (CON-5.4).

## EDT-30 The next question

- **EDT-30.1.** A panel, and each of its marks (a bar, a point, a slice, a cell, a row), offers
  "Next question" in its menu (Shift+F10) and in the small bar. The list is closed and in this
  order; an entry that cannot be built is dimmed with the reason (DSG-6.2), never hidden:

  | Entry | Intent built (CON-4) |
  |---|---|
  | Break down by… (the author picks a field) | `breakdown`: the metrics of the panel, `by` the field |
  | See over time | `trend`: the metrics, `by` the time field and level of EDT-3.3 |
  | See the detail | `table`: the metrics, `by` the fields of the panel and one more the author picks |
  | Compare with… (the author picks a metric) | The purpose of the panel, with its metrics and the new one |

- **EDT-30.2.** The fields and metrics offered are the ones the catalog says can be combined
  with the panel's (Accipiter DIS-3.2), in the order of the catalog; the others are dimmed
  (EDT-4.3).
- **EDT-30.3.** **From a mark, its values come along.** The new panel carries, as panel filters,
  the value of each field of the mark ("Region: North"), plus the panel filters of the source.
  They are ordinary panel filters: in view as chips on the panel (DSH-4), editable and removable.
  The field of a filter is not offered again as "By".
- **EDT-30.4.** **Beside it.** The new panel is placed in the first free gap after its source in
  reading order (CON-5.4, tried from the row of the source), at its suggested size, selected, and
  scrolled into view. It is one edit and one step of undo: `add_panel` with the intent and, for
  the filters, `set_data` on the new panel (CON-5.19).
- **EDT-30.5.** **The trail.** A panel born from a next question remembers its source like a copy
  (EDT-28.6), with the question asked. The workshop shows "Comes from: Sales by region, North",
  and choosing it goes to the source. Removing the source removes no panel; the trail of the
  others simply ends there.
- **EDT-30.6.** The same rules hold in the workshop (EDT-27): the answer opens there, and
  "Previous panel" returns to the source.

## Contract additions these rules need

The rules above use the operations of CON-5.13 as they are, except for the origin. These
additions are changes of their contracts (CON-1.3) and enter `spec/contracts/` and
`contracts/schemas/` in the planning of the version that delivers the rule; until then the rule
is not built (RDM-4.1).

| Addition | Contract | For |
|---|---|---|
| `origin` on an item of `panels`, outside the body: `kind` (`panel`, `library_panel`, `question`), `entry`, `panel`, `version`, `body` (identity), `question` (the entry of EDT-30.1) | `ceyx.dashboard` (CON-2.15) | EDT-28.6, EDT-30.5 |
| `origin` accepted by `add_panel` with a `body` or an `intent`; the operation `set_origin` (`panel`, [`origin`]: absent forgets it) | `ceyx.edit` (CON-5.13) | EDT-28.4, EDT-28.7 |
| A search that answers panels, not only entries, so "Existing" needs no reading of each dashboard | `ceyx.search_entry` (CON-16.5) | EDT-28.1 |
| `date_level` and `panel_type` in `reader_may`: booleans, default `true`; `false` fixes the date level or the type for readers | `ceyx.panel` (CON-3.22) | DSH-10.2, EDT-27.11 |
| In an option of a choice of kind `panel_type`: `places` (the items of the panel, each named by its `place` and `position` in the body, put in the places of that type) and `options` (the options of Look of that type, CON-38.1); both optional | `ceyx.dashboard` (CON-2.17) | EDT-12.8 |
| `icon` (a name of the icon set, optional) in an option of a choice, and `icons_only` (boolean, default `false`) in the choice | `ceyx.dashboard` (CON-2.17) | EDT-12.12 |
| `window` among the values of `opens` in `behavior.drill`; its target is a detail tab in `interactions.drill_targets`, as for `detail_tab`. The window open, in the `drill` of `ceyx.view_state`. The wide size of the dialog, a design token | `ceyx.panel` (CON-3.9); `ceyx.view_state` (CON-8); `ceyx.design_tokens` (DSG-5.10) | EDT-15.5 to EDT-15.12 |
| `range_bar` (boolean, default `false`) among the options of `line`, `area` and `bar`, valid when "By" is a date field; `range_bar` among the parts of `hide_order` | `ceyx.panel` (CON-38.4, CON-38.9) | EDT-27.26 |

## Errors

This part defines no error code. A refusal it shows is the answer of an edit (11.3) or of an act
on an entry (11.6), with their code (ERR-5).

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A new empty dashboard opened | Focus in the box of "add by typing"; metric, patterns and "Existing" offered under it | EDT-26.2 |
| 2 | The keys `0`, `1`, `2` on a selected panel | Whole tab, reader's size, workshop; the draft version does not change | EDT-26.1, EDT-27.1 |
| 3 | "Arrange" twice on the same draft | The same proposals in the same order, byte for byte | EDT-26.6, EDT-29.6 |
| 4 | Workshop opened with a filter of the dashboard set; a figure read in both | Equal figures; the filter outlined in the bar | EDT-27.3 |
| 5 | A bar with one metric and one field; the alternatives row | Types with the same query drawn with data, no new query; the others icon and name only | EDT-27.5 |
| 6 | Three changes in the workshop, then "Leave it as it was" | The panel as before; one undo step brings the three back | EDT-27.6 |
| 7 | Workshop with the keyboard only: add an item to "By", move it to "Split by", remove it | Done; each step announced with place and item | EDT-27.8 |
| 8 | "Existing" searched by a metric that is not in the author's catalog | No panel found by it | EDT-28.1 |
| 9 | Forty results listed | No query until one is in focus; then one query, with its receipt | EDT-28.2 |
| 10 | A result taken; the definition read | A copy with its origin: entry, panel, version, identity of the body | EDT-28.4, EDT-28.6 |
| 11 | "Use the same one in both" without "Edit" on the source; with it | Not offered, no reason given; a library panel and two drafts linked to it | EDT-28.5 |
| 12 | The original is published with another body; the draft opens | "The original changed"; difference, take, keep, forget offered | EDT-28.7 |
| 13 | "Take the change" on a copy with its own title and placement | Body of today; title and placement kept; one undo step | EDT-28.7 |
| 14 | "Keep mine"; the draft opens again; the original changes again | No mark; then the mark | EDT-28.7 |
| 15 | The origin moved to a folder the author may not view; the origin deleted | The same in both: no mark, no offer, the copy works | EDT-28.8 |
| 16 | A copy never changed, original unchanged | "Make them one" offered; after it both link to one library panel | EDT-28.9 |
| 17 | "Tidy up" on a tab with gaps and one locked panel | Order and sizes kept, gaps closed, the locked panel in its box | EDT-29.2, EDT-29.3 |
| 18 | "By kind" with five KPI cards, one trend, three bars and a table | Cards 5, 5, 5, 5, 4 wide in one row; the trend at 24; bars at 12, 12 and 24; the table at 24 | EDT-29.4 |
| 19 | "By kind" on a tab with a text panel | Not offered | EDT-29.4 |
| 20 | "Main and side" with one panel selected and three others | Selected at columns 1 to 16; the others stacked at 17 to 24; equal heights of both sides | EDT-29.5 |
| 21 | "Arrange" on a tab already equal to "Tidy up" | "Tidy up" not listed | EDT-29.6 |
| 22 | "See over time" on a panel whose metric has no time field | Dimmed, with the reason | EDT-30.1 |
| 23 | "Break down by" from the bar "North" of a panel with a panel filter | A panel with both filters as chips; Region not offered as "By" | EDT-30.3 |
| 24 | A next question, then undo | One edit; the panel placed after its source; one step removes it | EDT-30.4 |
| 25 | The source of a next question removed | The answer stays; no "Comes from" | EDT-30.5 |
| 26 | A double click on the title of a panel; on its chart; "Work on it" on a text panel and with two panels selected | The title is edited; the workshop opens; dimmed with the reason in both | EDT-27.1 |
| 27 | Every option of `data`, `look` and `behavior` the type has, looked for in the workshop | Each is in a place, on the chart, in a card or in Properties; none needs the canvas | EDT-27.10 |
| 28 | The cards of a bar with no drill and cross-filter off; of a KPI card | Five cards, "Drill" and "Selection" saying they are off; only the cards the type has | EDT-27.11, EDT-27.12 |
| 29 | "Reaches this panel" turned off for one filter; the figure read; one undo | The filter no longer outlined in the bar and the figure without it; the scope of the filter holds the panel in `remove`; one step brings it back | EDT-27.11 |
| 30 | A filter of a dataset with no path to the panel's, and a required filter, in the card "Filters" | The first says why and has no switch; the second says the panel waits for its value | EDT-27.12 |
| 31 | "Try as a reader" on: two levels drilled, one selection; then off | The chart as the author left it; the draft version unchanged; nothing sent to another panel | EDT-27.13 |
| 32 | Trying a drill whose target is a detail tab | The workshop stays; the tab and the values it would carry are said | EDT-27.13 |
| 33 | A panel with a condition and a linked scale, in the workshop | Both listed under "In the dashboard", not editable; "See on the dashboard" returns with the panel selected and the matching place open | EDT-27.14 |
| 34 | The workshop searched for theme, palette, starting mode and "Apply" | Absent | EDT-27.15 |
| 35 | A linked library panel in the workshop | Body options locked with the two actions; "Reaches this panel" and the drill target editable | EDT-27.16 |
| 36 | The field City dropped on "Then" of a bar by Region; then "Try as a reader" and a drill on North | `behavior.drill.path` holds City; the marks show they can go down; the cities of North | EDT-27.17 |
| 37 | A new panel, no card opened; one switch changed | Every card says its default; the changed option carries the mark and "return to default" | EDT-27.18 |
| 38 | The card "Selection" of a panel on a dashboard of two tabs; "None" on the second tab | Every other panel listed by tab with its two switches; after "None", one edit holds the exceptions of that tab and one undo step returns them | EDT-27.11 |
| 39 | A bar by Region with a drill to City, a panel filter and two filters of the dashboard, one out of scope; the sentence read twice | The sentence names each of them in the order of the rule, the same both times; its part "Channel" opens the card "Filters" | EDT-27.19 |
| 40 | A panel emptied by one filter of the dashboard; by two that only together empty it; "Why is it empty?" | The filter named, the draft and the filters unchanged; "more than one together"; never more than ten queries | EDT-27.20 |
| 41 | "legend" typed in the box of a bar; of a KPI card; "theme" typed | The option of the legend, opened with focus; nothing; nothing | EDT-27.21 |
| 42 | "Let the reader choose" on the alternative map of a bar; then on the alternative table; then both marks taken off | A choice of type with two, then three options in the header of the panel, target this panel only; then no choice. Each step one edit and one undo step | EDT-27.22, EDT-12.6 |
| 43 | "Let the reader choose" on the chip Sales, with Margin and Orders picked | A choice of metric with three options, default Sales, in the header; the card "The reader may change" lists it | EDT-27.22 |
| 44 | A click on the legend of a bar; on a bar of the member North; Escape | A bar beside the legend with its options only; beside the mark, the color among the slots of the palette, each named; closed, focus back on the part | EDT-27.23 |
| 45 | The section "Values axis" pointed at in Properties; the axis clicked on the chart with Properties closed | The axis outlined on the chart; Properties opens at that section | EDT-27.24 |
| 46 | The sections of Look of a bar, a pie and a table | Each has only the parts of its type, in the order of the rule; each says its state | EDT-27.24 |
| 47 | "bar width" and "legend position" typed in the search of the workshop | No option; the sentence that says the design system decides it | EDT-27.25 |
| 48 | "Range bar" on, a handle moved, then the action that returns | The chart shows the range and says it is not the whole; no query; the view state holds the range; the whole range again | EDT-27.26 |
| 49 | Each task of the table of EDT-26.8, by pointer and by keyboard alone, from its starting state | Done within its number of actions; one action more needed fails the test | EDT-26.8 |
| 50 | The workshop of a bar chart opened; then its axis selected; then the section Title opened; an option of Series changed and its section closed | Every card and section closed, each with its phrase; only Values axis open; only Title open; Series closed with the mark | EDT-27.24 |
