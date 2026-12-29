# 10.8 The dashboard editor

What the author sees and does. It builds on SC-7, section 2.5 (draft and published), 10.2
(layout), PRI-24 (parity) and PRI-2 (what Ceyx may compute). Every feature is carried by an
edit operation of CON-5 or by an act on an entry (CON-16.11, CON-16.12); EDT-25 names which.

## EDT-1 Principles of the editor

- **EDT-1.1.** **The editor is the dashboard.** The author edits the real dashboard, with real data,
  in place. There is no separate design surface and no "preview" that looks different.
- **EDT-1.2.** **Every action is an edit operation** of the public dashboard definition, or an act
  on its entry (PRI-24). The editor has no private function: what it does, a program can do through
  the same operations and acts (EDT-25).
- **EDT-1.3.** **Nothing is lost.** Every change is saved to the draft by itself and can be undone.
- **EDT-1.4.** **Nobody sees a draft.** Readers keep the published version until it is published.
- **EDT-1.5.** **The editor never invents data.** A panel under construction shows real results or
  says what it still needs; never sample numbers.
- **EDT-1.6.** **Same application rules** (NAV-4): no reload; one change redraws only its panel.
- **EDT-1.7.** **Where it works.** Authors edit on a computer. On a phone or a tablet in the meaning
  of LAY-1.11 (a touch-first device, never a narrow or zoomed window of a computer) the draft is
  shown and not edited. On a computer the editor keeps every function up to 400 % zoom (LAY-1.11).

## EDT-2 Parts of the screen

- **EDT-2.1.** The parts of the editor screen:

  | Part | Place | Holds |
  |---|---|---|
  | Editor bar | Top | Name, draft state ("Saved", "Saving", "Not saved: no connection"), undo, redo, screen preview (computer, tablet, phone), "Check", "View as reader", "Publish" |
  | Add | Left, collapsible | Four lists: Data (catalog), Panels (types), Patterns, Existing (EDT-28) |
  | Canvas | Center | The dashboard itself, with the grid of 10.2 |
  | Properties | Right, collapsible | What is selected: a panel, a filter, a tab, a tab group or the dashboard |
  | Structure | Left, second view | The tree of tab groups, tabs and panels of the dashboard |

- **EDT-2.2.** Both side areas collapse so that the canvas shows the dashboard at the reader's
  width. Their widths are set by dragging, by narrower and wider buttons and by the keyboard
  (DSG-5.9), and are remembered per author (`preferences`, CON-19).
- **EDT-2.3.** The draft state is announced (DSH-6.10) only when it changes to "Not saved" and when
  it returns to "Saved"; never on each save.

## EDT-3 Starting

- **EDT-3.1.** **Empty:** a canvas that says how to add the first panel.
- **EDT-3.2.** **From a pattern:** an arrangement with empty places (for example a KPI row, a trend
  and a breakdown), each saying what kind of metric or field fits it. Patterns are dashboard
  definitions of kind `pattern` (CON-2.25): the administrator can add the company's own.
- **EDT-3.3.** **From a metric:** the author picks a metric and Ceyx builds a first tab from intents
  (CON-4), each completed by CHT-5 and placed by CON-5.4. The same metric, catalog and rules version
  give the same tab. The intents, in order:
  1. `figure`: the metric.
  2. `trend`: the metric by the first time field (`is_time`) among the fields it can be combined
     with (Accipiter DIS-3.2), at the level `month` when the field offers it, else the first offered
     of `day`, `week`, `quarter`, `year`. No time field: no trend panel.
  3. `breakdown`, up to three times: the metric by each of the first three text fields, not time
     fields, among the same fields.
  "First" follows the order of the metric's `reachable_datasets` and, inside a dataset, the
  order of its fields in the catalog. The model does not mark main fields yet (RDM-5).
- **EDT-3.4.** **From another dashboard:** duplicate, as a new draft in the personal folder.

## EDT-4 The catalog in the editor

- **EDT-4.1.** Search by name, description and synonym, with the matching of CNV-4; results grouped
  by dataset; each item shows its kind (metric, field, date), unit, description and certification
  mark. Unit and certification are absent until the catalog carries them (RDM-5.2); a metric is
  named by its label, or by its reference when the model gives it none (RDM-5.15).
- **EDT-4.2.** Only what the author may ask appears (the catalog comes from Accipiter with the
  author's identity, PRI-8).
- **EDT-4.3.** An item that cannot be combined with what the selected panel already has is shown
  dimmed (DSG-6.2), with the reason; it is never hidden. What can be combined comes from
  Accipiter DIS-3.2; it is a help, and "check and estimate" confirms it (Accipiter DIS-3.4).
- **EDT-4.4.** Pointer over or focus on an item shows a card (DSG-6.1): description, unit, the
  datasets it belongs to and, for a field, its first 10 values, asked once per item and session
  with the values function of Accipiter DIS-5 after the delay `delay.rest` (DSG-5.10).
- **EDT-4.5.** **Add by typing:** the author writes names of the catalog in one box ("sales by
  region by month"). It is matching by fixed rules, not an assistant; the same text, language and
  catalog give the same panel:
  1. The text is split at spaces. The connective words are text keys per language:
     `editor.typing.by` ("by", "por") starts a field; `editor.typing.and` ("and", "y") and a comma
     join items.
  2. Between connectives, the longest run of words that equals the label, the reference or a synonym
     of a catalog item, under the matching of CNV-4, is one item. An exact match with diacritics
     wins over one without.
  3. A run that equals several items is a chip with the candidates (metrics first, then by label
     in the collation of CNV-4, then by reference); no panel is built until the author picks one. A
     run that matches nothing is "not found". Nothing is guessed: no partial word, no nearest name.
  4. The result is an intent (CON-4): `metrics` in the order written; `by` the first field and
     `split_by` the second. `purpose` is `figure` with no field, `trend` when the first field is a
     time field, `table` with more than two fields, else `breakdown`. CHT-5 completes it. The chips
     can be corrected before the panel is added.
- **EDT-4.6.** **Where is it used:** from an item, the list of panels and filters of this dashboard
  that use it; choosing one goes to it.

## EDT-5 Building a panel

- **EDT-5.1.** **Three ways, same result:** drag an item from the catalog onto the canvas; press
  Enter on it and choose the place from a list ("Add to: Value, By, Split by"); or choose a panel
  type first and fill its places.
- **EDT-5.2.** **Places.** Every panel type declares its places (CHT-2.5, MAP-2.3; capabilities list
  them). Items are dropped on a place or added from its "+" button. A place says what it accepts and
  how many (CHT-3.1). Filters of the panel, the detail window and small multiples are edited in
  Properties.
- **EDT-5.3.** **Suggested chart.** From the chosen items Ceyx proposes one panel type and lists the
  other fitting types, by the table, thresholds and tie-breaks of CHT-5.3 and CHT-5.4, and by no
  other rule. A type that does not fit is offered dimmed, with the reason.
- **EDT-5.4.** **Changing the type keeps the choices.** `set_panel_type` places the items again,
  in their order: an item goes to the place of the same name when the new type has it with room;
  otherwise to the first place, in the order of CHT-2.5, that accepts its kind and has room. This
  is the equivalence capabilities list. What has no place goes to `data.unplaced` (CON-3.9).
  Unplaced items are shown in the panel's Data properties, are never queried, are a finding of the
  check (`CYX_CHECK_ITEMS_UNPLACED`), and are placed again, after the placed ones, at the next
  change of type. They stay until the author removes them.
- **EDT-5.5.** **Results at every step.** Each change runs the query and updates the panel with the
  states of DSH-6. A panel that still lacks something says exactly what ("Add a metric").
- **EDT-5.6.** **Cost in view.** The properties show how many queries the panel makes (CHT-4.7) and
  the cost class Accipiter's "check and estimate" gives each: `light`, `medium`, `heavy` or
  `unknown` (Accipiter JOB-7.2). A panel with a `heavy` query is warned before it is saved (SC-7),
  with what would make it lighter. For `unknown` the editor says "cost not known" and never invents
  one. The cost is the author's: it is estimated with the author's permissions and at that moment,
  and a reader's may differ.
- **EDT-5.7.** **Calculations.** The author may add only the four calculations of PRI-2 (difference,
  percentage difference, percentage of one value over another, rank), chosen from a list, never
  typed as a formula. Everything else is a metric of the model.
- **EDT-5.8.** **Comparison.** One switch per comparison chooses previous period, same period last
  year or target; a KPI card holds up to three (KPI-1). A comparison with another period is the
  second query of CHT-4.8, whose date rule is written there. The author may instead place a context
  metric of the model, where the panel has its time dimension (CHT-4.8 point 7).
- **EDT-5.9.** **Format** follows DSG-4.5. Only the unit comes from the model; the decimals come
  from the type of the result. The author may only shorten (thousands, millions) and choose the
  number of decimals shown; never change the unit.
- **EDT-5.10.** **Broken reference.** When a metric or field of a panel no longer exists, the panel
  says so. The editor offers a replacement only when Accipiter's news of the model reports the item
  as `renamed` (Accipiter DIS-8.2; Accipiter DIS-2.7; it needs the `id` of RDM-5.2); otherwise it
  offers a search. "Replace a metric in the whole dashboard" does it for every panel at once, as
  one step of undo (`replace_item`).
- **EDT-5.11.** **Parts of a whole.** For the types of CHT-1.4 the Data properties hold the switch
  "these parts add up to the whole" (`data.parts_of_whole`, CON-3.19), off when the author sets
  nothing. It is not offered when the catalog says the metric does not add (CHT-1.8).

## EDT-6 Library of panels

- **EDT-6.1.** An author saves a panel to a folder as a **library panel**, with a name and a
  description. It follows the folder's permissions (section 2).
- **EDT-6.2.** Placing a library panel offers two ways, stated in plain words: **linked** (one
  panel: a change to it reaches every dashboard that uses it) or **copy** (independent from then).
- **EDT-6.3.** A linked panel carries a mark in the editor. Editing it says first how many
  dashboards use it and lists the ones the author may see; the author changes it for all, or unlinks
  it here. Its title, its placement and everything the dashboard holds outside the panel body
  (filter scope, choices, interactions) belong to each dashboard (CON-3.8).
- **EDT-6.4.** A change to a linked panel is published with the library panel, by its own history;
  each dashboard's history says which version of it was in use.
- **EDT-6.5.** Deleting a library panel in use is refused (`CYX_LIB_PANEL_IN_USE`, CON-16.12), with
  the list of the dashboards that use it and the author may see.

## EDT-7 Working on the canvas

- **EDT-7.1.** **Select:** click, or the keys of EDT-7.12. Several: Shift+click, a rectangle drawn
  on the canvas, or "select all panels of the tab". A container: by its edge or from the structure.
- **EDT-7.2.** **Direct editing:** a title, a text or an axis name is edited where it is. Legend,
  axes and labels are selected on the chart itself and their options open in Properties.
- **EDT-7.3.** **Move and resize** with the grid, guides and tools of 10.2. While a panel moves, the
  others make room with the motion of VIS-12; the result is the one the reader will see.
- **EDT-7.4.** **Small bar on the selected panel:** change type, duplicate, move to another tab,
  full width, delete; the rest is in Properties and in the context menu.
- **EDT-7.5.** **Copy and paste** panels within the dashboard, to another tab and to another
  dashboard. **Copy look** takes colors, labels and format from one panel to others.
- **EDT-7.6.** **Insert between:** dragging over the border between two panels opens a place there;
  the action "Insert before" of the panel menu does the same.
- **EDT-7.7.** **Empty area:** its "+" adds a panel of the suggested size for that gap (LAY-1.12).
- **EDT-7.8.** **Delete** asks nothing: it is undone with one step. Focus moves as DSG-5.8 says.
- **EDT-7.9.** **Lock** a panel in its place; **zoom** the canvas out to see a whole tab and back to
  the reader's size, each with one key (EDT-7.12).
- **EDT-7.10.** **See the states:** for the selected panel, the editor shows how it looks in each
  state of DSH-6 and at each size class (LAY-1.12), so the author checks them without waiting for
  them to happen. These views carry no figures.
- **EDT-7.11.** Every action above has a keyboard path and a button; dragging is never the only way
  (DSG-5.9).
- **EDT-7.12.** **Keyboard model.** In the editor each panel is one tab stop. Enter goes into its
  content; Escape returns to the panel. Each move or resize announces "column c, row r, w wide, h
  high" and which panels moved (DSH-6.10). The shortcuts follow NAV-10.3 (no reserved combination,
  none that needs AltGr or Shift for its character on the ISO Spanish layout), act only while the
  canvas or the structure has focus, and can be changed or turned off (NAV-10.4). On macOS Ctrl is
  Cmd. The table is part of this rule:

  | Action | Keys |
  |---|---|
  | Next and previous part of the screen (bar, Add, canvas, Properties, Structure) | F6, Shift+F6 |
  | Next and previous panel | Tab, Shift+Tab |
  | Select the panel; add it to or take it out of the selection | Space; Shift+Space |
  | Select all panels of the tab | Ctrl+A |
  | Move by one column or row; resize by one | Arrows; Shift+Arrows |
  | Move to the first or the last column | Home, End |
  | Swap with the neighbor | Alt+Shift+Arrows |
  | Copy, cut, paste; delete | Ctrl+C, Ctrl+X, Ctrl+V; Delete or Backspace |
  | Undo, redo | Ctrl+Z, Ctrl+Shift+Z |
  | Menu of the panel | Shift+F10 |
  | Reader's size; whole tab; the panel alone (EDT-27) | 1; 0; 2 |

## EDT-8 Properties

- **EDT-8.1.** Only the options valid for the selected type are shown.
- **EDT-8.2.** An option changed by the author carries a mark and "return to default". Defaults are
  the design system's and the rules of 10.6; an author cannot break a rule of 10.6 (for example a
  bar axis that does not start at zero is not offered).
- **EDT-8.3.** With several panels selected, Properties shows the options they share; a change
  applies to all, as one step of undo.
- **EDT-8.4.** Properties has three groups, always in this order: **Data** (places, unplaced items,
  panel filters, order, limit, comparison, calculations, reference values, parts of a whole),
  **Look** (titles, labels, format rules, the options of the type (CON-38.1), what hides first when small) and
  **Behavior** (the filters that reach it, cross-filter sent and received, drill, detail window,
  what the reader may change (CON-3.22), choices, condition, notes). Where each is set, and what
  of it only the dashboard sets, is in EDT-27.10 to EDT-27.15.

## EDT-9 Structure, tabs and tab groups

- **EDT-9.1.** The structure view shows the tree of NAV-3 (tab groups, tabs) and, inside each tab,
  its containers and panels in reading order. It is the only place that uses the `tree` role
  (NAV-6.4). Items are renamed, reordered, moved, duplicated and hidden from the tree, by dragging
  or with the keyboard.
- **EDT-9.2.** The navigation layout (NAV-3), and whether the reader may change it, are chosen in
  the dashboard's properties and seen at once.
- **EDT-9.3.** A panel is moved or copied to another tab from the tree or its small bar.
- **EDT-9.4.** The tree marks which panels have a finding of the check, with the mark of EDT-21.4.
- **EDT-9.5.** The properties of a tab hold its description, "fit to the screen" (LAY-1.9), whether
  it is a detail tab and the fields it receives (NAV-3), and its condition (EDT-13). A container
  (LAY-1.6) is added from Panels and has its kind and title in its properties.

## EDT-10 Filters in the editor

- **EDT-10.1.** A filter is added by dragging a field to the filter bar or from "+ Filter". Its
  control follows the field's kind (DSH-2) and can be changed.
- **EDT-10.2.** **Scope in view:** with a filter selected, every panel it reaches is outlined and
  the others dimmed, as the reader sees it (DSH-3); panels are added to or taken out of the scope by
  clicking them or from the list of panels in the filter's properties.
- **EDT-10.3.** Default values, required filters ("waiting for filter"), cascades and order in the
  bar are set in the filter's properties.
- **EDT-10.4.** A filter that reaches no panel is a finding of the check.

## EDT-11 Interactions in view

- **EDT-11.1.** "Interactions" mode draws, for the selected panel, which panels it filters and which
  ones filter it (10.9), and its drill path (TBL-10). Each relation is turned on or off there.
  Nothing that acts on another panel is hidden in a menu only; the same relations are a list in
  Properties, for the keyboard.
- **EDT-11.2.** Drill targets (a detail tab, another dashboard), the sets of panels that drill
  together, the cross-filter mode readers start in (SEL-3), scales linked across panels (VIS-2.10)
  and the "Apply" button of a dashboard (DSH-2.23) are set here and stored in the dashboard's
  `interactions`, never in a panel body (CON-3.5).

## EDT-12 Choices for the reader

- **EDT-12.1.** The author may let the reader change, in a panel or in several at once and
  without editing, **the metric shown,** among the ones the author lists.
- **EDT-12.2.** Likewise **the field it is seen by,** among the ones the author lists.
- **EDT-12.3.** Likewise **the date level** (CON-3.16) and **the panel type,** among those that fit.
- **EDT-12.4.** A choice is a control like a filter: it sits in the panel or in the filter bar,
  shows as a chip when it differs from the author's default, travels in the address and in personal
  views (CON-8), and is undone with "Reset".
- **EDT-12.5.** Each combination of options is checked like any panel; one that cannot be combined
  is not offered to the author.
- **EDT-12.6.** **How a choice is drawn.** A choice with 2 to 5 options is a segmented control
  (DSG-10.3), and with more a list of one option. In a panel it sits in the header, after the
  title; an option of `panel_type` shows the icon of the type with its name as the accessible
  name, any other option its label. The panel keeps its place and size when the option changes,
  and changes with the motion of VIS-12.
- **EDT-12.7.** **Nothing is lost when the type changes.** A type can be an option of a choice
  only when every item of the panel finds a place in it by the rule of EDT-5.4, none left
  unplaced, and the data meet its conditions (CHT-3.3); a map, when one field of the panel
  fills its place of geography (MAP-2.3). The table is always among the types offered (PRI-21),
  with the fields as columns in their order and then the metrics. So the option the reader
  takes shows the same metrics, fields, filters, order, limit and comparisons as the one they
  left: only the drawing changes. When a choice of type has the option table, "show as table"
  of the panel menu (DSH-5.2) takes that option; they are one thing, never two states.
- **EDT-12.8.** **Each option is arranged by the author, once.** An option starts with the
  placement of EDT-5.4 and the defaults of its type. In the workshop the author takes an option
  of the control and works on the panel as that type: moving a chip to another place of that
  type and setting its options of Look change that option alone, and the others stay as they
  were. An arrangement moves the same items; it never adds or removes one, which is done for
  all the options at once in any of them.
- **EDT-12.9.** **What the reader had stays.** On a change of option the filters, the
  selection and the level of the drill stay, and the panel says nothing new when the figures
  are the same. An option whose queries are the ones already answered (CHT-4) is drawn at once
  without asking; another asks, with the previous drawing in view and the state "updating"
  (DSH-6). What the new type cannot show (a range looked at closer, a hidden series, the order
  of a column) stays in the view state and returns with its type.
- **EDT-12.10.** **Two in a panel, never more.** A panel holds at most two choices: one of type
  and one other, or two others. They are in its header, the choice of type first, then in the
  order of `choices` (CON-2.17). With two in a panel, the action that adds a third is dimmed
  with the reason (DSG-6.2); the editor never makes a third. A definition written by a program
  that holds more shows the first two and keeps the others under "Options", so none is out of
  reach. Only when the header has no room for a control
  beside the title, at the size class of the panel (LAY-1.12), the one or two choices fold
  into one button "Options", which opens them as a list with their labels. A choice that acts
  on several panels sits in the filter bar, not in a panel (EDT-12.4), and does not count.
- **EDT-12.11.** **Names.** The author names a choice and each of its options (`label`,
  CON-2.17), where they are, like any text (EDT-7.2); an option without a name shows the name
  of its metric, field, level or type. A name is never cut inside a segmented control: when
  the options with their names do not fit beside the title, the control becomes a list that
  shows the option taken, and there a name longer than the control ends with "…" and is whole
  on pointer and focus (DSG-6.1). While the author types a name, the workshop shows the control
  as the reader will see it at the size of the panel in the dashboard (EDT-27.4), so a name too
  long is seen at once.
- **EDT-12.12.** **Icons.** The author may give an option an icon, chosen from the icon set of
  the design system by its name; none is drawn or uploaded (PRI-16). An option of type has the
  icon of its type unless the author picks another. An option shows its icon before its name;
  the author may show the icons alone only when every option of the choice has one, and then
  the name stays as the accessible name and is shown on pointer and focus (DSG-6.1). An icon is
  never the only difference between two options: two options with the same icon keep their
  names in view.

## EDT-13 Show or hide by condition

- **EDT-13.1.** A panel, a container or a tab may be shown only when a condition holds (CON-2.7): a
  filter has (or has not) a value, a filter has exactly one value, a reader's choice has a given
  option, or the screen is a computer, a tablet or a phone in the meaning of LAY-1.11.
- **EDT-13.2.** Conditions are chosen from lists, never typed. They look only at filters, choices
  and screen; never at data values (a rule on data is "format by value", not visibility).
- **EDT-13.3.** The remaining panels take the free place in reading order, with the motion of
  VIS-12; the editor shows every hidden panel dimmed (DSG-6.2) with its condition, and the structure
  marks it.
- **EDT-13.4.** A hidden panel makes no query. The rule "no invisible filters" (DSH-2) holds: a
  filter control is never hidden while it has a value.
- **EDT-13.5.** A tab hidden by its condition leaves the navigation and makes no query. At least one
  tab of the navigation has no condition; otherwise the check blocks publishing.

## Errors

The editor defines no error code. A refusal it shows is the answer of an edit (11.3), of an act on
an entry (11.6), of a contract limit (11.2, 11.10) or of the check, with their code (ERR-5).

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | The editor walked by a script, every control used | Every change of the draft is an operation or act of EDT-25.1 | EDT-1.2, EDT-25.1 |
| 2 | Editor at 400 % zoom on a computer | Every function present; one-direction scroll | EDT-1.7 |
| 3 | Draft opened on a phone | Shown; no editing tools | EDT-1.7 |
| 4 | Ten saves in a row | No announcement; "Not saved" and the return are announced once each | EDT-2.3 |
| 5 | "From a metric" twice with the same catalog | The same tab, byte for byte; no trend panel when no time field | EDT-3.3 |
| 6 | "ventas por región" typed, Spanish | Chips Sales and Region; a `breakdown` intent; the panel of CHT-5 | EDT-4.5 |
| 7 | "sales by regoin" | "regoin" shown as "not found"; no panel; nothing guessed | EDT-4.5 |
| 8 | A word that is the label of two items | A chip with both candidates; no panel until one is picked | EDT-4.5 |
| 9 | Bar with two metrics and `split_by` changed to `pie`, then back to `bar` | First metric and `by` placed; the rest in `data.unplaced`, shown, not queried, a finding; then all placed again | EDT-5.4 |
| 10 | A panel with a `heavy` query; one with `unknown` | Warned before saving; "cost not known" | EDT-5.6 |
| 11 | A metric gone from the model, no `renamed` in the news | Search offered; no replacement proposed | EDT-5.10 |
| 12 | A metric reported as `renamed` | Replacement offered; whole-dashboard replace is one undo step | EDT-5.10 |
| 13 | "ventas por region" typed without the accent | Region matched, after an exact match if there is one | EDT-4.5 |
| 14 | Stacked bar, switch "parts add up" off, then on | Grouped with the notice, then stacked | EDT-5.11 |
| 15 | Delete a library panel used by two dashboards | Refused, with the dashboards the author may see | EDT-6.5 |
| 16 | Keyboard only: select, move, resize, swap, delete, undo | Done with the keys of the table; each step announced | EDT-7.12 |
| 17 | The shortcut table against the reserved list of NAV-10.3 | No collision | EDT-7.12 |
| 18 | A tab whose condition fails; then every tab given a condition | Not in the navigation, no query; the check blocks publishing | EDT-13.5 |
| 19 | A panel hidden on a phone, seen in a computer window 500 px wide | Shown | EDT-13.1 |
| 20 | A choice of type with the options bar and map, in a panel; one with six metrics | A segmented control of two icons in the header, each named; a list. The panel keeps its box when the option changes | EDT-12.6 |
| 21 | A bar with two metrics and "split by"; the types offered as options of a choice | Only types where the three items find a place; the table always; `pie` absent | EDT-12.7 |
| 22 | A choice with bar, map and table; "show as table" from the panel menu | The option table of the control is taken; one state in the view state | EDT-12.7 |
| 23 | In the workshop, the option map taken and its color scale changed; back to bar | The bar as it was; the map keeps its scale; the items are the same in both | EDT-12.8 |
| 24 | A reader with North selected and one level drilled switches bar, table, bar | Selection and level kept in each; the first return to bar asks nothing | EDT-12.9 |
| 25 | A panel with choices of type and metric; a third one added; the same panel at its smallest size class | Both in the header, type first; the action dimmed with the reason; both under "Options" | EDT-12.10 |
| 26 | An option renamed to a name of 60 characters in a panel 6 columns wide | The control is a list showing the option taken, its name ended with "…" and whole on pointer and focus; no name cut inside a segmented control | EDT-12.11 |
| 27 | A choice of metric with an icon on two of its three options; "icons alone" asked; then icons on the three, two of them equal | "Icons alone" dimmed with the reason; then offered, and the two options with the same icon keep their names in view | EDT-12.12 |

## To verify

- The shortcut table of EDT-7.12 against the reserved list of NAV-10.3 on Windows, macOS and
  Linux, before the version that ships the editor.

## Review link

Review link, not an authority (CHT-1.7): https://claude.ai/artifact/Byf36ecpCxTsWnqVViAuEi
