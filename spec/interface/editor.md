# 10.8 The dashboard editor

This section fixes what the author sees and does. It builds on SC-7, section 2.5 (draft and
published), 10.2 (layout), D-9 (parity) and PRI-2 (what Ceyx may compute). Authors work on a
computer (scope); a tablet or a phone shows the draft but does not edit it.

## EDT-1 Principles of the editor

- **EDT-1.1.** **The editor is the dashboard.** The author edits the real dashboard, with real data, in
   place. There is no separate design surface and no "preview" that looks different.
- **EDT-1.2.** **Every action is an edit operation** of the public dashboard definition (D-9). The editor
   has no private function: what it does, a program can do through the same operations.
- **EDT-1.3.** **Nothing is lost.** Every change is saved to the draft by itself; every change can be
   undone.
- **EDT-1.4.** **Nobody sees a draft.** Readers keep the published version until the author publishes.
- **EDT-1.5.** **The editor never invents data.** A panel under construction shows real results or says
   what it still needs; never sample numbers.
- **EDT-1.6.** **Same application rules** (10.4): entering or leaving the editor does not reload; a change
   to one panel redraws only that panel.

## EDT-2 Parts of the screen

| Part | Place | Holds |
|---|---|---|
| Editor bar | Top | Name, draft state ("Saved", "Saving", "Not saved: no connection"), undo, redo, screen preview (computer, tablet, phone), "Check", "View as reader", "Publish" |
| Add | Left, collapsible | Three lists: Data (catalog), Panels (types), Patterns |
| Canvas | Center | The dashboard itself, with the grid of 10.2 |
| Properties | Right, collapsible | What is selected: a panel, a filter, a tab, a group or the dashboard |
| Structure | Left, second view | The tree of groups, tabs and panels of the dashboard |

Both side areas collapse so that the canvas shows the dashboard at the reader's width. The
widths of the side areas are remembered per author.

## EDT-3 Starting

- **EDT-3.1.** **Empty:** a canvas that says how to add the first panel.
- **EDT-3.2.** **From a pattern:** a professional arrangement (for example summary with KPI row, trend and
  breakdown; comparison against target; detail with pivot table). A pattern has empty places
  that say what kind of metric or field fits each. Patterns are dashboard definitions: the
  administrator can add the company's own.
- **EDT-3.3.** **From a metric:** the author picks a metric in the catalog and Ceyx proposes a first tab
  (the figure, its trend, its breakdown by the fields the model marks as main). The proposal is
  deterministic: the same metric and model give the same tab.
- **EDT-3.4.** **From another dashboard:** duplicate, as a new draft in the author's personal folder.

## EDT-4 The catalog in the editor

- **EDT-4.1.** Search by name, description and synonym; results grouped by dataset; each item shows its
  kind (metric, field, date), unit, description and certification mark.
- **EDT-4.2.** Only what the author may ask appears (the catalog comes from Accipiter with the author's
  identity).
- **EDT-4.3.** An item that cannot be combined with what the selected panel already has is shown dimmed,
  with the reason; it is never hidden (the rule of 10.5 for values without data).
- **EDT-4.4.** Hovering or focusing an item shows a small card: description, unit, a sample of its members
  (fields) and the datasets it belongs to.
- **EDT-4.5.** **Add by typing:** the author writes names of the catalog in one box ("sales by region by
  month"); Ceyx matches the words against names and synonyms of the catalog, shows what it
  understood as chips the author can correct, and builds the suggested panel. It is matching of
  names by fixed rules, not an assistant: the same text and catalog give the same panel, and a
  word that matches nothing is said, never guessed.
- **EDT-4.6.** **Where is it used:** from an item, the list of panels and filters of this dashboard that use
  it; choosing one goes to it.

## EDT-5 Building a panel

- **EDT-5.1.** **Three ways, same result:** drag an item from the catalog onto the canvas; press Enter on
   it; or choose a panel type first and fill its places.
- **EDT-5.2.** **Places.** Every panel type declares its places (for a chart: value, by, split by, small
   multiples, detail window, filters of the panel; for a pivot table: rows, columns, values,
   filters). Items are dropped on a place or added from its "+" button. A place says what it
   accepts and how many.
- **EDT-5.3.** **Suggested chart.** From the kinds of the chosen items (a date, one field with few members,
   two metrics...) Ceyx proposes one panel type by fixed rules and lists the other fitting
   types. A type that does not fit the data is offered dimmed, with the reason.
- **EDT-5.4.** **Changing the type keeps the choices:** each item moves to the equivalent place of the new
   type; what has no place is kept aside in the panel, visible, until the author removes it.
- **EDT-5.5.** **Results at every step.** Each change runs the query and updates the panel with the states
   of 10.5. A panel that still lacks something says exactly what ("Add a metric").
- **EDT-5.6.** **Cost in view.** The properties show how many queries the panel makes and Accipiter's
   estimate for them; a heavy panel is warned before it is saved (SC-7), with what would make
   it lighter.
- **EDT-5.7.** **Calculations.** The author may add only the four calculations of PRI-2 (difference,
   percentage difference, percentage of one value over another, rank), chosen from a list,
   never typed as a formula. Everything else is a metric of the model.
- **EDT-5.8.** **Comparison** (previous period, same period last year, target) is one switch; it uses the
   model's time rules.
- **EDT-5.9.** **Format** comes from the model (unit, decimals). The author may only shorten (thousands,
   millions) and choose the number of decimals shown; never change the unit.
- **EDT-5.10.** **Broken reference.** When a metric or field of a panel no longer exists or was renamed,
    the panel says so and the editor offers the replacement the model declares, or a search.
    "Replace a metric in the whole dashboard" does it for every panel at once, as one step of
    undo.

## EDT-6 Library of panels

- **EDT-6.1.** An author saves a panel to a folder as a **library panel**, with a name and a description. It
  follows the folder's permissions (section 2).
- **EDT-6.2.** Placing a library panel offers two ways, stated in plain words: **linked** (it stays one
  panel: a change to it reaches every dashboard that uses it) or **copy** (independent from
  then on).
- **EDT-6.3.** A linked panel carries a mark in the editor. Editing it says first how many dashboards use
  it and lists the ones the author may see; the author changes it for all, or unlinks it here.
  Size, position and the filters that reach it belong to each dashboard, not to the library
  panel.
- **EDT-6.4.** A change to a linked panel is published with the library panel, by its own history; each
  dashboard's history says which version of it was in use.
- **EDT-6.5.** Deleting a library panel in use is refused, with the list of where it is used.

## EDT-7 Working on the canvas

- **EDT-7.1.** **Select:** click, or Tab and Enter. Several: Shift+click or a rectangle drawn on the canvas.
  A container is selected by its edge or from the structure.
- **EDT-7.2.** **Direct editing:** a title, a text or an axis name is edited where it is. Legend, axes and
  labels are selected on the chart itself and their options open in Properties.
- **EDT-7.3.** **Move and resize** with the grid, guides and tools of 10.2. While a panel moves, the others
  make room with the motion of 10.6; the result is the one the reader will see.
- **EDT-7.4.** **Small bar on the selected panel:** change type, duplicate, move to another tab, full
  width, delete; the rest is in Properties and in the context menu.
- **EDT-7.5.** **Copy and paste** panels within the dashboard, to another tab and to another dashboard.
  **Copy look** takes colors, labels and format from one panel to others.
- **EDT-7.6.** **Insert between:** dragging over the border between two panels opens a place there.
- **EDT-7.7.** **Empty area:** the "+" of an empty area adds a panel of the suggested size for that gap.
- **EDT-7.8.** **Delete** asks nothing: it is undone with one step.
- **EDT-7.9.** **Lock** a panel in its place; **zoom** the canvas out to see a whole tab and back to the
  reader's size (the real size is always one key away).
- **EDT-7.10.** **See the states:** for the selected panel, the editor shows how it looks with no results,
  waiting for a filter, partial, in error and at each size class (10.2, 10.5), so the author
  checks them without waiting for them to happen. These views carry no figures.
- **EDT-7.11.** Every action above has a keyboard path and a button; dragging is never the only way
  (WCAG 2.5.7).

## EDT-8 Properties

Three groups, always in this order: **Data** (places, panel filters, order, limit, comparison,
calculations), **Look** (titles, legend, axes, labels, colors by member, size mode, what hides
first when small) and **Behavior** (cross-filter sent and received, drill path, link to a
detail tab, notes).

- **EDT-8.1.** Only the options valid for the selected type are shown.
- **EDT-8.2.** An option changed by the author carries a mark and "return to default". Defaults are the
  design system's and the rules of 10.6; an author cannot break a rule of 10.6 (for example a
  bar axis that does not start at zero is not offered).
- **EDT-8.3.** With several panels selected, Properties shows the options they share; a change applies to
  all, as one step of undo.

## EDT-9 Structure, tabs and groups

- **EDT-9.1.** The structure view shows the tree of 10.4 (groups, tabs) and, inside each tab, its containers
  and panels in reading order. Items are renamed, reordered, moved, duplicated and hidden from
  the tree, by dragging or with the keyboard.
- **EDT-9.2.** The navigation layout (10.4) is chosen in the dashboard's properties and seen at once.
- **EDT-9.3.** A panel is moved or copied to another tab from the tree or its small bar.
- **EDT-9.4.** The tree marks which panels have a warning of the check.

## EDT-10 Filters in the editor

- **EDT-10.1.** A filter is added by dragging a field to the filter bar or from "+ Filter". Its control
  follows the field's kind (10.5) and can be changed.
- **EDT-10.2.** **Scope in view:** with a filter selected, every panel it reaches is outlined and the others
  dimmed, as the reader sees it (10.5); panels are added to or taken out of the scope by
  clicking them.
- **EDT-10.3.** Default values, required filters ("waiting for filter"), cascades and order in the bar are
  set in the filter's properties.
- **EDT-10.4.** A filter that reaches no panel is a finding of the check.

## EDT-11 Interactions in view

"Interactions" mode draws, for the selected panel, which panels it filters and which ones
filter it (D-10), and its drill path (D-5). Each relation is turned on or off there. Nothing
that acts on another panel is hidden in a menu only.

## EDT-12 Choices for the reader

The author may let the reader change, in a panel or in several at once, without editing:

- **EDT-12.1.** **the metric shown,** among the ones the author lists;
- **EDT-12.2.** **the field it is seen by,** among the ones the author lists;
- **EDT-12.3.** **the date level** (day, week, month, quarter, year) and **the panel type,** among the
  fitting ones.

A choice is a control like a filter: it sits in the panel or in the filter bar, shows as a
chip when it differs from the author's default, travels in the address and in personal views,
and is undone with "Reset". Each combination is checked like any panel; one that cannot be
combined is not offered.

## EDT-13 Show or hide by condition

- **EDT-13.1.** A panel or a container may be shown only when a condition holds: a filter has (or has not) a
  value, a filter has exactly one value, a reader's choice has a given option, or the screen
  is a computer, tablet or phone.
- **EDT-13.2.** Conditions are chosen from lists, never typed. They look only at filters, choices and screen;
  never at data values (a rule on data is "format by value", not visibility).
- **EDT-13.3.** The remaining panels take the free place in reading order, with the motion of 10.6; the
  editor shows every hidden panel dimmed with its condition, and the structure marks it.
- **EDT-13.4.** A hidden panel makes no query. The rule "no invisible filters" (10.5) holds: a filter control
  is never hidden while it has a value.

## EDT-14 Buttons

A button panel does one thing, chosen from a list: go to a tab, apply a saved view, set or
clear filters, open a detail tab, open the receipt, export, or open an address of the list the
administrator allows. A button says what it does in its text; it never runs code (PRI-16).

## EDT-15 Detail window made by the author

Besides the standard detail window (10.6), the author may put in it up to three more values
and one small panel (for example the trend of the member under the pointer). The small panel
is one query, asked only after the pointer rests 300 ms [Default] on the mark, with the state
"updating"; on touch and keyboard it opens the same way as the standard one.

## EDT-16 Look of the whole dashboard

- **EDT-16.1.** **Theme:** light, dark or the reader's; density (comfortable, compact); the palette among
  the design system's own (chart palettes stay Ceyx's: scope, company brand). A theme changes
  tokens, never the rules of 10.6.
- **EDT-16.2.** **Colors by member** are set once for the dashboard (10.6: color follows the member): the
  author assigns palette colors to members, and every panel uses them.
- **EDT-16.3.** **Format by value** has one rule editor for every panel type (KPI card, table, pivot, chart
  marks): ranges on the value, on the percentage of a target or on the change, each with color,
  icon and text, never color alone.

## EDT-17 Speed, measured

"Speed" shows, for each panel of the tab, how long it took and where: Accipiter's time, the
Ceyx server's, and drawing in the browser; plus the number of queries, which ones came from
the cache, and the opening time of the tab against the target of the scope. It orders panels
from slowest and says what would make each lighter. Figures are measured in the author's
visit, marked as such.

## EDT-18 Screens

- **EDT-18.1.** The screen preview shows the tab at computer, tablet and phone widths (10.2) with real data.
- **EDT-18.2.** On tablet and phone the author may change the order, hide a panel and return to automatic.
  The canvas says "arranged by hand" when it is.
- **EDT-18.3.** The preview is the reader's code, not an imitation.

## EDT-19 Texts, images and notes

- **EDT-19.1.** Text blocks: headings, bold, italic, lists, links; no HTML (PRI-16).
- **EDT-19.2.** **Live values in text:** a number in a text is inserted from the catalog and is a live value
  with its receipt; a number typed by hand that looks like a figure is flagged by the check
  (D-9).
- **EDT-19.3.** Images from the dashboard's own files, with a required description for screen readers.
- **EDT-19.4.** Notes on charts (scope): the author selects a date, a range or a point and writes the note.

## EDT-20 Draft, undo, conflict

- **EDT-20.1.** **Saving:** each edit operation is saved to the draft as it happens; the bar says the state.
  Without connection the editor keeps working, says "Not saved", and saves when it returns;
  closing the tab with unsaved changes warns.
- **EDT-20.2.** **Undo and redo** of every operation, with no limit within the visit; the list of steps
  shows each one in words ("Moved Sales by region") and returns to any of them. An operation
  on many panels is one step.
- **EDT-20.3.** **Draft versions:** the draft keeps restore points (by time and before each large change);
  the author returns to one or names one.
- **EDT-20.4.** **Two authors:** the editor shows who else has the draft open. Whoever saves second gets the
  notice of 2.5 with the two versions side by side and chooses: keep mine as a copy, take
  theirs, or review the differences. Nothing is overwritten silently. Editing together at the
  same time is not part of 1.0.
- **EDT-20.5.** **Leaving** the editor never loses work: the draft stays and the dashboard list marks "with
  unpublished changes".

## EDT-21 Check

"Check" runs the three levels of D-9 (form, catalog, quality rules) on the draft and lists the
findings.

- **EDT-21.1.** Each finding: seriousness (blocks publishing, warning, advice), the place, the reason in
  plain words and, when there is one, a fix applied with one click (undone like any step).
- **EDT-21.2.** Choosing a finding takes the author to the panel and selects it.
- **EDT-21.3.** Also shown: queries and estimated cost per tab, panels that exceed the opening time target
  (scope, speed), and accessibility findings (missing title or description, color as the only
  sign, text contrast in author's colors).
- **EDT-21.4.** The check also runs by itself as the author works; panels with findings carry a discreet
  mark. Only findings that block stop publishing.

## EDT-22 View as reader, publish

- **EDT-22.1.** **View as reader** shows the draft without tools, with the author's own identity and
  permissions. The editor reminds the author that other people may see other data by their
  permissions (2.4). Ceyx does not show data "as another person": identity is never borrowed.
- **EDT-22.2.** **Publish** opens a summary: the changes since the published version in plain words (panels
  added, removed, changed; filters; structure), the result of the check, and an optional
  note for the history. Publishing needs the person (D-9).
- **EDT-22.3.** After publishing, readers with the dashboard open receive the notice "new version" and
  change when they choose (10.4, never losing the place).
- **EDT-22.4.** **History:** every published version with who, when and the note; any two are compared with
  the same summary; an earlier one is restored as a new draft.

## EDT-23 The definition and the assistant

- **EDT-23.1.** "View definition" shows the dashboard definition as text, read-only, to copy or download;
  "Import" creates a draft from a definition after the check.
- **EDT-23.2.** When an assistant or a program proposes changes (D-9), the editor shows them as a list of
  operations in plain words, each one previewed on the canvas and accepted or rejected one by
  one or all together; accepted changes are steps of undo and the history says who proposed
  them.

## EDT-24 Never in the editor

- **EDT-24.1.** Formulas typed by the author, free SQL, HTML or scripts (PRI-2, PRI-16, scope).
- **EDT-24.2.** Sample or invented data.
- **EDT-24.3.** An option that exists only in the editor and not in the definition (D-9, tested in CI).
- **EDT-24.4.** Seeing data with another person's identity.

## To verify

- Linked library panels need the storage chapter to keep a library panel as its own
  write-once object with versions, and the dashboard definition to reference it by version.
- Keyboard shortcuts of the editor against the browser's and screen readers' (as in 10.4).

Verified in Accipiter's specification: "check and estimate" (JOB-7) says whether a request is
valid and its cost class (`light`, `medium`, `heavy` or `unknown`) without running it; when
the class is `unknown` the editor says "cost not known" and never invents one. "What can be
combined" (DIS-3.2) gives, for the chosen metrics, the fields that fit; it is a help, and
"check and estimate" confirms (DIS-3.4).

## Reference mockup

Reference mockup, reviewed by the maintainer: https://claude.ai/artifact/Byf36ecpCxTsWnqVViAuEi
