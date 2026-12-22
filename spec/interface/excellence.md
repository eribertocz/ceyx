# 29. The bar of every screen

What every screen of Ceyx meets, in every version from 0.4.0, whatever it does. The other
chapters of the interface say what a screen is; this one says how good it must be, in numbers a
test reads. The maintainer asked for it on 2026-12-22, for all versions.

## UXQ-1 The walk of a screen

- **UXQ-1.1.** **The walk.** Each screen has a walk: a script that opens it, uses every function
  it has, brings each of its states (DSG-6.3) and leaves it, in a real browser. A new screen
  enters `main` with its walk; a changed one changes it. UXQ-1.2 to UXQ-1.9 are checked during
  every walk, and none has an exception list.
- **UXQ-1.2.** **Nothing jumps.** The layout shift the browser reports outside the 500 ms after a
  press is 0, from the first drawing to the last. What arrives later has its place kept
  (DSG-6.3). Measured in Chromium, the browser that reports it.
- **UXQ-1.3.** **It answers at once.** Every press shows its first visible answer within the bound
  of PRF-8.5, on every screen that exists, and not only on the four it began with.
- **UXQ-1.4.** **Movement is cheap and never in the way.** A transition or an animation of the
  page changes only `transform` and `opacity`; the marks of a chart, which are drawn, follow
  DSG-7.2. A press during a movement acts at once: nobody waits for a movement to end.
- **UXQ-1.5.** **Every width.** At 320, 390, 600, 834, 1 024, 1 440, 1 920, 2 560 and 3 840 CSS
  pixels, no part leaves the window, covers another or scrolls in a second direction outside
  LAY-1.11, and a text that is shortened gives its whole text (DSG-6.1).
- **UXQ-1.6.** **Nothing is lost.** After a refusal, a failure or a lost connection, what the
  person typed and chose in a form or a dialog is still there, and trying again takes one press.
  Two presses on one control do its act once.
- **UXQ-1.7.** **One thing, one look.** The same act has the same component, icon and text on every
  screen. The walks of all screens together give one list of act, icon and text; an act with two
  icons or two texts, and an icon with two meanings, fail. Every color, size of text, space,
  radius and duration the browser computed on the screen is a value of the design system
  (DSG-1).
- **UXQ-1.8.** **One main act.** A screen or an open dialog shows at most one Primary Button
  (DSG-10.5).
- **UXQ-1.9.** **Few presses.** The walk counts the presses of each task from the screen where it
  begins, without those that type a value or choose it from a list: at most 3 by pointer, and
  the same task done with the keyboard alone. The counts are committed; a count that grows fails.
  A dialog that confirms what cannot be undone counts and is never removed to save a press.

## UXQ-2 Before it is built

- **UXQ-2.1.** **Every control has a task.** The plan of a version lists, for each new screen, the
  tasks a person does there. A control that serves none of them is not specified. When one
  default serves the readers of the screen, there is no option for it.
- **UXQ-2.2.** **A choice is backed.** A choice of interface or of technology that shapes more than
  one screen states, where it is made, what was compared and the primary source or the
  measurement that decided it.
- **UXQ-2.3.** **No debt.** A screen that misses a rule of this chapter is an open defect of its
  version, and the version is not released with it (RDM-3). A bound is lowered in quality only by
  the maintainer, in a specification pull request that says why.

## Test cases

| # | Input | Expected | Rule |
|---|---|---|---|
| 1 | A test page whose list arrives after 1 s without its place kept; the same with it kept | The walk fails and names the element that moved; passes | UXQ-1.2 |
| 2 | A test page that animates `height`; one that animates `transform` | Fails and names the element and the property; passes | UXQ-1.4 |
| 3 | A dialog opening, and Escape pressed in the middle of its movement | It closes at once; the focus is back on what opened it | UXQ-1.4 |
| 4 | Every walk at the nine widths, in English, Spanish and the pseudo-language | No part outside the window or over another | UXQ-1.5 |
| 5 | The dialogs "Rename", "New folder" and "Tags" with the server answering an error, then well | What was typed is still there; one press does it | UXQ-1.6 |
| 6 | Two presses 50 ms apart on the control of each act | One request | UXQ-1.6 |
| 7 | A test page that draws "Rename" with another icon; one with a color that is no token | Fails and names both places; fails and names the element | UXQ-1.7 |
| 8 | Renaming, tagging, moving, sharing, deleting and recovering an item; creating a folder; ending a session; changing the theme | At most 3 presses each, and each by keyboard alone | UXQ-1.9 |
| 9 | A screen in the list of screens without a walk | The check fails and names it | UXQ-1.1 |
