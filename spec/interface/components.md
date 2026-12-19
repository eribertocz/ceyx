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

- **DSG-10.4.** **Sizes.** A component has one height per density, the row of DSG-5.4 (44 px
  comfortable, 32 px compact), and 44 px on a coarse pointer. Its text is the body size of
  DSG-4; its icon is 20 px (`icon.20`). A dialog is at most 560 px wide (`dialog.width`) on a wide screen and the whole
  width under 640 px (DSG-5.6), where it opens as a sheet from the bottom.

- **DSG-10.5.** **Primary and busy Button.** A Button has an emphasis: standard, or Primary,
  which draws `text-on-action` on `action` with no border (in high contrast and forced colors,
  the border of every control, DSG-1.7). A screen has at most one Primary Button. A Button with
  an icon that starts an act which leaves the page is busy from the press until the page leaves:
  the icon `loader-circle` turns in place of its icon (one turn per `duration.move`, linear;
  still under reduced motion, DSG-7.3), with `aria-busy`, and a second press does nothing. This
  is the one exception to the skeleton of the Loading state (DSG-6.3). The icons of the Sign-in
  screen are `lock` (No role), `clock` (Too many attempts) and `globe` (before the language switch).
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
