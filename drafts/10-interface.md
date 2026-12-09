# 10. Interface (draft, in parts)

## 10.1 Design system (approved 2026-12-08)

### Layers of values
- **Primitive values:** the scales below (colors, sizes, spacing). Nothing else exists.
- **Semantic values:** roles that point to a primitive value (`surface`, `text`, `text-muted`,
  `border`, `action`, `selection`, `positive`, `negative`, `warning`). Light and dark mode are two
  sets of semantic values over the same scales; dark mode is chosen step by step, never an
  automatic inversion.
- **Component values:** a component uses only semantic values. A literal color, size or duration
  in a component fails CI.
- All values live in the door `design/` as CSS custom properties (9.8).

### Color
| Scale | Steps (light to dark) | Use |
|---|---|---|
| Blue (brand) | `#e8f1fc #cfe2fa #a3c8f5 #6ea8ee #3b87e3 #1463c9 #0e4a99 #0b3a78 #0a2d5c` | Action `#1463c9`; selection `#e8f1fc`; action in dark mode `#5aa2f5` |
| Cool gray | `#ffffff #f6f7f9 #eceef2 #e3e6ea #c9ced6 #9aa3af #6f7985 #5b6470 #3d454f #252b33 #16191d #0e1116` | Surfaces, borders, text |
| Orange (highlight) | `#f47230` (light), `#e76624` (dark) | One highlighted mark in a chart; never an action, never a state |
| States | positive `#0b7a3b` / `#3ecf7a`; negative `#c62828` / `#ff7b72`; warning text `#7a4d00` on `#fff4dc` | Always with a sign and a text, never color alone |

- Text has a contrast of at least 4.5:1 on its surface; large text (24 px or more) and marks at
  least 3:1. A CI check computes it for every pair of semantic values, in both modes.
- The company brand (4.1) replaces the blue scale: the administrator gives one color, Ceyx
  derives the scale, runs the same checks and refuses a color that fails.

### Chart colors
- Categorical, in fixed order, never cycled: light `#257de0 #f47230 #00b894 #f2a600 #ee7fac
  #008a17 #6a4ce2 #ec4647`; dark `#338ced #e76624 #00a888 #d28e05 #e24d8b #0aac23 #9887ef
  #eb6263`. A ninth series folds into "Other" (when the model gives it) or small multiples.
- Verified 2026-12-08 on Ceyx's surfaces (`#ffffff`, `#171b22`): separation between adjacent
  colors under color blindness at least 10 (OKLab ΔE × 100, target 8), under normal vision at
  least 20 (floor 15). In light mode four colors are below 3:1 against the surface, so identity
  is never by color alone: direct labels or the table view are always present.
- A member keeps its color in every chart and at every drill level of a dashboard (D-5).
- Magnitude: one hue, `#e8f1fc` to `#0b3a78`. Two directions: orange `#c2410c` to blue `#0e4a99`
  through neutral gray `#e3e6ea`. Never a rainbow.
- The palette check runs in CI for both modes; a palette change that fails it is rejected.

### Type
- Interface typeface: Inter, variable, self-hosted (decision of the maintainer, 2026-12-08).
- Six sizes and no other: 40/600 main figure; 28/700 screen title; 18/600 panel title; 15/400
  text; 14/400 table value; 12/500 label. No text below 12 px.
- Figures always tabular (`font-variant-numeric: tabular-nums`) and right-aligned in columns.
- Numbers and dates in the format of the person's language (`Intl`); the minus sign is U+2212.

### Space, shape, layers
- Spacing: multiples of 4: 4, 8, 12, 16, 24, 32, 48.
- Radius: 6 controls, 12 panels, full for chips.
- Layers: 0 panel (border only), 1 menus and notices, 2 dialogs. In dark mode a higher layer is
  a lighter surface, not a stronger shadow.
- Two densities, chosen by each person: comfortable (row 44 px) and compact (row 32 px). Touch
  targets are at least 44 px on touch screens in both.
- Focus: a 2 px ring in the action color, 2 px away, on every focusable element, always visible
  with the keyboard.
- Screen widths: phone under 640, tablet 640 to 1023, computer 1024 to 1439, wide 1440 or more.

### States every component has
Default, hover, pressed, focus, selected, disabled, loading (skeleton of the final shape), empty
("no results" with its cause and an action), error (cause, request identifier, retry). Empty is
never drawn like error (SC-12).

### Motion
- Three durations: 120 ms response to touch; 200 ms open and close; 320 ms transform (chart marks
  changing value, drill, tab change).
- Marks transform from their old value to the new one; they never jump. Leaving is fast,
  arriving is soft (ease-out).
- Under "reduced motion" of the system, nothing moves: changes are immediate.

### Icons
Lucide (9.8), 1.5 px stroke, sizes 16, 20 and 24, in the text color; an icon-only button has an
accessible name.

### Reference mockup
"Ceyx · Sistema de diseño (boceto 2)", reviewed by the maintainer outside the repository.

## 10.2 Layout of a dashboard: sizes of every panel (approved 2026-12-08, D-11)
Applies to every panel: charts, KPI cards, tables, pivot tables, maps, texts, filters, containers.

- **Grid:** 24 columns on a computer; rows of 16 px. Panels snap to the grid and never overlap,
  so the reading order is the same on screen, on paper, with the keyboard and for a screen reader.
- **Dashboard width,** chosen by the author: full, or centered with a maximum.
- **Height of a panel,** one of three modes: fixed (the rows the author gave); automatic (grows
  with its content up to a maximum, then scrolls inside); fill (takes the free height of the
  screen).
- **A panel adapts to its own size, not to the screen's.** Each panel type defines what it shows
  at each size class (large, medium, small, very small): a chart moves its legend below, then
  uses direct labels, then becomes a sparkline with its main figure. Each type has a minimum size
  and a suggested size.
- **Screens:** 24 columns on a computer, 12 on a tablet, one stacked column on a phone. The
  rearrangement is automatic and deterministic (reading order). The author MAY change the order
  per screen, hide a panel on a phone, and return to automatic. At 200 % zoom the dashboard
  rearranges into fewer columns; nothing is cut.
- **Containers** with their own inner grid: group, inner tabs, accordion, section with a title.
  Sections are the outline of the "one long page" navigation.
- **Author tools:** alignment guides, match sizes, distribute space, multiple selection, compact
  gaps; move and resize with the keyboard and with buttons, without dragging (WCAG 2.5.7).
- **Reader:** any panel opens full screen. Nothing shifts while loading: the skeleton has the
  panel's exact size. A panel outside the view does not query until it is near.
- **Fit to screen** mode: the tab fills the screen exactly, without scrolling (wall screens).
- Everything above is part of the dashboard definition (parity, D-9).

## 10.3 KPI card (approved 2026-12-08, D-12)
Only the value is required; the author turns every other part on or off.

| Part | Content |
|---|---|
| Value (required) | The figure; format: compact, decimals, currency, unit. The exact value on hover and one click to copy it |
| Title, icon, description | The metric's name or the author's; the description from the model when it gives one (Menura 1.4.0), else the author's |
| Comparisons (up to 3) | Against the previous period, the same period of the previous year, a target, another metric; each shows the difference, the percentage or the compared value |
| Direction | Up is good, down is good, or neutral; it sets the sign and the color |
| Target | Progress bar and percentage of the target; the target is a metric of the model or a fixed number of the author, marked "author's reference" |
| Trend | Sparkline (line, area or bars) with marks for minimum, maximum and last |
| Status by thresholds | Ranges set by the author on the value, the percentage of the target or the change; shown with icon and text |
| Secondary values (up to 3), mini ranking (first 3 members), author note | — |
| "Data as of" and receipt | Always reachable; the author chooses whether they show on the card |

Rules:
1. Every figure is its own Accipiter query, all in one batch. Ceyx computes only what PRI-2
   allows, marked "calculated in Ceyx".
2. Like with like: a period in progress is compared with the same elapsed part of the other
   period, and the label says exactly what is compared (for example "1–8 Dec against 1–8 Nov").
3. No base value, or a base of zero: "no basis for comparison"; never an infinite or zero
   percentage. A negative base: only the difference in value, with the reason.
4. A metric that is a percentage shows its change in percentage points.
5. A target in another unit or currency is refused by the check.
6. A figure that does not fit steps down through the type sizes, then uses compact notation; a
   number is never cut with an ellipsis.
7. "No value" is never drawn as zero.
8. The last, incomplete period of a trend is drawn dashed.
9. A figure changes with a soft transition; no invented intermediate numbers are ever shown.
10. Comparison labels come from a fixed vocabulary generated by Ceyx.
11. In a row of cards, values, titles and trends align across cards. In a KPI grid the author
    chooses a shared or an own scale for the trends.
12. When the card is small, optional parts hide in an order of priority the author can change.
13. Variants: single card, KPI grid, a card repeated per member. It reacts to cross-filter; a
    click can drill, open another dashboard or show it as a table; "What changed" and export
    apply. States: loading, no results, error, stale data.
14. A screen reader reads it as a sentence.
15. The editor shows how many queries the card costs.

Waiting: forecast and anomalies in the trend, when the model gives them.

## 10.4 Screens and navigation (approved 2026-12-08, D-13)

### Screens

Every screen has its own address. A person only reaches the screens their role allows.

| Screen | Who | What it is for |
|---|---|---|
| Sign-in | everyone | One button that goes to the company's identity provider. Ceyx never asks for a password. |
| Home | signed-in | Recent, favorites, shared with me. |
| Folders | signed-in | Every dashboard the person may see, as a list or as cards with a thumbnail. |
| Dashboard | signed-in | View, filter, explore, export. Inner views: a tab, one panel full screen, the receipt, presentation. |
| Editor | author | The same dashboard with building tools, on a draft. Publishing is a separate step. |
| History | author | Published versions; view one, return to one. |
| Trash | author | Deleted items, recoverable for a time. |
| Administration | administrator | People and groups, company brand, public links, service status. |
| Preferences | signed-in | Theme, density, language, number format, preferred navigation layout. |
| Public view | no session | A dashboard opened by a public link: no app frame, no editing. |
| Notice screens | everyone | Not found, no permission, offline, session expired. Each says what happened and what to do. |

"Not found" and "no permission" look the same to a person without access, so that the existence
of a dashboard is never revealed.

### App frame

- Computer and tablet: a narrow bar on the left (Home, Folders, Favorites, Administration) that
  expands on request, and a top bar with search, the command palette and the person's menu.
- Inside a dashboard the left bar collapses by itself, so the dashboard's own navigation is the
  only side bar on screen. One control or one shortcut brings it back.
- Phone: a bottom bar within reach of the thumb (Home, Search, Filters, More).
- Presentation and public view have no app frame.

### Navigation inside a dashboard

**One structure, four layouts.** The author builds the structure of the dashboard once, as a
tree of groups and tabs. A group has a name, an optional icon, and holds tabs or other groups.
Grouping is optional: a dashboard can be a flat list of tabs, or mix loose tabs and groups. The
tree has at most three levels. A layout is only a way to show the tree; changing the layout
never changes or loses anything.

The author chooses one of four layouts. A reader can choose another for themselves; the choice is
kept per person and per dashboard and changes nothing for anyone else. In a public view the
choice lasts for the visit.

| Layout | How it shows the tree | Best for |
|---|---|---|
| Tabs on top | First level in a row; the children of the chosen group in a second row; a third level in a menu. | Few groups with few tabs. |
| Side bar | The whole tree, with groups that open and close. Collapses to icons; pointing at an icon opens its children. | Large dashboards. |
| Pages | One tab at a time, in tree order: previous and next (each named), points to jump, a counter. | Going through in order; presenting. |
| One long page | Every tab as a section of one page; groups are headings. An outline marks the current section and jumps to any. | Reports read top to bottom and printed. |

The tree:

- The order of the tree is the order everywhere: in the four layouts, in the command palette,
  in print and in export.
- A group may have its own tab (a summary). Without one, choosing the group opens its first
  visible tab.
- A tab can be kept out of the navigation ("detail tab"). It is reached only by a drill or a
  link from a panel; it shows where the person came from and a way back.
- A group with no tab the person may see is absent. An empty group is shown only in the editor.
- In the editor the author builds the tree by dragging, with a keyboard and a click alternative
  for every move (9.4). The editor suggests the side bar when the tree is large.
- Moving or renaming a tab or a group never breaks an address: addresses use permanent
  identifiers.

Rules common to the four layouts:

- A path (group › group › tab) is always visible; each part goes up to that level.
- Every item of the navigation is a real link: it can be opened in a new browser tab and copied.
- A filter has a level: the whole dashboard, one group, or one tab. It is kept while the person
  moves inside its level. A tab with a filter or a selection of its own shows a mark in the
  navigation.
- A tab the person may not see is absent, not disabled.
- In the collapsed side bar an item without an icon shows its initials.
- Pointing at a tab shows a preview of its content. The preview is drawn from the last result
  the person already received; it never runs a query by itself.
- Too many items for the space: the rest go to a "more" menu; nothing is cut.
- The side bar has its own search when the tree is large, remembers per person which groups are
  open and its width, and can be resized.
- On a phone the path on top opens the whole tree, and a sideways swipe goes to the neighboring
  tab. The long page stays a long page.
- In the long page, a section loads its data when it comes close to the screen.

Moving between tabs:

- The frame of the new tab is drawn at once (speed target of 4.1); the old tab never stays
  frozen on screen.
- Coming back to a tab in the same visit restores its scroll position and its state. Results
  already received and still fresh are shown again without a new query; they live only in the
  memory of the browser tab (results are never stored, 8).
- Personal views (4.1) open from a menu beside the path: a view restores tab, filters and
  selections. The author's default view is always first.
- Opening a dashboard from Home shows the author's default view and offers "return to where you
  were".
- Screen mode (SC wall display) uses the Pages layout and can advance by itself at an interval
  the author sets.

### One application, nothing is redrawn without need

- Ceyx is a single-page application: after the first load the browser never reloads the page.
  Moving between screens, tabs, layouts and filters happens inside the same page.
- Changing tab replaces only the content area. The app frame, the navigation, the filter bar
  and the path stay in place; they are not drawn again.
- Changing a filter, a selection or a drill level never rebuilds a panel. The panel keeps its
  frame, title, axes and legend; only its data changes, and the marks move from the old values
  to the new ones (motion of 10.1). An axis or a legend changes only when the new data requires
  it, and then with a transition.
- While new data is on its way the panel keeps showing the previous data with a quiet "updating"
  mark; it never goes blank and never flashes a placeholder. The placeholder is only for the
  first load of a panel.
- Only the panels a change affects ask for data; the others are not touched.
- If an answer arrives for a state the person already left, it is discarded; the screen never
  shows data of an older filter.

### Never losing the place

- The editor saves the draft by itself; leaving it never loses work. "Edit" opens the editor on
  the same tab, and closing it returns to the same place.
- When the session expires, the person signs in again and returns to the same address and state.
- Every panel has its own address (the panel full screen), with a "copy link" action.

### Accessibility of navigation

- A "skip to content" link is the first stop of the keyboard on every screen.
- After a navigation the focus moves to the heading of the new screen or tab, and the change is
  announced to a screen reader.
- The title of the browser page is "tab · dashboard · Ceyx", so history and open tabs are
  readable.
- The tree is exposed as a tree (levels, open or closed, position) in every layout.

### Command palette

- Opens with Ctrl+K (Cmd+K) or the search button; works on every screen.
- Finds dashboards, tabs, panels, metrics, filters and actions; recent items first.
- Lists only what the person may see and do (PRI on permissions applies; the server filters).
- Each action shows its keyboard shortcut beside it.
- Every action available with the pointer is available here. It is built from the same
  capabilities list the assistant uses (D-9), so the two never differ.
- Fully usable by keyboard and by a screen reader.

### The address holds the state

- The address holds: dashboard, tab, filters, selections, drill level, the "as of" date and the
  panel shown full screen. Opening it gives the same view, always under the opener's permissions.
- Back and forward undo and redo each step (tab, filter, selection, drill). Typing in a field
  and scrolling the long page do not add steps.
- A state too long for an address is stored by the server and the address carries a short
  identifier. A stored state holds no data and no permissions.
- Reloading never loses the place. An address with a filter the dashboard no longer has opens
  the dashboard and says which part could not be applied.
- Addresses use the dashboard's permanent identifier plus a readable name; renaming a dashboard
  or a tab never breaks an old address.

### Transitions

- Moving between screens uses the browser's view transitions where available: the element the
  person acted on grows into the next screen. Without that support the change is immediate.
- Durations follow 10.1; with "reduce motion" there is no movement.
- A transition never delays data: the next screen draws its frame at once and fills as results
  arrive.

### Keyboard

Everything is reachable without a pointer. "?" shows the full list. Shortcuts with a single
letter are off while typing in a field and can be turned off in Preferences.

| Action | Shortcut |
|---|---|
| Command palette | Ctrl+K |
| Next / previous tab | Ctrl+] / Ctrl+[ |
| Go to tab 1 to 9 | Alt+1 to Alt+9 |
| Open filters | F |
| Panel full screen | Enter |
| Back | Esc |
| Undo / redo | Ctrl+Z / Ctrl+Y |
| Show or hide the side bar | Ctrl+B |

The final list is checked against browser and screen-reader shortcuts before it is fixed
(not yet verified).

### Reference mockup

Review mockup (Spanish, for the maintainer): https://claude.ai/artifact/WsMKQGGBj3PRm2XkFt3CP4

## 10.5 The dashboard inside: filters, chips, panel states, receipt (approved 2026-12-08, D-14)

### Parts of the dashboard screen

From top to bottom, always in this order:

1. Header: path, title, personal views, "data as of" with its time zone, and the actions the
   person may use (share, export, receipt, edit).
2. Filter bar.
3. Chip row: everything that is changing what the person sees.
4. Content: the panels on the grid of 10.2.

The header and the filter bar stay in view. When the person scrolls down, the filter bar shrinks
to one line. In presentation and in print the bar becomes a line of text with the applied values.

### Filters

**Scope.** Every filter has one scope, set by the author:

| Scope | Applies to | Where it is shown |
|---|---|---|
| Dashboard (default) | every tab | the filter bar, on every tab |
| Group | the tabs of one group | the filter bar, while inside the group |
| Tab | one tab | the filter bar, on that tab, drawn distinct |
| Panel | one panel | the header of that panel |

**Kinds of control.**

- List of values: one or several; search; "all"; "all except".
- Dates: a fixed range or a relative one ("last 30 days", "this month", "previous year").
  Relative ranges are resolved against the reference time of the session, never the clock of
  the browser. Weeks, fiscal periods and the first day of the week follow the calendar of the
  model. The control shows the resolved dates beside the relative phrase, and marks a period
  that is not complete yet.
- Range of numbers, on a field of the model.
- Yes or no.
- Cascade: the values of one filter are limited by another (country, then city).
- Top N and parameters, where the model gives them (Menura 1.4.0 and 1.6.0).
- Waiting: a filter on the result of a metric (Menura F2).

**Values of a list.**

- They come from a query, under the permissions of the person; a person never sees a value
  they could not see in the data.
- A long list is searched on the server and loaded in parts; it is never loaded whole.
- Values that have data under the other filters come first. Values that have none are not
  hidden: they are listed after, dimmed, and can still be chosen. So the person sees what
  exists and what the current filters leave out.
- "No value" is its own entry in the list, distinct from an empty text.
- Several values can be pasted at once (for example a column copied from a spreadsheet). Ceyx
  says how many were matched and lists the ones not found.
- A list of values is kept in the memory of the browser tab for the visit; it is not stored.
- A chosen value that no longer exists (a default of the author, an old address) stays in its
  chip marked "not found", and the panels say so; it is never dropped in silence.

**What the author can set.**

- A default value. A relative date is a valid default.
- Required: the panels that depend on it wait, with "choose X", and ask nothing until then.
- Locked: the reader sees the value but cannot change it.
- Which panels ignore the filter. A panel that ignores a filter says so in its header.
- One selection or several; whether "all except" is offered.

**Rules.**

1. No invisible filters. Every filter that changes a number can be seen: in the bar, in the
   chips, in the panel or in the receipt. A filter fixed by the author is listed as fixed.
2. A filter applies to a panel only when the panel's data has that field, as the model defines
   it. Where it does not apply, the panel says "X does not apply here"; it never shows a
   misleading result.
3. A filter of a narrower scope adds to the broader ones. When the two leave nothing, the panel
   says which two filters exclude each other.
4. A change applies at once. A list with several choices applies when it closes. The author can
   switch a heavy dashboard to an "Apply" button.
5. One change, one request: all the panels a change affects travel together (batch of the
   query service, at most 50 per request; more are split).
6. "Reset" returns to the author's default view, not to "no filters". Each filter also resets
   alone.
7. Every change of a filter is one step of undo and of the browser's back (10.4).
8. The permissions of the person are applied by the query service on top of everything. Ceyx
   states that they apply and never lists them.

### The reach of a filter, in view

A person must never wonder which panels a filter touches.

- While a filter is open or has the focus, the panels it reaches are outlined and the ones it
  does not reach are dimmed. Closing the filter returns everything to normal.
- A panel that a filter in use does not reach carries a permanent, quiet mark in its header:
  "Region does not apply" (the data has no such field) or "ignores Region" (the author decided).
  The two reasons are always told apart.
- The mark is a word and an icon, with the dimming as a complement; it never depends on color
  alone, and the panel stays fully readable.
- The reverse view: the count in a panel's header opens the list of what applies to it and
  what does not, with the reason.
- In the editor the same view is the interaction map (D-10), extended to filters: one place to
  see and change which filter reaches which panel.
- Moving to another dashboard by a link or a drill carries the filters whose field exists
  there; the ones that cannot be carried are listed once, not dropped in silence.

### Chips

One vocabulary for everything that narrows the data. Three kinds, told apart by color, by a
word and by an icon, never by color alone:

| Kind | Comes from |
|---|---|
| Filter | the filter bar |
| Selection | a mark or a cell the person chose (cross-filter, D-10) |
| Drill | the level the person went down to (D-5) |

- A chip reads as a short phrase: field, relation, values ("Region: North, South +3"; "Channel:
  all except Stores").
- Clicking a chip edits it; its × removes it. A locked chip has no ×.
- Order: from the broadest scope to the narrowest, then in the order they were added.
- Too many for one line: the line scrolls on a phone and folds into "+N" on a computer; nothing
  is hidden without a count.
- The header of every panel shows how many filters, selections and drill levels apply to it;
  opening it lists them all.

### Parts of a panel

- Header: title, optional description, the count of what applies, notes of the author, menu.
- Menu: full screen, show as table, export, "What changed", receipt, copy link. Every chart can
  be shown as a table.
- The menu shows on pointer over or focus; on touch a "more" button is always visible. All of
  it is reachable by keyboard.
- The header never pushes the content: its height is fixed per density (10.1).

### States of a panel

| State | What the person sees |
|---|---|
| First load | A skeleton with the shape of the panel's type. Only the first time. |
| Updating | The previous data, slightly dimmed, and a thin progress line. Never blank. |
| Ready | The data. New values enter with a transition (10.4). |
| No results | "No data with these filters", the filters, and one way out. Never drawn as zero. |
| Waiting for a filter | "Choose X to see this panel". No query is made. |
| Partial | The data, with "showing N of M" when a limit cut the rows. |
| Not current | The data, with its "as of" date marked, when it is older than the dashboard's. |
| Error | What happened, what to do, a code for support, "Retry". |

Rules:

- An answer faster than 200 ms shows no mark at all. After 10 s the panel shows the time passed
  and offers to cancel.
- A cancelled or abandoned request is dropped by Ceyx, and the query service stops the work
  too (verified in the chapter "Contracts", CON-9.5: Accipiter API-6.2).
- The error of one panel never affects another panel.
- Errors use fixed kinds, each with its own text: no permission, the model changed (a field no
  longer exists), time limit, result too large, service not available, no connection. The text
  never contains a query, a value of the data or a technical trace (ERR codes of Ceyx).
- The size of a panel never changes between states, so nothing on the page moves.
- A spinner is used only inside a button for a short action; never in a panel.
- Order of loading: the panels in view first, in reading order; the ones below load when they
  come close to the screen.
- When a request for several panels fails in part, the panels that got their answer show it;
  only the others show an error.
- Every state is announced to a screen reader once, without interrupting.

### Freshness

- The header shows "data as of" (the reference time of the session) and the time zone.
- "Refresh" opens a new session and asks again for the panels in view.
- Ceyx refreshes by itself only in screen mode.

### The receipt

- Every result shown has a signed receipt, verified by the Ceyx server before the result
  reaches the browser (8). A result whose receipt cannot be verified is not shown: the panel
  gives an error.
- The receipt of a panel opens from its menu; the receipt of the dashboard gathers those of all
  its panels in the state on screen.
- First in plain words: what was asked (metrics and fields by their business names), the
  filters, selections and drill applied, who asked and when, "data as of" and time zone, model
  and its version, what was calculated in Ceyx (PRI-2), number of rows, state of the signature.
- Technical detail one step further: identifier, signature, key. Copy and download.
- The receipt travels with exports and with print (D-10).
- Any number on screen leads to its receipt: the menu of the panel, or the menu of the value.
- "Why are these two numbers different?": two receipts can be compared (the one on screen with
  one from a file, from a colleague's link or from "What changed"). Ceyx lists the differences
  in plain words: filters, "data as of", version of the model, person, calculation. It compares
  receipts only; it never shows data of the other person.
- A receipt from a file can be opened in Ceyx to check its signature (4.1, verify a receipt).
- The exact fields are fixed in the chapter "Receipt", from the contract of the query service.

### Phone

- A "Filters" button with a count opens a sheet from the bottom with all filters; the chip row
  is one line that scrolls.
- The menu of a panel opens as a sheet from the bottom.
- Touch targets of 44 px (10.1).

### Reference mockup

Review mockup (Spanish, for the maintainer): https://claude.ai/artifact/SBcgYZ7s8Lyeg3PoKNbdvG

## 10.6 Quality of charts and of motion (approved 2026-12-08, D-15)

These rules hold for every chart, whatever its type. The catalog of types and the rules of each
type are in the chapter "Charts".

### Parts

- The title and the description live in the header of the panel (10.5), never inside the plot.
- The plot has: marks, axes, grid, legend or direct labels, value labels, reference values,
  notes of the author. Each part is optional and has an automatic default.
- A person who gives only the intent of a chart gets these defaults (D-9); the same intent
  always gives the same chart.

### Axes and grid

1. The axis of a bar or of an area starts at zero, always. A line may use a range that does not
   start at zero.
2. Four to six ticks, on round numbers. The unit is said once (in the subtitle or the axis
   title), not on every tick. Large numbers are shortened by the rules of the language.
3. A time axis writes each level once: the month on every tick, the year only where it changes.
4. Labels are never drawn at an angle. Long names: two lines, then fewer labels, then cut with
   the full name on pointer or touch. For long names the default is horizontal bars.
5. Grid: light horizontal lines only; no frame around the plot.
6. One scale per chart by default. A second scale is allowed only in the combined chart (bars
   and a line): each axis is titled, each series says which axis it uses, and the check of the
   editor (D-9) proposes two aligned panels as the clearer choice.
7. A logarithmic scale is a choice of the author and is labeled as such.
8. Time is continuous: a period without data keeps its place on the axis. Dates use the time
   zone of the session.
9. With negative values the zero line is drawn stronger and bars grow from it in both
   directions.
10. Small panels of one chart share one scale by default. The author may link the scale of
    several panels of a tab, so that they compare honestly, or free each one; a panel with its
    own scale beside linked ones says so.
11. When data changes the axis adjusts with it. In the Highlight and Compare modes of D-10 the
    axis stays fixed, so the person compares against the same ruler.
12. An extreme value is never cut in silence. The author may cut the axis; the cut mark and the
    true value are then shown on the bar.

### Order

- Categories are ordered by value, largest first, unless the field has an order of its own
  (time, or an order the model declares). "Other" and "no value" always go last.
- The person can change the order from the chart; it is a step of undo and travels in the
  address.

### Color

1. Color follows the member, never its position: the same member has the same color in every
   panel of the dashboard and under any filter or order.
2. Eight categorical colors (10.1), in fixed order. A ninth series is never given a new color:
   the smallest go to "Other", or the chart is split in small panels.
3. A quantity uses one hue from light to dark; a quantity with a middle point uses two hues and
   a neutral middle.
4. The colors of states (good, warning, bad) are reserved and always come with a word or an icon.
5. Text is never in the color of a series: names and values use the text colors.
6. The author may fix the color of a member for the whole dashboard (for example, a brand).
7. Fills are flat. No gradients, shadows or 3D on marks.

### Marks

- Bars: rounded 4 px at the data end, square at the base; 2 px between neighbors; a maximum
  thickness of 48 px, so few bars do not become blocks; a minimum of 4 px.
- Lines: 2 px. Markers only on few points, on pointer, and for a point with no neighbors.
- Areas: a 2 px line on top and a light fill.
- Stacked parts and overlapping marks are separated by 2 px of the surface color.
- A missing value is a gap, never a zero. A period not yet complete is dashed (as in 10.3).
- One single point is drawn as a point with its value, not as a line.

### States of a mark

The same five states in every chart, so a person learns them once:

| State | Look |
|---|---|
| Rest | The color of its series. |
| Pointer over | The mark is emphasized; the others step back slightly. |
| Selected | Full color with an outline; the rest dimmed (D-10). |
| Dimmed | Lighter, still readable and still reachable. |
| Keyboard focus | The focus ring of 10.1. |

Pointing at a name in the legend emphasizes its series. A color never changes to show a state:
color is identity; states use emphasis, outline and dimming.

### Names and values

- One series: no legend. Up to four series: the name beside the mark (the end of the line),
  no legend when the names do not collide. More: a legend on top, in the order of the marks.
- Value labels are selective: by default the last, the maximum and the minimum. "All" is a
  choice of the author and labels that collide are dropped, never overlapped.
- The format of a number comes from the model where it gives one, else from the author; the same
  metric has the same format in every panel. Figures use tabular digits.
- Within one chart all value labels use the same number of decimals. The detail window always
  gives the exact value.
- Numbers and dates are written by the rules of the person's language and region.
- No text in a chart is smaller than 12 px.
- A note of the author is tied to a point of the data (a date, a member), not to a place on the
  screen: it follows its point through filters and sizes. When its point is filtered out the
  note leaves with it, and the panel says how many notes are not in view.

### Detail window (pointer, touch, keyboard)

1. One design for every chart: a heading (the category or the date), then one row per series
   with its mark, its name and its exact value.
2. On lines and areas a vertical guide shows all the series at that point.
3. It appears at once, beside the mark, never over it, and never leaves the screen.
4. The area that reacts is larger than the mark: the nearest mark answers.
5. Touch: one touch shows it and it stays; a touch outside closes it.
6. Keyboard: the arrows move between marks and the window follows; Enter opens the actions.
7. Fixed, it offers the actions of the mark: filter, exclude, drill, receipt (D-5, D-10).
8. It shows only values that came from the query service or the calculations of PRI-2.

### The chart adapts to its size

- A chart adapts to the size of its own panel (10.2). Parts leave in this order: value labels,
  legend, axis titles, tick labels, axes. The smallest form keeps only the shape.
- Too many categories for the space: the main ones and "Other (N)", or the chart scrolls.
  Marks are never squeezed below their minimum.
- Very many points: the line is reduced to what the pixels can show, keeping every maximum and
  minimum. The reduction is of drawing only; values and exports are complete.
- Up to a set number of marks the chart is drawn as vector; above it, on a canvas. The look is
  the same in both. Print uses vector or a high-resolution image.

### Looking closer

- Dragging along a time axis selects a range and offers two actions: look closer (only this
  chart) or filter (D-10). On touch, two fingers do the same.
- Looking closer changes no data and no other panel. The chart says it is not showing the whole
  range, and one action returns to it.

### Reference values

- A target, an average or a limit drawn on a chart is the result of a query or a constant the
  author typed, and is labeled as one or the other. Ceyx does not compute them (PRI-2).

### Motion

Motion has one purpose: that the eye follows what changed. Times and curves are those of 10.1.

| Change | Motion |
|---|---|
| First load | Marks grow from the base, all together. |
| Data changes (filter, selection) | Each mark moves from its old value to the new; axes adjust at the same time. |
| Order changes | Marks slide to their new place. |
| A member enters or leaves | It fades in or out; the others make room. |
| Drill | The mark the person chose opens into its parts (chapter "Pivot and drill"). |
| Type of chart changes (editor) | Cross-fade. |

Rules:

1. A mark is the same member before and after: motion never swaps identities.
2. Numbers never show invented intermediate values: labels, ticks and the detail window change
   to the new value at once (as in 10.3).
3. A new change during a motion starts from where the marks are; motions do not queue.
4. The chart answers to pointer, touch and keyboard during a motion.
5. 60 frames per second (4.1). Above a set number of marks the motion becomes a cross-fade;
   Ceyx never animates at the cost of dropped frames.
6. No decorative motion: nothing bounces, spins, loops or draws itself slowly.
7. With "reduce motion" there is no movement: the change is immediate, with a fade of opacity.
8. Motion never delays reading: a person can read the new values from the first frame.
9. All marks of a change move together; there is no cascade from one mark to the next.
10. Color does not animate: a mark never passes through the color of another member.

### Each rule is a test

- Every rule of this section that can be measured has a test: the drawing of each type of chart
  in each state is compared with an approved image, in light and dark, in the four sizes; motion
  is measured in frames per second on the reference dashboards of 4.1.
- The same data, size and theme give the same drawing, pixel for pixel, so the comparison is
  exact.
- An accessibility check (9.4) runs on every type of chart.

### For everyone

- Identity never depends on color alone: a name or a legend is always present; textures are
  available for print in black and white and for high-contrast modes.
- The palettes of light and dark are separate and each is validated (10.1).
- Every chart has a sentence that summarizes it for a screen reader, and "show as table" (10.5).
- Marks are reachable by keyboard, with a visible focus ring (10.1).

### Never drawn

Bars that do not start at zero; 3D, shadows or gradients on marks; a rainbow for a quantity; a
value on every point by default; a ninth color; labels at an angle.

### Reference mockup

Review mockup (Spanish, for the maintainer): https://claude.ai/artifact/MBMRgwEuAje7TkSNYW4M9p

## 10.7 Pivot table and drill (approved 2026-12-08, D-16)

This section fixes what the person sees and does. The queries behind it, the limits and the
cases are in the chapter "Pivot and drill". It builds on D-5 (drill) and D-10 (cross-filter).

### Pivot table: structure

- Four areas: rows, columns, values, filters. Any number of fields in rows and in columns;
  several metrics, laid across the columns or down the rows.
- Two forms for the rows: compact (one column, children indented) and by columns (one column
  per level).
- A node opens and closes; a whole level opens and closes ("open to level N"); the same on the
  columns. Opening everything first says how many rows it will bring. What was open is
  remembered in the personal view.
- The plain table is the same component with no field on columns: one engine, one behavior, one
  set of tests for table and pivot table.
- With several metrics the author chooses whether the metric is the first or the last level of
  the header.
- Comparison columns (previous period, same period of the previous year) come from the model's
  own comparisons (Menura CTX), asked from the query service; Ceyx adds only the difference and
  the percentage difference of PRI-2.
- The author sets the starting form. Where the author allows it, a reader can move fields
  between areas and add a field from a list the author approved; the result is the reader's
  personal view. Every move by dragging has a click and a keyboard alternative (9.4).

### Totals

1. Every subtotal and every total is its own query; Ceyx never adds the cells on screen (D-5).
   So totals are right for metrics that cannot be added: distinct counts, ratios, averages.
2. Subtotals per level, above or below their children; grand totals of rows and of columns.
   The author shows or hides each.
3. A total is the total of what the filters define, not of the rows in view. When "top N" hides
   members, an "Other" row carries the rest (Menura 1.4.0), so the rows in view and the total
   agree; without "Other", the total says "of all, not only of the rows shown".
4. A total that the query service cannot give for a metric is left empty with the reason; it
   is never replaced by a sum.

### Size

1. The table is never cut. Rows and columns are drawn only while in view and loaded in blocks
   as the person scrolls, in both directions. Speed target of 4.1.
2. The number of rows and of columns is asked first, so the scroll bar is true from the start.
3. Cells on their way are skeleton cells; the table never jumps and never shows a blank area.
4. A block that fails shows its error in place, with "Retry"; the rest of the table stays.
5. Above a limit of columns Ceyx says so before asking and proposes a way out (fewer levels on
   columns, a filter, an export).
6. Row height is fixed per density (10.1); a long name uses up to two lines, then is cut with
   the full name on pointer or touch.
7. All the blocks of a table come from the same session of the query service, so the table is
   of one moment in time however long the person scrolls.
8. Memory has a ceiling: blocks far from view are released and asked again when needed, so a
   phone can scroll a very large table without failing.
9. The speed target is a test: a scripted scroll over the reference table of 4.1 must hold 60
   frames per second in CI.

### Freeze, order, columns

- Row headers and column headers are frozen always. The person can also freeze any column, to
  the left or to the right, and the row of grand total.
- Inside a long group the row of its parent stays in view under the header, so the person always
  knows which group the rows belong to.
- Order by several columns, in sequence (first by one, ties by the next).
- Pin rows to compare: any rows can be pinned under the header and stay in view while the rest
  scrolls. A pinned row keeps its path, and one action returns it to its place.
- Swap rows and columns in one action.
- A header of the rows has its own search and "keep only" / "exclude" for the members chosen.
- A group of columns closes into its subtotal and opens again.
- Order by any column, including one exact column of a nested header (for example the sales of
  one quarter), by name, or by the order of the model. Children stay under their parent. Order
  is done by the query service, never on the rows already loaded.
- "Top N" per level, with "Other" (Menura 1.4.0).
- Columns: width by dragging, fit to content by double click, reorder of metrics, hide. Widths
  set by the author belong to the dashboard; those of a reader to the personal view.
- Rows without data are hidden by default; the author can show every member.

### Cells

- Format of the number per metric (10.6). "No value" is an empty cell or a dash, the author
  chooses; never a zero.
- Format by value: bar in the cell, color scale, icons of state, rules with limits the author
  types or against another value of the row. The number is always shown beside it. The scale is
  per column and per level: subtotals and totals never enter the scale of the detail.
- A small trend chart in a cell is its own query, sent in the same batch as its block.
- Numbers align to the right on the decimal point, text to the left, and each header aligns
  with its data. The unit is said once in the header. A metric can be shown in thousands or
  millions; the receipt and the exports keep the exact value.
- Reading aid: the row and the column under the pointer or the focus are lightly marked.
- "What changed" marks the cells that changed (4.1). A note of the author can be tied to a cell
  (a member of the rows and one of the columns) and follows it (10.6).
- Calculations in cells, only those of PRI-2: difference and percentage difference against the
  previous column; percentage of the row total, the column total, the parent or the grand
  total; rank within the column or within the parent. Each is marked as calculated in Ceyx and
  listed in the receipt.
- Variance in the cell: a difference or a percentage difference (against the previous period,
  the previous year or a target) can be drawn as a bar from a common zero line, positive to one
  side and negative to the other, with the number beside it. The author says whether "more" is
  good or bad for the metric; the state colors of 10.1 follow that, always with the sign.
- Waiting for the model: running total, moving average, groups of members made by hand, rows
  defined by a formula (statements such as a profit and loss), irregular hierarchies.

### Working with the table

- Selection as in a spreadsheet: a cell, a range, several ranges, a whole row or column.
- Copy takes the selection with or without headers and pastes cleanly into a spreadsheet.
- Ceyx shows how many cells are selected. It does not show their sum or average (PRI-2).
- Menu of a cell: filter by, exclude, drill, order, "What changed", receipt of that number.
- Cells and headers are sources of cross-filter (D-10).
- Search inside the table finds members by name, also in parts not loaded yet.
- Every action on the table (open, order, freeze, width, move a field) is one step of undo.
- Keyboard: arrows, Home and End, Page Up and Down, with Ctrl to the edges; Enter opens or
  closes a node; the table is exposed as a tree grid, and a screen reader reads for each cell
  its row path, its column path and its value.

### Export and print

- Excel keeps the structure: nested headers, row groups that open and close, frozen panes,
  number formats, format by value. Totals are written as values with a note of their origin,
  not as formulas, because they are not sums.
- CSV and Parquet are flat, with one column per level.
- Always complete, with the limits and the ways out of SC-9. The receipt goes with it.
- Print repeats the headers on every page and never cuts a row.

### Pivot table on a phone

- The first column stays frozen while the person scrolls sideways.
- A touch on a cell opens a sheet with the full path of its row and column, the exact value and
  the actions.
- "Cards" view: each row as a card with its values one under another.

### Drill

What D-5 fixed stays. This adds how it looks and moves.

1. **Three ways to go down.** In place (the chart or the node shows the next level); beside
   (the next level opens in a side panel and the original stays in view with the chosen mark
   emphasized); to a detail tab or another dashboard (10.4).
2. **The path.** A row of buttons shows the levels passed. A button goes up to its level; its
   menu changes to a sibling member without going up and down again.
3. **Break down by.** Besides the path the author defined, the person can choose the next
   field at the moment of drilling, from the fields the author approved. The path built this
   way is shown, kept in the address and can be saved in a personal view.
4. **Linked panels.** The author can link panels that share a hierarchy: drilling in one moves
   the others.
5. **Motion.** The chosen mark opens into its parts; going up, the parts join again into the
   mark (two steps of the long duration of 10.1 at most). The member keeps its color (D-5).
   With "reduce motion" the change is immediate.
6. **Context is kept.** Order, "top N", the form of the chart and the scale mode are kept per
   level; coming back to a level already seen is immediate and asks nothing again (D-5).
7. **Before going down.** Ceyx asks how many members the level has (D-5); above the limit for
   the type of chart it says so and offers a scrolling table.
8. **Phone.** A touch shows a bar of actions at the bottom: Drill down, Break down by, Filter,
   Receipt. The path scrolls sideways.
9. **Where it shows.** Chips (10.5), the address (10.4), undo, export of the level in view, the
   receipt.
10. **Pivot table.** Opening a node is drilling in place; the columns drill the same way.
11. **Knowing before going.** The action says what waits below: "Drill down · 14 cities" (the
    count D-5 already asks). A mark that can go down shows it on pointer over and on focus. At
    the last level the action is not offered; a detail tab or another dashboard is, when the
    author defined one.
12. **Several at once.** With several marks chosen, drilling shows the next level of all of them
    together, grouped by their parent.
13. **Compare with a sibling.** From a level, "compare with…" puts a sibling beside it (North
    beside South) as small panels with one shared scale (10.6).
14. **Time.** Drilling on time keeps one continuous axis: year, quarter, month, day, only the
    levels the model allows (D-5).
15. **Failure.** When the next level cannot be brought, the chart stays at its level and says
    why; a drill is never left half done. A level with no data says so.
16. **For the author.** A path a reader built with "break down by" can be kept by an author as
    the path of the panel; a level opened beside can be added to the dashboard as a new panel.

17. **Breakdown tree.** The same drill, seen as a tree that grows to the side: the total, then
    its members at the first level, then the members of the one chosen, and so on, with every
    level passed in view at once. Each node shows its value and a bar on the scale of its own
    level. Choosing another member of a level changes the branches after it. The field of each
    next level is the author's path or "break down by". Each level is its own query (D-5). It
    is a way to show any panel with levels, and also a type of panel the author can place. On a
    phone the levels are stacked, the last one open.

Waiting: the list of rows one by one (Menura F4); a proposal of which field explains a change
most (Nucifraga, 6.7).

### Reference mockup

Review mockup (Spanish, for the maintainer): https://claude.ai/artifact/EVGiEa7PiEzgRAyyr7skNP

## 10.8 The dashboard editor (approved 2026-12-09, D-19)

This section fixes what the author sees and does. It builds on SC-7, section 2.5 (draft and
published), 10.2 (layout), D-9 (parity) and PRI-2 (what Ceyx may compute). Authors work on a
computer (scope); a tablet or a phone shows the draft but does not edit it.

### Principles of the editor

1. **The editor is the dashboard.** The author edits the real dashboard, with real data, in
   place. There is no separate design surface and no "preview" that looks different.
2. **Every action is an edit operation** of the public dashboard definition (D-9). The editor
   has no private function: what it does, a program can do through the same operations.
3. **Nothing is lost.** Every change is saved to the draft by itself; every change can be
   undone.
4. **Nobody sees a draft.** Readers keep the published version until the author publishes.
5. **The editor never invents data.** A panel under construction shows real results or says
   what it still needs; never sample numbers.
6. **Same application rules** (10.4): entering or leaving the editor does not reload; a change
   to one panel redraws only that panel.

### Parts of the screen

| Part | Place | Holds |
|---|---|---|
| Editor bar | Top | Name, draft state ("Saved", "Saving", "Not saved: no connection"), undo, redo, screen preview (computer, tablet, phone), "Check", "View as reader", "Publish" |
| Add | Left, collapsible | Three lists: Data (catalog), Panels (types), Patterns |
| Canvas | Center | The dashboard itself, with the grid of 10.2 |
| Properties | Right, collapsible | What is selected: a panel, a filter, a tab, a group or the dashboard |
| Structure | Left, second view | The tree of groups, tabs and panels of the dashboard |

Both side areas collapse so that the canvas shows the dashboard at the reader's width. The
widths of the side areas are remembered per author.

### Starting

- **Empty:** a canvas that says how to add the first panel.
- **From a pattern:** a professional arrangement (for example summary with KPI row, trend and
  breakdown; comparison against target; detail with pivot table). A pattern has empty places
  that say what kind of metric or field fits each. Patterns are dashboard definitions: the
  administrator can add the company's own.
- **From a metric:** the author picks a metric in the catalog and Ceyx proposes a first tab
  (the figure, its trend, its breakdown by the fields the model marks as main). The proposal is
  deterministic: the same metric and model give the same tab.
- **From another dashboard:** duplicate, as a new draft in the author's personal folder.

### The catalog in the editor

- Search by name, description and synonym; results grouped by dataset; each item shows its
  kind (metric, field, date), unit, description and certification mark.
- Only what the author may ask appears (the catalog comes from Accipiter with the author's
  identity).
- An item that cannot be combined with what the selected panel already has is shown dimmed,
  with the reason; it is never hidden (the rule of 10.5 for values without data).
- Hovering or focusing an item shows a small card: description, unit, a sample of its members
  (fields) and the datasets it belongs to.
- **Add by typing:** the author writes names of the catalog in one box ("sales by region by
  month"); Ceyx matches the words against names and synonyms of the catalog, shows what it
  understood as chips the author can correct, and builds the suggested panel. It is matching of
  names by fixed rules, not an assistant: the same text and catalog give the same panel, and a
  word that matches nothing is said, never guessed.
- **Where is it used:** from an item, the list of panels and filters of this dashboard that use
  it; choosing one goes to it.

### Building a panel

1. **Three ways, same result:** drag an item from the catalog onto the canvas; press Enter on
   it; or choose a panel type first and fill its places.
2. **Places.** Every panel type declares its places (for a chart: value, by, split by, small
   multiples, detail window, filters of the panel; for a pivot table: rows, columns, values,
   filters). Items are dropped on a place or added from its "+" button. A place says what it
   accepts and how many.
3. **Suggested chart.** From the kinds of the chosen items (a date, one field with few members,
   two metrics...) Ceyx proposes one panel type by fixed rules and lists the other fitting
   types. A type that does not fit the data is offered dimmed, with the reason.
4. **Changing the type keeps the choices:** each item moves to the equivalent place of the new
   type; what has no place is kept aside in the panel, visible, until the author removes it.
5. **Results at every step.** Each change runs the query and updates the panel with the states
   of 10.5. A panel that still lacks something says exactly what ("Add a metric").
6. **Cost in view.** The properties show how many queries the panel makes and Accipiter's
   estimate for them; a heavy panel is warned before it is saved (SC-7), with what would make
   it lighter.
7. **Calculations.** The author may add only the four calculations of PRI-2 (difference,
   percentage difference, percentage of one value over another, rank), chosen from a list,
   never typed as a formula. Everything else is a metric of the model.
8. **Comparison** (previous period, same period last year, target) is one switch; it uses the
   model's time rules.
9. **Format** comes from the model (unit, decimals). The author may only shorten (thousands,
   millions) and choose the number of decimals shown; never change the unit.
10. **Broken reference.** When a metric or field of a panel no longer exists or was renamed,
    the panel says so and the editor offers the replacement the model declares, or a search.
    "Replace a metric in the whole dashboard" does it for every panel at once, as one step of
    undo.

### Library of panels

- An author saves a panel to a folder as a **library panel**, with a name and a description. It
  follows the folder's permissions (section 2).
- Placing a library panel offers two ways, stated in plain words: **linked** (it stays one
  panel: a change to it reaches every dashboard that uses it) or **copy** (independent from
  then on).
- A linked panel carries a mark in the editor. Editing it says first how many dashboards use
  it and lists the ones the author may see; the author changes it for all, or unlinks it here.
  Size, position and the filters that reach it belong to each dashboard, not to the library
  panel.
- A change to a linked panel is published with the library panel, by its own history; each
  dashboard's history says which version of it was in use.
- Deleting a library panel in use is refused, with the list of where it is used.

### Working on the canvas

- **Select:** click, or Tab and Enter. Several: Shift+click or a rectangle drawn on the canvas.
  A container is selected by its edge or from the structure.
- **Direct editing:** a title, a text or an axis name is edited where it is. Legend, axes and
  labels are selected on the chart itself and their options open in Properties.
- **Move and resize** with the grid, guides and tools of 10.2. While a panel moves, the others
  make room with the motion of 10.6; the result is the one the reader will see.
- **Small bar on the selected panel:** change type, duplicate, move to another tab, full
  width, delete; the rest is in Properties and in the context menu.
- **Copy and paste** panels within the dashboard, to another tab and to another dashboard.
  **Copy look** takes colors, labels and format from one panel to others.
- **Insert between:** dragging over the border between two panels opens a place there.
- **Empty area:** the "+" of an empty area adds a panel of the suggested size for that gap.
- **Delete** asks nothing: it is undone with one step.
- **Lock** a panel in its place; **zoom** the canvas out to see a whole tab and back to the
  reader's size (the real size is always one key away).
- **See the states:** for the selected panel, the editor shows how it looks with no results,
  waiting for a filter, partial, in error and at each size class (10.2, 10.5), so the author
  checks them without waiting for them to happen. These views carry no figures.
- Every action above has a keyboard path and a button; dragging is never the only way
  (WCAG 2.5.7).

### Properties

Three groups, always in this order: **Data** (places, panel filters, order, limit, comparison,
calculations), **Look** (titles, legend, axes, labels, colors by member, size mode, what hides
first when small) and **Behavior** (cross-filter sent and received, drill path, link to a
detail tab, notes).

- Only the options valid for the selected type are shown.
- An option changed by the author carries a mark and "return to default". Defaults are the
  design system's and the rules of 10.6; an author cannot break a rule of 10.6 (for example a
  bar axis that does not start at zero is not offered).
- With several panels selected, Properties shows the options they share; a change applies to
  all, as one step of undo.

### Structure, tabs and groups

- The structure view shows the tree of 10.4 (groups, tabs) and, inside each tab, its containers
  and panels in reading order. Items are renamed, reordered, moved, duplicated and hidden from
  the tree, by dragging or with the keyboard.
- The navigation layout (10.4) is chosen in the dashboard's properties and seen at once.
- A panel is moved or copied to another tab from the tree or its small bar.
- The tree marks which panels have a warning of the check.

### Filters in the editor

- A filter is added by dragging a field to the filter bar or from "+ Filter". Its control
  follows the field's kind (10.5) and can be changed.
- **Scope in view:** with a filter selected, every panel it reaches is outlined and the others
  dimmed, as the reader sees it (10.5); panels are added to or taken out of the scope by
  clicking them.
- Default values, required filters ("waiting for filter"), cascades and order in the bar are
  set in the filter's properties.
- A filter that reaches no panel is a finding of the check.

### Interactions in view

"Interactions" mode draws, for the selected panel, which panels it filters and which ones
filter it (D-10), and its drill path (D-5). Each relation is turned on or off there. Nothing
that acts on another panel is hidden in a menu only.

### Choices for the reader

The author may let the reader change, in a panel or in several at once, without editing:

- **the metric shown,** among the ones the author lists;
- **the field it is seen by,** among the ones the author lists;
- **the date level** (day, week, month, quarter, year) and **the panel type,** among the
  fitting ones.

A choice is a control like a filter: it sits in the panel or in the filter bar, shows as a
chip when it differs from the author's default, travels in the address and in personal views,
and is undone with "Reset". Each combination is checked like any panel; one that cannot be
combined is not offered.

### Show or hide by condition

- A panel or a container may be shown only when a condition holds: a filter has (or has not) a
  value, a filter has exactly one value, a reader's choice has a given option, or the screen
  is a computer, tablet or phone.
- Conditions are chosen from lists, never typed. They look only at filters, choices and screen;
  never at data values (a rule on data is "format by value", not visibility).
- The remaining panels take the free place in reading order, with the motion of 10.6; the
  editor shows every hidden panel dimmed with its condition, and the structure marks it.
- A hidden panel makes no query. The rule "no invisible filters" (10.5) holds: a filter control
  is never hidden while it has a value.

### Buttons

A button panel does one thing, chosen from a list: go to a tab, apply a saved view, set or
clear filters, open a detail tab, open the receipt, export, or open an address of the list the
administrator allows. A button says what it does in its text; it never runs code (PRI-16).

### Detail window made by the author

Besides the standard detail window (10.6), the author may put in it up to three more values
and one small panel (for example the trend of the member under the pointer). The small panel
is one query, asked only after the pointer rests 300 ms [Default] on the mark, with the state
"updating"; on touch and keyboard it opens the same way as the standard one.

### Look of the whole dashboard

- **Theme:** light, dark or the reader's; density (comfortable, compact); the palette among
  the design system's own (chart palettes stay Ceyx's: scope, company brand). A theme changes
  tokens, never the rules of 10.6.
- **Colors by member** are set once for the dashboard (10.6: color follows the member): the
  author assigns palette colors to members, and every panel uses them.
- **Format by value** has one rule editor for every panel type (KPI card, table, pivot, chart
  marks): ranges on the value, on the percentage of a target or on the change, each with color,
  icon and text, never color alone.

### Speed, measured

"Speed" shows, for each panel of the tab, how long it took and where: Accipiter's time, the
Ceyx server's, and drawing in the browser; plus the number of queries, which ones came from
the cache, and the opening time of the tab against the target of the scope. It orders panels
from slowest and says what would make each lighter. Figures are measured in the author's
visit, marked as such.

### Screens

- The screen preview shows the tab at computer, tablet and phone widths (10.2) with real data.
- On tablet and phone the author may change the order, hide a panel and return to automatic.
  The canvas says "arranged by hand" when it is.
- The preview is the reader's code, not an imitation.

### Texts, images and notes

- Text blocks: headings, bold, italic, lists, links; no HTML (PRI-16).
- **Live values in text:** a number in a text is inserted from the catalog and is a live value
  with its receipt; a number typed by hand that looks like a figure is flagged by the check
  (D-9).
- Images from the dashboard's own files, with a required description for screen readers.
- Notes on charts (scope): the author selects a date, a range or a point and writes the note.

### Draft, undo, conflict

- **Saving:** each edit operation is saved to the draft as it happens; the bar says the state.
  Without connection the editor keeps working, says "Not saved", and saves when it returns;
  closing the tab with unsaved changes warns.
- **Undo and redo** of every operation, with no limit within the visit; the list of steps
  shows each one in words ("Moved Sales by region") and returns to any of them. An operation
  on many panels is one step.
- **Draft versions:** the draft keeps restore points (by time and before each large change);
  the author returns to one or names one.
- **Two authors:** the editor shows who else has the draft open. Whoever saves second gets the
  notice of 2.5 with the two versions side by side and chooses: keep mine as a copy, take
  theirs, or review the differences. Nothing is overwritten silently. Editing together at the
  same time is not part of 1.0.
- **Leaving** the editor never loses work: the draft stays and the dashboard list marks "with
  unpublished changes".

### Check

"Check" runs the three levels of D-9 (form, catalog, quality rules) on the draft and lists the
findings.

- Each finding: seriousness (blocks publishing, warning, advice), the place, the reason in
  plain words and, when there is one, a fix applied with one click (undone like any step).
- Choosing a finding takes the author to the panel and selects it.
- Also shown: queries and estimated cost per tab, panels that exceed the opening time target
  (scope, speed), and accessibility findings (missing title or description, color as the only
  sign, text contrast in author's colors).
- The check also runs by itself as the author works; panels with findings carry a discreet
  mark. Only findings that block stop publishing.

### View as reader, publish

- **View as reader** shows the draft without tools, with the author's own identity and
  permissions. The editor reminds the author that other people may see other data by their
  permissions (2.4). Ceyx does not show data "as another person": identity is never borrowed.
- **Publish** opens a summary: the changes since the published version in plain words (panels
  added, removed, changed; filters; structure), the result of the check, and an optional
  note for the history. Publishing needs the person (D-9).
- After publishing, readers with the dashboard open receive the notice "new version" and
  change when they choose (10.4, never losing the place).
- **History:** every published version with who, when and the note; any two are compared with
  the same summary; an earlier one is restored as a new draft.

### The definition and the assistant

- "View definition" shows the dashboard definition as text, read-only, to copy or download;
  "Import" creates a draft from a definition after the check.
- When an assistant or a program proposes changes (D-9), the editor shows them as a list of
  operations in plain words, each one previewed on the canvas and accepted or rejected one by
  one or all together; accepted changes are steps of undo and the history says who proposed
  them.

### Never in the editor

- Formulas typed by the author, free SQL, HTML or scripts (PRI-2, PRI-16, scope).
- Sample or invented data.
- An option that exists only in the editor and not in the definition (D-9, tested in CI).
- Seeing data with another person's identity.

### To verify

- Linked library panels need the storage chapter to keep a library panel as its own
  write-once object with versions, and the dashboard definition to reference it by version.
- Keyboard shortcuts of the editor against the browser's and screen readers' (as in 10.4).

Verified in Accipiter's specification: "check and estimate" (JOB-7) says whether a request is
valid and its cost class (`light`, `medium`, `heavy` or `unknown`) without running it; when
the class is `unknown` the editor says "cost not known" and never invents one. "What can be
combined" (DIS-3.2) gives, for the chosen metrics, the fields that fit; it is a help, and
"check and estimate" confirms (DIS-3.4).

### Reference mockup

Review mockup (Spanish, for the maintainer): https://claude.ai/artifact/Byf36ecpCxTsWnqVViAuEi
