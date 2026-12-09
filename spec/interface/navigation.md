# 10.4 Screens and navigation

## NAV-1 Screens

Every screen has its own address. A person only reaches the screens their role allows.

| Screen | Who | What it is for |
|---|---|---|
| Sign-in | everyone | One button that goes to the company's identity provider. Ceyx never asks for a password. |
| Home | signed-in | Recent, favorites, shared with me. |
| Folders | signed-in | Every dashboard the person may see, as a list or as cards with a thumbnail. |
| Dashboard | signed-in | View, filter, explore, export. Inner views: a tab, one panel full screen, the receipt, presentation, screen mode. |
| Editor | author | The same dashboard with building tools, on a draft. Publishing is a separate step. |
| History | author | Published versions; view one, return to one. |
| Trash | author | Deleted items, recoverable for a time. |
| Model explorer | signed-in | What the person may ask: datasets, fields and metrics, read-only (10.10). |
| Administration | administrator | Folders and grants, public links, people, library, resources (brand, maps), modules, activity, health (ADM-2). |
| Module screens | by the module's permissions | The screens of a hosted module, inside the frame (11.7). |
| Preferences | signed-in | Theme, density, language, number format, preferred navigation layout. |
| Public view | no session | A dashboard opened by a public link: no app frame, no editing. |
| Notice screens | everyone | Not found, no permission, offline, session expired. Each says what happened and what to do. |

"Not found" and "no permission" look the same to a person without access, so that the existence
of a dashboard is never revealed.

## NAV-2 App frame

- **NAV-2.1.** Computer and tablet: a narrow bar on the left (Home, Folders, Favorites, Model, Administration) that
  expands on request, and a top bar with search, the command palette and the person's menu.
- **NAV-2.2.** Inside a dashboard the left bar collapses by itself, so the dashboard's own navigation is the
  only side bar on screen. One control or one shortcut brings it back.
- **NAV-2.3.** Phone: a bottom bar within reach of the thumb (Home, Search, Filters, More).
- **NAV-2.4.** Presentation, screen mode and public view have no app frame. Presentation is a person
  showing a dashboard full screen and moving by hand; screen mode is a wall display that runs
  alone (NAV-3.21).
- **NAV-2.5.** A hosted module adds its sections to the left bar, under Ceyx's own, in the order of its
  manifest (CON-20). A person sees only the sections their permissions allow; with no module
  installed the bar shows none.

## NAV-3 Navigation inside a dashboard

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

- **NAV-3.1.** The order of the tree is the order everywhere: in the four layouts, in the command palette,
  in print and in export.
- **NAV-3.2.** A group may have its own tab (a summary). Without one, choosing the group opens its first
  visible tab.
- **NAV-3.3.** A tab can be kept out of the navigation ("detail tab"). It is reached only by a drill or a
  link from a panel; it shows where the person came from and a way back.
- **NAV-3.4.** A group with no tab the person may see is absent. An empty group is shown only in the editor.
- **NAV-3.5.** In the editor the author builds the tree by dragging, with a keyboard and a click alternative
  for every move (9.4). The editor suggests the side bar when the tree is large.
- **NAV-3.6.** Moving or renaming a tab or a group never breaks an address: addresses use permanent
  identifiers.

Rules common to the four layouts:

- **NAV-3.7.** A path (group › group › tab) is always visible; each part goes up to that level.
- **NAV-3.8.** Every item of the navigation is a real link: it can be opened in a new browser tab and copied.
- **NAV-3.9.** A filter has a level: the whole dashboard, one group, or one tab. It is kept while the person
  moves inside its level. A tab with a filter or a selection of its own shows a mark in the
  navigation.
- **NAV-3.10.** A tab the person may not see is absent, not disabled.
- **NAV-3.11.** In the collapsed side bar an item without an icon shows its initials.
- **NAV-3.12.** Pointing at a tab shows a preview of its content. The preview is drawn from the last result
  the person already received; it never runs a query by itself.
- **NAV-3.13.** Too many items for the space: the rest go to a "more" menu; nothing is cut.
- **NAV-3.14.** The side bar has its own search when the tree is large, remembers per person which groups are
  open and its width, and can be resized.
- **NAV-3.15.** On a phone the path on top opens the whole tree, and a sideways swipe goes to the neighboring
  tab. The long page stays a long page.
- **NAV-3.16.** In the long page, a section loads its data when it comes close to the screen.

Moving between tabs:

- **NAV-3.17.** The frame of the new tab is drawn at once (speed target of 4.1); the old tab never stays
  frozen on screen.
- **NAV-3.18.** Coming back to a tab in the same visit restores its scroll position and its state. Results
  already received and still fresh are shown again without a new query; they live only in the
  memory of the browser tab (results are never stored, 8).
- **NAV-3.19.** Personal views (4.1) open from a menu beside the path: a view restores tab, filters and
  selections. The author's default view is always first.
- **NAV-3.20.** Opening a dashboard from Home shows the author's default view and offers "return to where you
  were".
- **NAV-3.21.** Screen mode (SC-4) uses the Pages layout and can advance by itself at an interval
  the author sets.

## NAV-4 One application, nothing is redrawn without need

- **NAV-4.1.** Ceyx is a single-page application: after the first load the browser never reloads the page.
  Moving between screens, tabs, layouts and filters happens inside the same page.
- **NAV-4.2.** Changing tab replaces only the content area. The app frame, the navigation, the filter bar
  and the path stay in place; they are not drawn again.
- **NAV-4.3.** Changing a filter, a selection or a drill level never rebuilds a panel. The panel keeps its
  frame, title, axes and legend; only its data changes, and the marks move from the old values
  to the new ones (motion of 10.1). An axis or a legend changes only when the new data requires
  it, and then with a transition.
- **NAV-4.4.** While new data is on its way the panel keeps showing the previous data with a quiet "updating"
  mark; it never goes blank and never flashes a placeholder. The placeholder is only for the
  first load of a panel.
- **NAV-4.5.** Only the panels a change affects ask for data; the others are not touched.
- **NAV-4.6.** If an answer arrives for a state the person already left, it is discarded; the screen never
  shows data of an older filter.

## NAV-5 Never losing the place

- **NAV-5.1.** The editor saves the draft by itself; leaving it never loses work. "Edit" opens the editor on
  the same tab, and closing it returns to the same place.
- **NAV-5.2.** When the session expires, the person signs in again and returns to the same address and state.
- **NAV-5.3.** Every panel has its own address (the panel full screen), with a "copy link" action.

## NAV-6 Accessibility of navigation

- **NAV-6.1.** A "skip to content" link is the first stop of the keyboard on every screen.
- **NAV-6.2.** After a navigation the focus moves to the heading of the new screen or tab, and the change is
  announced to a screen reader.
- **NAV-6.3.** The title of the browser page is "tab · dashboard · Ceyx", so history and open tabs are
  readable.
- **NAV-6.4.** The tree is exposed as a tree (levels, open or closed, position) in every layout.

## NAV-7 Command palette

- **NAV-7.1.** Opens with Ctrl+K (Cmd+K) or the search button; works on every screen.
- **NAV-7.2.** Finds dashboards, tabs, panels, metrics, filters and actions; recent items first.
- **NAV-7.3.** Lists only what the person may see and do (PRI on permissions applies; the server filters).
- **NAV-7.4.** Each action shows its keyboard shortcut beside it.
- **NAV-7.5.** Every action available with the pointer is available here. It is built from the same
  capabilities list the assistant uses (PRI-24), so the two never differ.
- **NAV-7.6.** Fully usable by keyboard and by a screen reader.

## NAV-8 The address holds the state

- **NAV-8.1.** The address holds: dashboard, tab, filters, selections, drill level, the "as of" date and the
  panel shown full screen. Opening it gives the same view, always under the opener's permissions.
- **NAV-8.2.** Back and forward undo and redo each step (tab, filter, selection, drill). Typing in a field
  and scrolling the long page do not add steps.
- **NAV-8.3.** A state too long for an address is stored by the server and the address carries a short
  identifier. A stored state holds no data and no permissions.
- **NAV-8.4.** Reloading never loses the place. An address with a filter the dashboard no longer has opens
  the dashboard and says which part could not be applied.
- **NAV-8.5.** Addresses use the dashboard's permanent identifier plus a readable name; renaming a dashboard
  or a tab never breaks an old address.

## NAV-9 Transitions

- **NAV-9.1.** Moving between screens uses the browser's view transitions where available: the element the
  person acted on grows into the next screen. Without that support the change is immediate.
- **NAV-9.2.** Durations follow 10.1; with "reduce motion" there is no movement.
- **NAV-9.3.** A transition never delays data: the next screen draws its frame at once and fills as results
  arrive.

## NAV-10 Keyboard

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

## Reference mockup

Reference mockup, reviewed by the maintainer: https://claude.ai/artifact/WsMKQGGBj3PRm2XkFt3CP4
