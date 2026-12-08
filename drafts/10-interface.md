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
