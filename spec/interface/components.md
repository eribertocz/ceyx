# 10.1 Design system (continued): the base components

The second part of 10.1, split from `interface/design-system.md` only for length (CNV-1). The
base components are the only pieces the screens are built from; each is drawn by the module
Base components (8.6) over the library of 9.2, and its logic is plain TypeScript (ENG-1.4).

## DSG-10 The catalog of base components

- **DSG-10.1.** **The catalog only grows.** A screen uses only the components of DSG-10.3. A
  component enters the catalog with the version that first needs it, written in its row;
  removing or renaming one, or changing its keyboard, is a major change (RDM-8.8). A need the
  catalog does not meet is a new component of this chapter, never a variant made inside a
  screen.
- **DSG-10.2.** **What every component has.** An accessible name, from a text of the catalog
  (ENG-3.17) or from the visible label it is joined to; the states of DSG-6.3 it can be in, and
  no other look; the focus ring of DSG-5.5; a target of DSG-5.4 in both densities and on a
  coarse pointer; its texts as keys; no color, size or duration that is not a token
  (ENG-3.15); and everything it does reachable without a pointer (NAV-10.6). Escape closes only
  the innermost open layer (NAV-10.2). A component that opens a layer returns the focus to what
  opened it when the layer closes.
- **DSG-10.3.** **The components.** The most used first. "Keys" lists the keys the component
  answers beyond Tab and Shift+Tab, which move between components:

| Component | Role and name | Keys | States | Choose it when | Version |
|---|---|---|---|---|---|
| Button | `button`; its text | Enter, Space | Default, hover, pressed, focus, disabled, loading, busy | An act on the screen, named by a verb; Primary for the one main act of a screen (DSG-10.5) | 0.2.0 |
| Icon button | `button`; the text of its tooltip, never the icon alone | Enter, Space | As button | An act a known icon says, where a text does not fit; it always has a tooltip | 0.2.0 |
| Link | `link`, a native `a` with `href`; its text | Enter | Default, hover, focus | Going to another address, or to a place of the same screen (the skip link of NAV-6.1); never an act. An address of another origin opens in a new tab, with `rel="noopener noreferrer"` | 0.2.0 |
| Toggle button | `button` with `aria-pressed`; its text | Enter, Space | As button, and selected | It turns on or off something about what is shown (a view of the screen), not a setting kept | 0.7.0 |
| Switch | `switch` with `aria-checked`; its label | Space | Default, hover, focus, selected, disabled | A setting with two values, applied at once and kept; never one that needs saving | 0.7.0 |
| Segmented control | `radiogroup` of `radio`; the label of the group | Arrow keys move and choose; Home, End | Default, hover, focus, selected, disabled | One of 2 to 5 options, all short, applied at once. More than 5, or options that do not fit side by side: a select | 0.2.0 |
| Tabs | `tablist` of `tab`, each with its `tabpanel`; the label of the list | Arrow keys move, Enter or Space shows, Home, End | Default, hover, focus, selected | Parts of one screen shown one at a time; never to choose a value | 0.7.0 |
| Menu button | `button` with `aria-haspopup="menu"` and `aria-expanded`; its text | Enter, Space or Arrow down open the menu at its first item | As button, and expanded | A short list of acts that need no room on the screen | 0.2.0 |
| Menu | `menu` of `menuitem`, `menuitemcheckbox` or `menuitemradio`; a `menuitem` may be a link, an `a` with `href` that opens as a Link does | Arrow keys, Home, End, a letter jumps, Enter acts, Escape closes | Default, hover, focus, disabled | Opened only by a menu button or a context action; acts and links, never values to keep | 0.2.0 |
| Select | `combobox` with a `listbox`; its label | Enter, Space or Arrow down open; Arrow keys, Home, End, a letter jumps; Enter chooses; Escape closes | Default, hover, focus, expanded, disabled | One value of a list of 6 or more, or of options too long to sit side by side | 0.2.0 |
| Combo box with search | `combobox` with an editable text and a `listbox`; its label | Typing filters; Arrow keys, Enter chooses, Escape closes | As select, and loading, empty | One value of a list long enough to need searching (more than 20) | 0.9.0 |
| Checkbox | `checkbox`; its label | Space | Default, hover, focus, selected, disabled; mixed in a tree | Several independent yes-or-no choices kept on saving, or one in a form | 0.3.0 |
| Radio group | `radiogroup` of `radio`; the label of the group | Arrow keys move and choose | Default, hover, focus, selected, disabled | One of 2 to 5 options with a sentence each, in a form saved as a whole | 0.3.0 |
| Slider | `slider`, one per thumb, with `aria-valuetext`; its label | Arrow keys one step, Page Up and Page Down ten, Home, End | Default, hover, focus, disabled | A value or a range on a scale, where the exact number matters less than its place; it always shows the number | 0.9.0 |
| Date picker | A text in the date format of the person (DSG-4.12) and a `dialog` with a `grid` of days | In the grid: Arrow keys move a day or a week, Page Up and Page Down a month, Enter chooses, Escape closes | Default, hover, focus, selected, disabled, error | A date or a range of dates; the text can always be typed | 0.9.0 |
| Chips | `list` of chips; a removable chip has a `button` named "Remove {name}" | Delete or Backspace removes the focused chip; Arrow keys move between chips | Default, hover, focus, disabled | Values already chosen, shown in a row, each removable | 0.9.0 |
| Dialog | `dialog` with `aria-modal`, or `alertdialog` for SGN-4.7 and a risk of losing work (NAV-6.9); its title | Escape closes, but never an `alertdialog`; the focus stays inside while it is open | Default | A decision or a short task that stops the screen; never a notice | 0.2.0 |
| Popover | `dialog` without `aria-modal`; its title | Escape closes; the focus moves into it on opening | Default | Extra controls next to what opened them, the screen still usable | 0.7.0 |
| Tooltip | `tooltip` joined by `aria-describedby`, or the name of an icon button | Escape hides it; it shows on focus as on hover (DSG-6.1) | Default | A short text that names or explains; never anything to act on | 0.2.0 |
| Notice | Inside the polite live region of NAV-6.9, with a close button | Its shortcut (NAV-10.5); Escape closes when it has the focus | Default; positive, warning, negative by its icon and by its message, which states what happened; a negative notice also shows `common.error` | Something that happened, that needs no decision (ERR-5.4) | 0.2.0 |
| Text field | `textbox`, a native `input`; its label, joined | Typing; Enter submits its form | Default, hover, focus, disabled, read-only, error | One short value typed in a form. Its limit (a name of 200 characters) is said under it once 90 % is reached; an error says what to change (ERR-5.4) | 0.3.0 |
| Search field | `searchbox` inside a `search` landmark; its label | Enter searches; Escape clears it, and a second Escape leaves it | Default, hover, focus, loading | Finding by text (CON-16.5). It searches when Enter is pressed, never on each key, so a search is one request (ADM-5.1) | 0.3.0 |
| Tree | `tree` of `treeitem`, each with `aria-level` and, when it has children, `aria-expanded`; its label | Arrow up and down move; Right opens, or moves to the first child; Left closes, or moves to the parent; Home, End; a letter jumps; Enter chooses | Default, hover, focus, selected, expanded, loading | A hierarchy opened level by level (the folders); its children are read when it opens | 0.3.0 |
| List with columns | `table` with `aria-rowcount`, each row with `aria-rowindex`; a header that sorts is a `button` inside a `columnheader` with `aria-sort`; its label | Enter or Space on a header sorts; Tab reaches the controls of a row | Default, hover, focus, selected, loading, empty | Items with several properties to compare and sort (Folders, Trash bin, Administration). Only the rows in view are drawn (`@tanstack/virtual-core`); the counts stay true. Where its columns do not fit in its own room, it has its form of under 640 px | 0.3.0 |
| Card | `article` with a heading; its title | — (its controls are reached by Tab) | Default, hover, focus inside | One item among others in a grid, with its name and its place (Home) | 0.3.0 |
| Breadcrumb | `nav` with its label, a list of Links; the last item is text with `aria-current="page"` | As Link | Default, hover, focus | Where the open folder lies in the tree. Under 640 px (DSG-5.6), only the Link to the parent | 0.3.0 |
| Load more | A Button that names how many come: "Load {count} more" | Enter, Space | As button | The next page of a list paged by a cursor (CON-31). Never loads by itself on scrolling; the focus stays on it, and what was added is said in the polite live region (NAV-6.9) | 0.3.0 |
| File chooser | A Button that opens the file picker of the system, joined to a native `input` of type `file` that is not drawn, and an area that takes a dropped file; its label | Enter, Space open the picker | Default, hover, focus, disabled, error, chosen | One file to send (an import, EXP-7). It names the kinds it accepts and the largest size; chosen, it shows the name and the size of the file and a button "Remove {name}" | 0.3.0 |

- **DSG-10.4.** **Sizes.** A component has one height per density, the row of DSG-5.4 (44 px
  comfortable, 32 px compact), and 44 px on a coarse pointer. Its text is the body size of
  DSG-4; its icon is 20 px (`icon.20`). A dialog is at most 560 px wide (`dialog.width`) on a wide screen and the whole
  width under 640 px (DSG-5.6), where it opens as a sheet from the bottom. While the keyboard of the device is open, a dialog
  stands whole in the part of the window that is left, its focused field and its buttons in sight.

- **DSG-10.5.** **Primary and busy Button.** A Button has an emphasis: standard, or Primary,
  which draws `text-on-action` on `action` with no border (in high contrast and forced colors,
  the border of every control, DSG-1.7). A screen has at most one Primary Button. A Button with
  an icon that starts an act which leaves the page is busy from the press until the page leaves:
  the icon `loader-circle` turns in place of its icon (one turn per `duration.move`, linear;
  still under reduced motion, DSG-7.3), with `aria-busy`, and a second press does nothing. This
  is the one exception to the skeleton of the Loading state (DSG-6.3). The icons of the Sign-in
  screen are `lock` (No role), `clock` (Too many attempts) and `globe` (before the language switch).
- **DSG-10.6.** **The segmented control on a narrow screen.** A label of a segmented control is
  never cut and never breaks into two lines. When its options do not fit side by side in the
  width, each at the target of DSG-5.4, it is drawn as a Select with the same options, label and
  value; the choice and the keys follow the Select.

- **DSG-10.7.** **The icons of 0.3.0**, by their name in Lucide (DSG-8):

| Meaning | Icon |
|---|---|
| A folder; an open folder; a personal folder; a new folder | `folder`; `folder-open`; `folder-lock`; `folder-plus` |
| A dashboard | `layout-dashboard` |
| Import a file | `file-up` |
| Search | `search` |
| Favorite; pinned | `star`; `pin` |
| Trash bin; recover | `trash-2`; `undo-2` |
| Rename; tags; move | `pencil`; `tag`; `folder-input` |
| Who can view, edit and manage; People | `users` |
| Reassign a personal folder | `folder-output` |
| Reviewed (CON-16.12) | `badge-check` |
| The menu of an item; More (NAV-2.1) | `ellipsis` |
| A closed and an open branch of a tree; between folders of a breadcrumb | `chevron-right`, `chevron-down`; `chevron-right` |
| Administration; Library; Activity; Health | `shield`; `library`; `activity`; `heart-pulse` |
| Reload the application (ADM-8.13) | `refresh-cw` |
| Remove a chosen file | `x` |

## DSG-11 The finish of the components, from 0.4.0

Where a rule of this section and an earlier one differ in how something is drawn, this one holds
from 0.4.0. No text, key, role or act changes.

- **DSG-11.1.** **The quiet Button.** A third emphasis, Quiet: no border and no surface at rest;
  hover, focus, pressed and open as every component (DSG-6.3); in high contrast and forced
  colors, the border of every control (DSG-1.7). It draws the menu of a row or a card, the
  buttons with an icon alone of the bars, and "Close". Its target keeps the size of DSG-5.4.
- **DSG-11.2.** **A row breathes.** In a List with columns the controls of a row stand at its end
  side, after the last column, on one vertical axis. The targets of two rows never touch: at
  least 4 px between them, inside the height of the row, which grows for it when the pointer is
  coarse. A row of two lines keeps 8 px over and under its text.
- **DSG-11.3.** **One edge.** In a List with columns the text of a header starts, or ends for a
  number, at the same pixel as the text of its cells. In a screen the title, the headings, the
  lists and the cards share one start edge. A number and a size are aligned at the end side; a
  date is not.
- **DSG-11.4.** **Where one is, is seen.** In every list of places (the bars, the areas of
  Administration, the index of Preferences, the tree) the item with `aria-current` is drawn as
  Selected (DSG-6.3): `selection` behind it and its text in the bold weight. The links of such a
  list have no underline, because the list itself says they are links; a link inside a text
  always has it. They are one height apart, that of DSG-5.4, with no gap between.
- **DSG-11.5.** **One size, one axis.** The icons of one bar have one size (`icon.20`) and one
  center line, pinned items included. In the bottom bar of a phone every item is the same: its
  icon over its text, in columns of equal width.
- **DSG-11.6.** **An identifier for machines** (an identity, a hash, a request identifier) shows
  its first 8 characters, after the name of its algorithm when it has one (`d4d4d4d4` of
  `sha256:d4d4…`), in `font.family.code`, whole in its accessible name and on focus, with
  a quiet Button, with the icon `copy`, that copies it whole. It is never cut with an ellipsis.
  The Button is named `common.copy`; once copied, its icon is `check` for 2 s and the polite live
  region (NAV-6.9) says `common.copied`.

| Key | English | Spanish | Rule |
|---|---|---|---|
| `common.copy` | Copy {name} | Copiar {name} | DSG-11.6 |
| `common.copied` | Copied | Copiado | DSG-11.6 |

## DSG-12 Depth, from 0.4.0

The visual direction the maintainer chose on 2026-12-23, "Depth": a deep bar in the color of the
brand, light surfaces that float over the page, and one strong color for the main act. Where this
section and an earlier one differ in how something is drawn, this one holds from 0.4.0.

- **DSG-12.1.** **New roles.** They join the closed list of DSG-2.3. "Brand 9" is the ninth step
  of the brand scale (DSG-2.5); without a brand, the values are those of IDY-2.2, whose indigo 100 to 900
  are the steps 1 to 9:

| Role | Light | Dark | High-contrast light | High-contrast dark |
|---|---|---|---|---|
| `bar-surface` / `bar-text` | brand 9 / brand 2 | `#191b26` / `#c7cad5` | `#ffffff` / `#0c0e16` | `#000000` / `#ffffff` |
| `bar-selected-surface` / `bar-selected-text` | brand 7 / `#ffffff` | brand 7 / `#ffffff` | brand 1 / `#0c0e16` | brand 9 / `#ffffff` |
| `hero-surface` / `hero-text` | brand 9 / `#ffffff` | brand 9 / `#ffffff` | `#ffffff` / `#0c0e16` | `#000000` / `#ffffff` |
| `bar-glow` | brand 8 | brand 9 | `#ffffff` | `#000000` |
| `hero-glow` | brand 6 | brand 7 | `#ffffff` | `#000000` |

  Each pair is declared (DSG-2.4) and is of the kind text, and so are `bar-text` on `bar-glow`,
  `bar-selected-text` on `bar-surface`, `hero-text` on `hero-glow` and `text-on-action` on `negative`; `action` on
  `selection` and `text-muted` on `skeleton` are of the kind mark. A brand is accepted only if its pairs here pass too (DSG-2.5). The focus ring inside a bar or a
  hero is its text color. The only gradients go from a glow to its surface, behind the bar, the hero and a highlighted KPI card (KPI-2.2); both ends are checked. Under
  high contrast the two ends are equal; forced colors have no gradient.
- **DSG-12.2.** **Shadows.** Three tokens, `shadow.panel`, `shadow.raised` and `shadow.over`: a panel
  at rest, a card under the pointer, a menu or a dialog. In the dark theme a 1 px `border` joins
  each. They replace "border only" of DSG-5.3. High contrast and forced colors have none and keep
  their borders (DSG-2.3). A shadow is never animated: a layer with the second one changes its
  opacity (UXQ-1.4). A shadow never tells anything that a border, a text or a place does not.
  Each is written as the layers of a CSS shadow; the light ones are the last step of the blue scale, the dark ones the
  last of cool gray (DSG-2.6), and their transparency is in the color:

| Token | Light | Dark |
|---|---|---|
| `shadow.panel` | `0 1px 2px #0a2d5c0f, 0 4px 14px #0a2d5c0d` | `0 1px 2px #0e111666` |
| `shadow.raised` | `0 2px 4px #0a2d5c14, 0 18px 40px #0a2d5c24` | `0 18px 40px #0e111680` |
| `shadow.over` | `0 2px 6px #0a2d5c14, 0 16px 48px #0a2d5c38` | `0 18px 48px #0e1116a8` |

  In both high-contrast themes each is `0 0 0 #0e111600`, which draws nothing.
- **DSG-12.3.** **The bar.** Expanded at first from 1 024 px, contracted below. The person's choice
  holds while the window is open (NAV-2.7). It does not cover the content when it expands.
- **DSG-12.4.** **The icon of a row.** The kind of an item is drawn in a square of 40 px with
  the radius of a panel, `selection` behind and `action` on it; a folder, in `skeleton` and
  `text-muted`. It is decoration: the kind is also a text (NAV-18.3).
- **DSG-12.5.** **A state is a chip.** "Reviewed", "Done", "Refused", "Failed", "Reachable" and every
  word of state is an icon and its word on its state surface (DSG-2.6), with the radius `full`.
- **DSG-12.6.** **What removes looks like it.** The button that confirms moving to the Trash bin,
  forgetting a person or any act that takes something away is drawn on `negative` with the text
  `text-on-action`; the first focus of its dialog is on "Cancel". Every other Primary Button is on
  `action`.
- **DSG-12.7.** **The cover of a card.** A dashboard's card opens with its thumbnail (NAV-12.4), 8 wide by 5
  high: the page of the dashboard, small, on a ground of color.
  - **The ground** is a gradient of one color of the chart palette of Ceyx, from a darker shade at the
    bottom of the start side to a lighter one at the top of the end side; in the dark themes it is dimmed.
    The color is one of 1, 2, 3, 4, 6 and 7 (DSG-3.1): the number that the last 8 hexadecimal digits of
    the entry's `id` write, modulo 6, in that order. So a dashboard has the same color on every screen
    and for every person, and nothing stores it.
  - **The page** has the radius of a panel at its top and a soft shadow, holds its panels at their
    placements on the 24 columns, and is cut by the bottom of the cover. A bar stands for its title.
  - **Each panel** is a small drawing of its type, in the color of the ground: for a KPI card, a bar for
    its label, a wider one for its figure and, where there is room, a trend. The drawing is always the
    same one for a type, on every dashboard, so that it never passes for a figure. Each type of panel
    brings its drawing in the version it enters; one without a drawing shows its icon.
  - **With no panel,** the page shows three empty places with a dashed edge. **While the definition is
    read,** the cover is a skeleton; when it cannot be read, the ground with the icon of its kind.
  - **With the pointer over the card** the page rises 4 px; with reduced motion it does not move.
  - **In the high-contrast themes and with forced colors** the ground is plain `surface-sunken`, and the
    page and its panels have edges.
  - The cover is decoration: a screen reader does not hear it. The list shows the same cover before the
    name, as tall as its row allows. A folder shows its icon.

## Test cases

| # | Input | Expected | Rule |
|---|---|---|---|
| 1 | A screen of 0.2.0 drawn with an element that is not a component of DSG-10.3 | A test of the screen fails, naming the element | DSG-10.1 |
| 2 | Every component of 0.2.0 through the keyboard alone | Each does everything its row says with the keys of its row; Escape closes only the innermost layer and the focus returns to what opened it | DSG-10.2, DSG-10.3 |
| 3 | An icon button without a tooltip text | The test fails: it has no name | DSG-10.3 |
| 4 | A segmented control given 6 options | Refused when built: 2 to 5 options | DSG-10.3 |
| 5 | The session warning of SGN-4.7 and Escape | An `alertdialog`; Escape does not close it | DSG-10.3 |
| 6 | Each component of 0.2.0 in both densities and on a coarse pointer | Heights 44, 32 and 44 px; every target at least as DSG-5.4 | DSG-10.4 |
| 7 | A Link through the keyboard, and a Link to another origin | Enter follows it; the other origin opens in a new tab with `rel="noopener noreferrer"` | DSG-10.3 |
| 8 | A Menu with a link item, and Enter on it | Its address opens as a Link opens; the menu closes and the focus returns to its menu button | DSG-10.3 |
| 9 | A Primary Button with an icon, pressed twice, under reduced motion | `text-on-action` on `action`; `loader-circle` turning in place of the icon, `aria-busy`; one act | DSG-10.5 |
| 10 | A Search field: typing 5 letters, then Enter, then Escape twice | One search; the text cleared; the focus leaves the field | DSG-10.3 |
| 11 | A Tree of three levels through the keyboard | Right opens and moves to the first child, Left closes and moves to the parent; `aria-level` and `aria-expanded` true at each step | DSG-10.3 |
| 12 | A List with columns of 10 000 rows, scrolled to the end | At most the rows in view and a margin drawn; `aria-rowcount` 10 000 and the `aria-rowindex` of each drawn row true; sorting by a header sets `aria-sort` | DSG-10.3 |
| 13 | Load more pressed through the keyboard | The next page added; the focus stays on the button; the count said in the polite live region; scrolling alone loads nothing | DSG-10.3 |
| 14 | A File chooser: a file dropped, then removed through the keyboard; a file of a kind not accepted | Name and size shown, then nothing chosen; the error names the kinds accepted | DSG-10.3 |
| 15 | A Breadcrumb at 1 280 px and at 360 px | Every folder of the path, the last `aria-current="page"`; only the Link to the parent | DSG-10.3 |
| 16 | A segmented control of 4 options with long Spanish labels at 360 px | A Select with the same options, label and value; no label cut or broken | DSG-10.6 |
| 17 | A Text field with the limit of 200 characters holding 181 | The limit said under it | DSG-10.3 |
| 18 | Each meaning of DSG-10.7 on its screen of 0.3.0 | Drawn with its icon and no other | DSG-10.7 |
| 19 | People at 1 440 px and at 390 px with a coarse pointer | The menu of each row quiet, at the end side, on one axis; at least 4 px between two targets, each 44 px on the phone | DSG-11.1, DSG-11.2 |
| 20 | Every List with columns, in both languages | The first pixel of each header's text equals that of its cells; numbers end together | DSG-11.3 |
| 21 | Each area of Administration, each section of Preferences, each item of the bars, open | Drawn as Selected, and no other one; no underline in the list | DSG-11.4 |
| 22 | The left bar with two pinned items, collapsed; the bottom bar at 390 px | Every icon 20 px on one center line; four equal columns | DSG-11.5 |
| 23 | A server's configuration in Health; its Button pressed | 8 characters, no ellipsis; the 71 characters of the identity copied | DSG-11.6 |
| 24 | The left bar, the hero of Home and each selected item in the four themes, with the indigo and with a brand of 4 hues | Every pair at 4.5:1 or more, 7:1 in high contrast; no gradient in high contrast | DSG-12.1 |
| 25 | A card, a menu and a dialog in the four themes and forced colors | The three shadows; a border with them in dark; borders alone in the others | DSG-12.2 |
| 26 | The window opened at 1 440 and at 834 px; the bar contracted, another screen opened | Expanded; contracted; still contracted | DSG-12.3 |
| 27 | The dialogs that move to the Trash bin and that forget a person; the one that creates a folder | The confirming button on `negative`, the focus on "Cancel"; on `action` | DSG-12.6 |
