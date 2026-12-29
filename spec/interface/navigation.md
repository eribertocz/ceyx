# 10.4 Screens and navigation

The screens of Ceyx, the frame around them, how a person moves inside a dashboard, the keyboard,
personal views and Home. Review link (never the authority, which is the approved reference image
of CHT-1.7): https://claude.ai/artifact/WsMKQGGBj3PRm2XkFt3CP4

## NAV-1 Screens

- **NAV-1.1.** The screens are these, and no other:

| Screen | Who | What it is for |
|---|---|---|
| Sign-in | everyone | One button that goes to the company's identity provider (NAV-13). Ceyx never asks for a password. |
| Home | signed-in | Search, favorites, recent, shared with me (NAV-12). |
| Folders | signed-in | Every dashboard the person may see, as a list or as cards with a thumbnail (NAV-12). |
| Dashboard | signed-in | View, filter, explore, export. Inner views: a tab, one panel full screen, the receipt, presentation, screen mode. |
| Editor | author | The same dashboard with building tools, on a draft. Publishing is a separate step. |
| History | author | Published versions; view one, return to one. |
| Trash bin | author | Deleted items, recoverable for a time (ROL-5.4). |
| Model explorer | signed-in | What the person may ask: datasets, fields and metrics, read-only (10.10). |
| Administration | administrator | Folders and grants, public links, people, library, resources (brand, maps), modules, activity, health (ADM-3). |
| Module screens | by the module's permissions | The screens of a hosted module, inside the frame (11.7). |
| Preferences | signed-in | Language, formats, theme, contrast, density, motion, patterns, shortcuts and the preferred navigation layout (`preferences`, CON-19.6). |
| Public view | no session | A dashboard opened by a public link: no app frame, no editing. |
| Notice screens | everyone | Not found, no permission, offline, session expired. Each says what happened and what to do. |

- **NAV-1.2.** Every screen has its own address. A person reaches only the screens their role
  allows (ROL-2.5); the others are absent from the frame and from the palette.
- **NAV-1.3.** "Not found" and "no permission" are one screen with one text for a person without
  access, so that the existence of a dashboard is never revealed (PRI-8, ERR-1.5).
- **NAV-1.4.** The password field of a public link (CON-18) accepts paste and password managers
  (`autocomplete="current-password"`) and has a "show" switch.
- **NAV-1.5.** "Help" is in the person's menu on every screen with a frame, and in the footer of
  the sign-in, notice and public screens: always the same place, the same name and the same
  order. In the person's menu they are two items, after Preferences and before "Sign out":
  "Help", a link that opens the help address of the configuration (`help`) in a new tab, absent
  when no address is configured; and "Keyboard shortcuts", a dialog titled with its name that
  lists the shortcuts of the current screen (NAV-10.6), absent when the screen has none, as every
  screen until NAV-10.5 is built.

- **NAV-1.6.** **The texts of 0.2.0.** The screens and the frame of 0.2.0 use exactly the keys of
  the table "The texts of the screens of 0.2.0" (`interface/navigation-texts.md`), with these values; the texts of the codes
  are those of ERR-5.10: each text of SGN-10.1 that is the message of a code is that code's
  title (`error.sign_failed.title`, `error.sign_no_role.title`…), and "Your session ends in
  <time>." is `session.ending.minutes` (the whole minutes left, rounded down) or, under one
  minute, `session.ending.seconds` (the whole seconds left); the text follows the time, counted
  from the arrival of the event, and only the opening of the dialog is announced. Not answered,
  it stays at 0 until `session_ended`; a new `session_ending` replaces it. A text a later version adds enters the table with its rule. Spanish addresses the
  person as *usted*. A screen's name is one key, `screen.<name>`, for its title and every place that opens it. A name of a language is written in that language (`language.es`
  "Español" in both catalogs); the names of the `formats` locales are written in the language
  of the interface.
- **NAV-1.7.** **The addresses of 0.2.0.** Home is `/` and Preferences `/preferences`: the Home
  item of the bars is a Link to `/`, and Preferences a link item of the person's menu to
  `/preferences` (DSG-10.3). The Shell changes screen with the History API through the Router
  (NAV-9.1). Any other path outside `/api` shows the notice screen "Not found" (NAV-1.3).
- **NAV-1.8.** **Before the root knows.** The root draws nothing, no frame and no skeleton, until
  `GET /installation` has answered (ADM-10). When it cannot be reached the root shows the notice
  screen "Offline"; when its answer is unreadable, the notice screen with the text of its code
  (ERR-5.10). Whether the person is signed in is decided by the Shell's session part, which tells
  the root to draw the Sign-in screen or the frame. When 400 ms have passed without that answer, it
  shows the logo that says "wait" (IDY-3).
- **NAV-1.9.** **Signing out in the browser.** "Sign out" sends `POST /signout` (CON-45.6). On its
  answer the browser goes to the answer's `address` when it has one, otherwise to `/`. When the
  server cannot be reached the person stays where they are, under the notice of ERR-5.4; any other
  failure shows the notice with the text of its code (ERR-5.10).

## NAV-2 App frame

- **NAV-2.1.** Width of 640 px or more (DSG-5.6): a bar on the left, 56 px wide (Home, Folders,
  Favorites, Model, Administration), that expands to 240 px on request, and a top bar with
  search, the command palette and the person's menu. The top bar starts with the company logo
  or name (ADM-10.3).
- **NAV-2.2.** Inside a dashboard the left bar collapses by itself, so the dashboard's own
  navigation is the only side bar on screen. One control or one shortcut (NAV-10.5) brings it
  back.
- **NAV-2.3.** Width under 640 px: a bottom bar (Home, Search, Filters, More). It never covers the
  focused element (DSG-5.7). The top bar stays, with the logo and the person's menu; More holds
  the items of the left bar that do not fit in the bottom bar.
- **NAV-2.4.** Presentation, screen mode and public view have no app frame. A presentation is a
  person showing a dashboard full screen and moving by hand; screen mode is a wall display that
  runs alone (NAV-3.21, NAV-3.22).
- **NAV-2.5.** A hosted module adds its sections to the left bar, under Ceyx's own, in the order
  of its manifest (CON-21). A person sees only the sections their permissions allow; with no
  module installed the bar shows none.
- **NAV-2.6.** Pinned items. A person may pin up to 20 dashboards or folders to the left bar
  (`pinned`, CON-19.5), from the menu of the item. They are listed under Ceyx's own sections,
  in the person's order, each a link. A pinned item the person may no longer see is left out
  without notice (CON-19.4).
- **NAV-2.7.** **Until their rules enter.** An item of the bars whose screen or rule has not
  entered is absent, not dimmed: in 0.2.0 the left bar holds Home alone and the top bar the logo
  and the person's menu, and More is absent while it would be empty. The expanded left bar stays
  expanded while the window is open; it is not kept.

## NAV-3 Navigation inside a dashboard

One structure, four layouts: the author builds the structure once (NAV-3.25); a layout is only a
way to show it (NAV-3.23), and who chooses the layout is NAV-3.26.

- **NAV-3.1.** The order of the tree is the order everywhere: in the four layouts, in the command
  palette, in print and in export.
- **NAV-3.2.** A tab group may have its own tab (a summary). Without one, choosing the tab group
  opens its first visible tab.
- **NAV-3.3.** A tab can be kept out of the navigation ("detail tab"). It is reached only by a
  drill or a link from a panel; it shows where the person came from and a way back.
- **NAV-3.4.** A tab group with no tab the person may see is absent. An empty tab group is shown
  only in the editor.
- **NAV-3.5.** In the editor the author builds the tree by dragging, with a keyboard and a click
  alternative for every move (9.5, DSG-5.9). The editor suggests the side bar when the tree has
  more than 12 tabs.
- **NAV-3.6.** Moving or renaming a tab or a tab group never breaks an address: addresses use
  permanent identifiers.
- **NAV-3.7.** A path (tab group › tab) is always visible; each part goes up to that
  level.
- **NAV-3.8.** Every item of the navigation is a real link: it can be opened in a new browser tab
  and copied.
- **NAV-3.9.** A filter has one of the four scopes of DSH-2 (dashboard, tab group, tab, panel) and
  is kept while the person moves inside its scope. A tab with a filter or a selection of its own
  in force shows a mark in the navigation: a dot and the accessible text "has filters".
- **NAV-3.10.** A tab the person may not see, or that a condition hides (`visible_when`, CON-2.7),
  is absent, not disabled.
- **NAV-3.11.** In the collapsed side bar an item without an icon shows its initials: the first
  letter of its first two words.
- **NAV-3.12.** Pointing at a tab, or focusing it, shows a preview after `delay.rest` (DSG-6.1).
  The preview is drawn from the results the browser tab holds for it (NAV-3.18); with none, it is
  the thumbnail of NAV-12.4. It never runs a query.
- **NAV-3.13.** Too many items for the space: the rest go to a "more" menu that states their
  count; nothing is cut.
- **NAV-3.14.** The side bar has its own search when the tree has more than 12 tabs (matching by
  CNV-4). It remembers per person its width (200 to 480 px) and whether it is collapsed, set by dragging or by "Width…" (DSG-5.9), in `preferences.side_bar` (CON-19.6).
- **NAV-3.15.** On a phone (LAY-1.11) the path on top opens the whole tree, and a sideways swipe
  goes to the neighboring tab; previous and next buttons do the same (DSG-5.9). The long page
  stays a long page.
- **NAV-3.16.** In the long page, a section loads its data when it is within one viewport height
  of the visible area (LAY-1.8, DSH-6.7).
- **NAV-3.17.** The frame of the new tab is drawn at once, within the budget of PRF-1.9; the old
  tab never stays frozen on screen.
- **NAV-3.18.** Coming back to a tab in the same visit restores its scroll position and its state.
  A result is "still fresh", and shown again without a new query, only as DSH-6.12 says: it
  belongs to the current opening and to the same view state. Held results live only in the
  memory of the browser tab (PRI-14), within the bound of PRF-3.9.
- **NAV-3.19.** Personal views and the author's named views open from a menu beside the path
  (NAV-11.2).
- **NAV-3.20.** Opening a dashboard without a state in the address (from Home, Folders or search)
  shows the person's "my start" view when one is set, else the author's default view
  (NAV-11.5), and offers "return to where you were" when `recent` (CON-19.5) holds the state in
  which the person last left this dashboard and it differs from the one shown.
- **NAV-3.21.** Screen mode (SC-4) uses the Pages layout and advances by itself every
  `seconds_per_tab` through the tabs the author listed (`screen_mode`, CON-2.21).
- **NAV-3.22.** Screen mode has visible controls, shown on any pointer or key activity and
  hidden after 5 s without it: pause and resume, previous and next. The interval is at least
  5 s per tab. It pauses by itself while any element has keyboard focus or a menu, dialog or
  detail window is open. It starts only for a session of kind `screen` (SGN-4.9) or from the
  dashboard menu by a person, and Escape leaves it (NAV-10.2). With reduced motion it still
  changes tab, without movement (DSG-7.3).
- **NAV-3.23.** The four layouts show the same tree in these ways; changing the layout never
  changes or loses anything:

| Layout | How it shows the tree | Best for |
|---|---|---|
| Tabs on top (`tabs`) | First level in a row; the tabs of the chosen tab group in a second row. | Up to 12 tabs. |
| Side bar (`side_bar`) | Every tab, always in view: each tab group is a section, its name above its tabs, with a line between sections; nothing opens or closes. Collapses to icons, the lines between sections kept; pointing at or focusing an icon shows its name (DSG-6.1). | More than 12 tabs, or many tab groups. |
| Pages (`pages`) | One tab at a time, in tree order: previous and next (each named), points to jump (each a target of DSG-5.4, named after its tab), "n of N". | Going through in order; presenting. |
| One long page (`long_page`) | Every tab as a section of one page; tab groups are headings. An outline marks the current section and jumps to any. | Dashboards read top to bottom and printed. |

- **NAV-3.24.** In the long page the outline lists, in tree order, the tab groups, the tabs and,
  under each tab, its section containers (LAY-1.6). The entry of the section that holds the top
  of the viewport is marked (`aria-current`).
- **NAV-3.25.** The structure of a dashboard is one tree of tab groups and tabs (`structure`,
  CON-2.13). A tab group has a name and an optional icon and holds tabs, never another tab group.
  Grouping is optional: a dashboard can be a flat list of tabs, or mix loose tabs and tab
  groups. The tree has at most two levels: tab groups and the tabs in them.
- **NAV-3.26.** The author chooses one of the four layouts (`navigation.layout`, CON-2). A reader
  may choose another for themselves unless the author fixed the layout (`reader_may_change` =
  `false`); the choice is kept per person and per dashboard (`preferences.navigation`, CON-19.6)
  and changes nothing for anyone else. A person may also set one preferred layout for every
  dashboard whose author did not fix it (`default_navigation`). In a public view the choice
  lasts for the visit.
- **NAV-3.27.** Pinned tabs. In the side bar a person may pin up to 10 tabs of a dashboard. They
  are listed first, under "Pinned", in the order pinned, and stay at their place in the tree
  too. Pins are kept per person and dashboard (`preferences.side_bar`, CON-19.6); a pinned tab
  the person can no longer see is left out without notice (PRI-8).
- **NAV-3.28.** Screen mode updates its data as `screen_mode.refresh` says (CON-2.21, DSH-7.3):
  on new data, at an interval, or never. Each display waits a random time between 0 and 60 s
  before it asks, so that the displays of an installation do not ask together (PRI-19), and
  the whole dashboard updates at once (PRI-10).
- **NAV-3.29.** In screen mode the application reloads by itself, at the next change of tab and
  onto the same address, when a new version of the application is announced and when a graphics
  context is lost. It keeps in memory only the results of the tab shown and of the next one
  (PRF-3.9). A lost session shows the sign-in screen; it never shows old figures as current.

## NAV-4 One application, nothing is redrawn without need

- **NAV-4.1.** Ceyx is a single-page application: after the first load the browser never reloads
  the page, except by NAV-3.29 and when the person asks. Moving between screens, tabs, layouts
  and filters happens inside the same page.
- **NAV-4.2.** Changing tab replaces only the content area. The app frame, the navigation, the
  filter bar and the path stay in place; they are not drawn again.
- **NAV-4.3.** Changing a filter, a selection or a drill level never rebuilds a panel. The panel
  keeps its frame, title, axes and legend; only its data changes, and the marks move from the old
  values to the new ones (DSG-7.2). An axis or a legend changes only when the new data requires
  it, and then with the same transition.
- **NAV-4.4.** While new data is on its way the panel is in the state "Updating" of DSH-6: the
  previous data and its mark; it never goes blank and never shows a skeleton. The skeleton is
  only for the first load of a panel.
- **NAV-4.5.** Only the panels a change affects ask for data; the others are not touched.
- **NAV-4.6.** If an answer arrives for a state the person already left, it is discarded; the
  screen never shows data of an older filter.

## NAV-5 Never losing the place

- **NAV-5.1.** The editor saves the draft by itself; leaving it never loses work. "Edit" opens the
  editor on the same tab, and closing it returns to the same place.
- **NAV-5.2.** When the session expires, the person signs in again and returns to the same address
  and state, as SGN-4.7 and SGN-10 say; a different person gets a fresh page and every figure
  of the earlier one is discarded (SGN-4.11).
- **NAV-5.3.** Every panel has its own address (the panel full screen), with a "Copy link" action
  (NAV-8.6).

## NAV-6 Accessibility of navigation

- **NAV-6.1.** A "skip to content" link is the first stop of the keyboard on every screen.
- **NAV-6.2.** After a navigation the focus moves to the heading of the new screen or tab, and the
  change is announced once through the live region of NAV-6.9.
- **NAV-6.3.** The title of the browser page is "tab · dashboard · Ceyx", so history and open tabs
  are readable.
- **NAV-6.4.** The navigation of a dashboard is a `navigation` landmark named after the dashboard,
  holding lists of links. In tabs on top a tab group is a disclosure button (`aria-expanded`);
  in the side bar it is a section: a list of links named by the tab group's name, which is its
  visible title, and nothing opens or closes. The
  current tab has `aria-current="page"`. Pages adds the links "Previous: <name>" and "Next:
  <name>" and the text "n of N". The `tree` role is used only in the structure view of the
  editor (EDT-9.1).
- **NAV-6.5.** Language of the page and of its parts. The `lang` of the document is the interface
  language (DSG-9.2). Without a session (sign-in, notice and public screens) the language is the
  first of the browser's languages that the interface has, else the installation's default
  (DSG-9.2), with a visible switch. The parts of a dashboard follow NAV-6.7; a public view of a
  dashboard uses the dashboard's `language` (DSG-4.9); a piece that lacks the person's language
  is started in the installation's default and its frame carries that `lang` (CON-20.14).
- **NAV-6.6.** Headings and landmarks. The title of a screen is `h1`, and no heading skips a
  level. Every screen has the landmarks `banner`, `navigation` and `main`. Inside a dashboard,
  NAV-6.8.
- **NAV-6.7.** The author's texts (titles, descriptions, text blocks, notes) carry `lang` = the
  dashboard's `language`; names from the model carry the language the catalog states for them
  (Accipiter DIS-10.2), when it states one.
- **NAV-6.8.** Headings of a dashboard. Its title is `h1`; a tab `h2`; the title of a section or
  a container `h3`; a panel title one level under its container; headings inside a text block
  start one level under their panel and never skip a level. Each panel is one `region`, named
  by its title.
- **NAV-6.9.** Each screen has one polite live region, for what DSH-6.10, NAV-6.2 and ERR-5.6
  announce. `role="alert"` is used only for the end of the sign-in session (SGN-4.7) and for a
  risk of losing work. A notice stays until it is dismissed, or at least 10 s, can be reached
  by a shortcut (NAV-10.5) and never takes the focus.

## NAV-7 Command palette

- **NAV-7.1.** Opens with its shortcut (NAV-10.5) or the search button; works on every screen.
- **NAV-7.2.** Finds dashboards, tabs, panels, metrics, filters, views and actions, matching by
  CNV-4; recent items first.
- **NAV-7.3.** Lists only what the person may see and do (PRI-8, ROL-2.5); the server filters.
- **NAV-7.4.** Each action shows its keyboard shortcut beside it, as the person set it (NAV-10.4).
- **NAV-7.5.** Every action available with the pointer is available here. It is built from the
  same capabilities list a program uses (CON-12, PRI-24), so the two never differ.
- **NAV-7.6.** It is a dialog with a combo box and a list (`role="combobox"`, `listbox`), fully
  usable by keyboard and by a screen reader; the count of results is announced (DSH-6.10).

## NAV-8 The address holds the state

- **NAV-8.1.** The address holds the dashboard and everything of `ceyx.view_state` (CON-8.9): tab,
  filters, choices, selections, drill, what the reader changed in each panel, "as of" and the
  panel shown full screen. Opening it gives the same view, always under the opener's
  permissions.
- **NAV-8.2.** Back and forward undo and redo each step (tab, filter, choice, selection, drill).
  Typing in a field and scrolling the long page do not add steps.
- **NAV-8.3.** A state longer than the limit of CON-8.5 is stored by the server and the address
  carries its identifier (CON-8.6). A stored state holds no data and no permissions.
- **NAV-8.4.** Reloading never loses the place. An address that names something the dashboard no
  longer has opens the dashboard and says which part was not applied (CON-8.4); a chosen value
  that no longer exists stays, marked "not found" (DSH-2.14).
- **NAV-8.5.** Addresses use the dashboard's permanent identifier plus a readable name; renaming
  a dashboard or a tab never breaks an old address.
- **NAV-8.6.** "Copy link" offers two addresses (CON-8.14): "Live view" (the default: current
  data, relative dates resolved at each opening) and "These exact figures" (adds "as of" and the
  reference time of the opening). "Same address, same figures" (PRI-13) holds for the second,
  while Accipiter can still read that data.

## NAV-9 Transitions

- **NAV-9.1.** Moving between screens uses the browser's view transitions where available: the
  element the person acted on grows into the next screen. Without that support the change is
  immediate.
- **NAV-9.2.** Durations follow DSG-7.1; with reduced motion there is no movement (DSG-7.3).
- **NAV-9.3.** A transition never delays data: the next screen draws its frame at once and fills
  as results arrive.

## NAV-10 Keyboard

- **NAV-10.1.** Enter and Space only activate the focused element. Enter on a mark or on a cell
  opens its actions; drill down is Alt+Down and drill up Alt+Up; with a pointer, a double click
  drills. Full screen is a named command with no single-key shortcut.
- **NAV-10.2.** Escape closes only the innermost open layer (tooltip, menu, detail window, dialog,
  sheet, full-screen panel, the inside of a chart or grid, presentation or screen mode), one per
  press. It never moves through the history and never drills up.
- **NAV-10.3.** Reserved combinations. No shortcut uses a character that needs AltGr or Shift on
  the ISO Spanish or the US layout (only letters, digits, the period and named keys), a
  combination the browsers of CIN-5 keep for themselves or use for their own history and tabs,
  or a combination of the screen readers of TST-2.2 (Insert and Caps Lock as modifiers
  included), on Windows, macOS and Linux. A CI test holds the reserved list and fails when a
  default of NAV-10.5 or of EDT-7.12 is on it.
- **NAV-10.4.** Every shortcut can be remapped or turned off in Preferences
  (`preferences.shortcuts`, CON-19.6). A remap that breaks NAV-10.3, or that repeats another
  shortcut of the same context, is refused (`CYX_NAV_SHORTCUT_REFUSED`). Single-key shortcuts
  are off while a text field has focus, and one switch turns all of them off (`single_key`).
- **NAV-10.5.** The default shortcuts, by where the focus is. On macOS Ctrl is Cmd and Alt is
  Option:

| Action | Shortcut | Focus |
|---|---|---|
| Command palette | Ctrl+K | Anywhere; a text editor that uses Ctrl+K keeps it while it has focus |
| Show or hide the side bar | Ctrl+B | Anywhere; a text editor keeps Ctrl+B (bold) while it has focus |
| Go to the notices | Ctrl+. | Anywhere |
| Next / previous tab | Alt+Page Down / Alt+Page Up | Dashboard, editor |
| Next / previous tab | Page Down / Page Up | Presentation and screen mode |
| Open filters | F (single key) | Dashboard, outside a text field |
| Close the innermost layer | Escape | Anywhere (NAV-10.2) |
| Activate | Enter or Space | Any control |
| Actions of a mark or cell | Enter; Shift+F10 or the Menu key | A mark or a cell |
| Select a mark or cell | Space | A mark or a cell |
| Drill down / drill up | Alt+Down / Alt+Up | A mark or a cell that has levels |
| Undo / redo | Ctrl+Z / Ctrl+Shift+Z | Editor; in a dashboard, the browser's back and forward (NAV-8.2) |

  Inside a chart the keys are VIS-14.5; inside a grid TBL-6.10; in the editor EDT-7.12. "Go to
  tab n" and "Panel full screen" are commands of the palette without a default shortcut.
- **NAV-10.6.** Everything is reachable without a pointer. The command "Keyboard shortcuts" of
  the palette and of Help (NAV-1.5) lists every shortcut of the current screen as the person set
  it.

## NAV-11 Personal views and the author's named views

- **NAV-11.1.** A personal view is a named, complete view state (CON-8.2) one person saved over
  one dashboard, with the version it was made on. It holds tab, filters, choices, selections,
  drill and what the person changed in each panel; never "as of" and never the full-screen
  panel. It is an entry of kind `view` (CON-16.19) and needs `personal_views` (ROL-2.5).
- **NAV-11.2.** The views menu beside the path lists, in this order: "Author's view" (the
  `default_view`); the author's named views in the author's order (NAV-11.9); the person's own
  views by name (CNV-4), the one that is "my start" marked. The open view is marked, with
  "modified" when the state on screen differs from it.
- **NAV-11.3.** Create. "Save view" asks for a name of 1 to 200 characters, unique among the
  person's views of that dashboard (compared as CNV-4, else `CYX_NAV_VIEW_NAME_TAKEN`), and
  saves the state on screen. At most 50 views per person and dashboard [Default] (CON-16.19),
  else `CYX_NAV_VIEW_LIMIT`. The dialog says that whoever opens the view's link reads the
  chosen values as text (CON-8.7).
- **NAV-11.4.** Change. "Update view" replaces the saved state with the one on screen, after a
  confirmation that names the view. A view can be renamed (same rule as NAV-11.3) and deleted;
  deleting asks for confirmation, and the notice that follows offers "Undo" for as long as it
  is shown (DSH-6.10). Only its owner changes a view.
- **NAV-11.5.** "My start". A person may mark one personal view per dashboard as "my start". The
  dashboard then opens on it whenever the address carries no state (NAV-3.20), with "Author's
  view" in the views menu. An address that carries a state always wins. Clearing the mark, or
  deleting the view, returns to the author's default view.
- **NAV-11.6.** "Reset". With no view open, "Reset" returns to the author's default view
  (DSH-2.25). With a personal or a named view open, "Reset" returns to that view as saved;
  "Author's view" is a separate action of the views menu. Each filter also resets alone, to its
  value in the open view.
- **NAV-11.7.** A view on a newer version of the dashboard. Every value the view holds applies,
  also where the author changed a default since; a filter or a choice the newer version added
  takes its default, and the person is told which (CON-8.16). What the dashboard no longer has
  is not applied and is named (CON-8.4); a value that no longer exists stays, marked "not
  found" (DSH-2.14). The view is not rewritten until the person updates it.
- **NAV-11.8.** Sharing. "Copy link" on a personal view gives the address of a stored state
  (CON-8.6) with the view's state at that moment. It opens only for someone who may view the
  dashboard, under that person's permissions (ROL-2.2); they may save it as a view of their own.
  Changing or deleting the view later does not change a link already given.
- **NAV-11.9.** The author's named views are part of the definition (`views`, CON-2.19): at most
  20 (CON-2.24), each a name, an optional description and a complete state. The author makes,
  renames, orders and deletes them in the editor, through edit operations (CON-5; PRI-24). They
  are the same for every reader, cannot be changed by a reader, and are what a button's "apply a
  view" applies (EDT-14). Deleting one that a button names is a finding of the check (CON-6).
- **NAV-11.10.** A public view lists "Author's view" and the author's named views only; the
  public has no personal views. Forgetting a person erases their views (CON-19.3). The views of
  a dashboard in the Trash bin wait with it and return with it.

## NAV-12 Home, folders, thumbnails and the list of dashboards to repair

- **NAV-12.1.** Home shows, in this order: the search field; "Favorites"; "Recent" (the last 50,
  newest first, CON-19.5); "Shared with me" (the 20 dashboards published last in the shared
  folders the person's groups have a grant on, with "See all" opening Folders); and, for a
  person who may edit, "To repair" (NAV-12.5). A section with nothing in it shows one line that
  says so and what to do; "To repair" is absent when empty.
- **NAV-12.2.** Home, Folders and search show only what the person may see; what they may no
  longer see is left out without a count or a reason (CON-19.4, PRI-8).
- **NAV-12.3.** Folders shows the tree of folders (CON-17) and the items of the open folder as a
  list or as cards; the choice lasts for the visit. The list has the columns name,
  kind, last published (date and who), the "reviewed" mark and, for who may edit, the count of
  broken references. It is ordered by name (CNV-4), the default, or by last publication, and is
  loaded in pages (CON-31).
- **NAV-12.4.** A thumbnail is drawn in the browser from the definition as the person receives it
  after Delivery (8.5): the placements of the first tab on a computer, drawn as DSG-12.7 says. It
  never holds a figure, a member, a title or any other data, runs no query and is never stored
  or sent anywhere (PRI-14). A card, or a row of the list, asks for its definition when it is within
  one viewport height of the visible area. The preview of a tab (NAV-3.12) is the same drawing with
  the placements of that tab.
- **NAV-12.5.** "To repair" lists the dashboards, patterns and library panels the person may edit
  whose published version or draft has broken references (`model_state`, CON-16.16, CON-16.17;
  SC-13): name, folder and the number of broken panels the person may see. Choosing one opens
  the editor at its first broken panel (EDT-5.10). The list is computed with the person's own
  catalog at each request, never stored, and is also a filter of the Folders list.
- **NAV-12.6.** Search, on Home and in the top bar, follows CON-16.5 and CNV-4.


## Errors

| Code | When | Class | Message | Rule |
|---|---|---|---|---|
| `CYX_NAV_SHORTCUT_REFUSED` | A remapped shortcut is on the reserved list or repeats another of its context | `invalid_document` | This key combination cannot be used. | NAV-10.4 |
| `CYX_NAV_VIEW_NAME_TAKEN` | The person already has a view of that dashboard with that name | `conflict` | You already have a view with that name. | NAV-11.3 |
| `CYX_NAV_VIEW_LIMIT` | The person has the most views allowed for that dashboard | `limit` | You have reached the number of views for this dashboard. | NAV-11.3 |

A view that does not exist and a view of someone else answer the same, `not_found` (ERR-1.5); a
stored state that is gone answers `CYX_VIEW_STORED_NOT_FOUND` (CON-8.6).

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A person opens the address of a folder they may not see; of one that does not exist | The same notice screen and text in both | NAV-1.3 |
| 2 | Paste into the public-link password field | Accepted | NAV-1.4 |
| 3 | Tree of 14 tabs in the editor; of 8 tabs | Side bar suggested; not suggested | NAV-3.5 |
| 4 | A tab with `visible_when` false; a tab group whose tabs are all hidden | Both absent from the four layouts and the palette | NAV-3.4, NAV-3.10 |
| 5 | Pointer over a tab never opened in this visit | Thumbnail of NAV-12.4 after 300 ms; no query | NAV-3.12 |
| 6 | Back to a tab after "Refresh" on another tab | Its panels ask again; nothing of the old opening shown | NAV-3.18 |
| 7 | Back to a tab, same opening and view state | Results shown again; no query | NAV-3.18 |
| 8 | Author set `reader_may_change` = `false` | The layout switch is absent for readers | NAV-3.26 |
| 9 | Reader changes the layout; another reader opens the dashboard | The second sees the author's layout | NAV-3.26 |
| 10 | Pin 3 tabs; lose access to one | Two under "Pinned"; no notice | NAV-3.27 |
| 11 | Screen mode, `seconds_per_tab` 30; a key moves focus to a control | Advance pauses while focus is there; resumes on "resume" or when focus leaves | NAV-3.22 |
| 12 | 20 displays in screen mode, new data published | Their requests start spread over 60 s; each updates all its panels at once | NAV-3.28 |
| 13 | Screen mode; a new application version is announced | Reloads at the next change of tab, same address | NAV-3.29 |
| 14 | Screen reader on the Tabs layout | A navigation landmark with lists of links; current tab `aria-current="page"`; no `tree` role | NAV-6.4 |
| 15 | Interface `en`, dashboard `language` `es` | `html lang="en"`; author texts `lang="es"` | NAV-6.7 |
| 16 | Sign-in screen, browser languages `de`, `es` | Spanish, with a language switch | NAV-6.5 |
| 17 | Heading outline of a tab with a section and two panels | h1 dashboard, h2 tab, h3 section, h4 panels; no skipped level | NAV-6.8 |
| 18 | Address with tab, a filter, a choice, a table view and a drill; opened by another person | The same view, under their permissions | NAV-8.1 |
| 19 | "Copy link", both forms, opened after a new publication | "Live view" shows the new data; "These exact figures" the same figures, marked as past data | NAV-8.6 |
| 20 | Enter on a bar; Alt+Down | Actions open; drills down | NAV-10.1 |
| 21 | Every default shortcut against the reserved list, three systems | None on it | NAV-10.3 |
| 22 | Remap "Open filters" to Ctrl+T; to Ctrl+B | `CYX_NAV_SHORTCUT_REFUSED` both times | NAV-10.4 |
| 23 | Single-key shortcuts off; press F | Nothing | NAV-10.4 |
| 24 | F typed in a text field | A letter in the field | NAV-10.4 |
| 25 | Save a view "North"; save another "north" | Saved; `CYX_NAV_VIEW_NAME_TAKEN` | NAV-11.3 |
| 26 | View saved with Region = North while North was the default; the author changes the default to South and publishes | The view still opens with North | NAV-11.1, NAV-11.7 |
| 27 | "My start" set; open from Home; open a link with a state | The personal view; the state of the link | NAV-11.5 |
| 28 | A personal view open and one filter changed; "Reset"; then "Author's view" | Back to the view as saved; then the author's default view | NAV-11.6 |
| 29 | Link of a personal view opened by someone without access to the dashboard | The notice screen of NAV-1.3 | NAV-11.8 |
| 30 | A button "apply a view" on a named view; a reader tries to rename that view | Applied; no such action | NAV-11.9 |
| 31 | Public view | Views menu without personal views or "Save view" | NAV-11.10 |
| 32 | Home of a new person | Search, three sections each with its empty line; no "To repair" | NAV-12.1 |
| 33 | Cards of a folder of 40 dashboards | Thumbnails without figures, titles or member names; no panel request sent; nothing stored; two dashboards with the same placements differ only in the ground, and one keeps its ground on Home, in Folders and in another person's browser | NAV-12.4, DSG-12.7 |
| 34 | A field is removed from the model; an author with two affected dashboards, one in a folder they may only view | "To repair" lists one, with its count | NAV-12.5 |
| 35 | The Preferences screen, its headings and landmarks | One `h1`, no skipped level; `banner`, `navigation` and `main` | NAV-6.6 |
| 36 | Escape with a menu open inside a dialog, then Escape again | The menu closes, then the dialog; focus returns to what opened each | NAV-10.2, DSG-5.8 |
| 37 | A notice on a screen, with a screen reader | Announced once by the polite live region; stays at least 10 s; the focus does not move | NAV-6.9 |
| 38 | The catalogs `es` and `en` of 0.2.0 | Each holds exactly the keys of `interface/navigation-texts.md` and of ERR-5.10, with these values; `texts` fails on a key missing in one language | NAV-1.6 |
| 39 | The Home screen in Spanish | The bar item and the title are the one key `screen.home`, "Inicio" | NAV-1.6, ERR-5.7 |
| 40 | The person's menu with `help` configured and without it; "Keyboard shortcuts" on a screen with no shortcut | "Help" opens the address in a new tab, then "Sign out"; without `help` no "Help"; no "Keyboard shortcuts" | NAV-1.5 |
| 41 | The frame of 0.2.0 at 1 024 px and at 390 px; the left bar expanded, another screen opened, the window reopened | Home alone on the left, the logo and the person's menu on top; on the phone the top bar stays and the bottom bar has no More; expanded, then collapsed after reopening | NAV-2.3, NAV-2.7 |
| 42 | `/` and `/preferences` opened directly; Home clicked from Preferences; `/nothing-here` | Home; Preferences; Home without reloading the page, the address `/`; the "Not found" notice screen | NAV-1.7 |
| 43 | `GET /installation` held for 5 s; then unreachable; then an unreadable answer | Nothing drawn while it waits; the "Offline" notice screen; the notice screen with its code's text | NAV-1.8 |
| 44 | "Sign out" with a provider address in the answer; without one; with the server unreachable | The browser goes to the address; to `/`; the person stays under the notice of ERR-5.4 | NAV-1.9 |
| 45 | From 0.10.0: a reader opens the address of the editor of a dashboard they may only view; of one that does not exist | The same notice screen and text in both | NAV-1.3 |

## To verify

- The table of NAV-10.5 against the pinned browsers of CIN-5 and the screen readers of TST-2.2,
  on Windows, macOS and Linux, before 0.2.0: Ctrl+K, Ctrl+B and Ctrl+. are used by some browsers
  for their own search, side bar or menus and must be shown to reach the page first.
