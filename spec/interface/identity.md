# 30. The identity of Ceyx

How Ceyx looks when it is itself: its logo, its colors and the way it says "wait". The maintainer
approved the three on 2026-12-26, as a base, for 0.5.0: what is built is more refined than its
sketch, never less, and the real screens are shown before the merge (FLU-6.7). Until the issue of
this chapter is in `main`, the mark of NAV-13.4 and the blue scale of DSG-2.6 stay in force; that
issue changes the tables they are in.

## IDY-1 The logo

- **IDY-1.1.** **What it says.** Three bars that rise and their exact reflection in still water: data,
  calm (water reflects so only when it is still) and precision (what is seen is what is). It has no
  bird. See "Its name: calm and precision" in the Vision.
- **IDY-1.2.** **Its drawings** are the files of `reference/logo/`, and nothing redraws them by hand:

  | File | Where |
  |---|---|
  | `ceyx-mark-light.svg`, `ceyx-mark-dark.svg` | The mark on a light and on a dark surface, from 32 px |
  | `ceyx-mark-small-light.svg`, `ceyx-mark-small-dark.svg` | Under 32 px: drawn on a grid of 16, in whole pixels at 16 |
  | `ceyx-logo-light.svg`, `ceyx-logo-dark.svg` | The mark with the name, whose letters are outlines and stand on the water line |
  | `ceyx-app-icon.svg` | The icon of the window, the tab and the installed application |
  | `ceyx-mark-one-ink.svg` | High contrast, forced colors and print in one ink: the reflection is lines |
- **IDY-1.3.** **Its geometry.** The three bars have one width and one gap. Each reflection has the
  height of its bar and fades with the depth, by one gradient common to the three. Its colors are
  fixed: a brand (DSG-2.5) never changes them. The yellow of the logo is not a color of the
  interface, where amber means a warning.
- **IDY-1.4.** **The drawing follows the surface it is on**, not the theme alone: on the bar at the side
  and on the hero, the dark one; on the top bar of a phone in the light theme, the light one.
- **IDY-1.5.** **It arrives moving, once.** Where the hero shows the mark (NAV-21.14), the bars rise out
  of the water line when the page opens, 0.9 s with `easing.enter`, one after another by 90 ms, each reflection
  with its bar. Nothing waits for it, it does not repeat, and with reduced motion it is there from the
  first drawing. Elsewhere the mark is still.
- **IDY-1.6.** The logo of the installation (ADM-10.3) goes before that of Ceyx, as today.

## IDY-2 The colors

- **IDY-2.1.** **Indigo is the color of Ceyx.** The scale "Blue (brand)" of DSG-2.6 becomes the one
  DSG-2.5 derives from `#4652da`: `#ebf0ff #d5dfff #b1c2ff #889dfc #6478f4 #4652da #343da6 #283083
  #1e2664`. It takes the place of the blue step for step in the values of DSG-2.3 and in every other
  value of the tokens document that uses them. It passes the tests of DSG-2.5 and the check `palette`,
  computed on 2026-12-26.
- **IDY-2.2.** **What does not change:** the chart palettes, the magnitude and two-direction scales
  (which keep the blue of DSG-3.4), the state colors, `highlight` and the grays. A brand of the
  administrator still takes the place of the scale (DSG-2.2).

## IDY-3 The logo that says "wait"

- **IDY-3.1.** **The movement.** The three bars sink behind the water line to half their height and
  rise again, 0.9 s each way with a smooth start and end, one after another by 0.18 s; each reflection
  moves as its bar does, at the same instant. They are cut by the water line and never squeezed, so
  their corners keep their shape. Only `transform` changes (UXQ-1.4), the page stays free
  meanwhile (PRF-3.26), and the first frame is the logo at rest. `reference/logo/ceyx-loading-light.svg`
  and `ceyx-loading-dark.svg` show it; their style inside the file is only for the sample (ADM-8.9).
- **IDY-3.2.** **Where:**

  | Place | Drawing | Text |
  |---|---|---|
  | The window while Ceyx opens, and while it leaves for the sign-in page | The mark, in the middle | Yes |
  | An act that lasts, such as an export or a publication, in its dialog or its notice | The small mark | What is being done |
  | A busy Button (DSG-10.5), in the place of `loader-circle` | The small mark, in the color of the text of the Button | The label of the Button |
- **IDY-3.3.** **Never** in a panel, a list, a card or a table: there the skeleton keeps the shape of
  what comes (DSG-6.3, DSH-6.6). At most one is in sight at a time, one in a Button aside.
- **IDY-3.4.** **It never blinks.** While Ceyx opens it shows only when 400 ms have passed, and then
  stays at least 500 ms; NAV-1.8 holds until those 400 ms. This never delays what is ready to be pressed: what
  arrives is drawn under it at once and it leaves over it.
- **IDY-3.5.** **It ends as the logo.** When the wait ends, the bars rise to the logo at rest and it fades
  within `duration.open`, as one movement, without a jump from where the bars were.
- **IDY-3.6.** **For everyone.** With reduced motion the mark is still and the text says the wait. It is
  `aria-hidden`; what a screen reader says is the text, once, and `aria-busy` on what waits. In
  high contrast and forced colors it is drawn in one ink.

## Test cases

| # | Input | Expected | Rule |
|---|---|---|---|
| 1 | The mark at 16, 24, 31, 32 and 64 px | The small drawing in the first three, the whole one in the others | IDY-1.2 |
| 2 | The frame at 1 440 px and at 390 px, light and dark; forced colors | The dark drawing on the bar at the side; on the phone the light one, then the dark one; one ink | IDY-1.4, IDY-1.2 |
| 3 | The Sign-in screen opened; with reduced motion; its button pressed 100 ms after the first drawing | The bars rise once; still from the first drawing; the press acts at once | IDY-1.5 |
| 4 | The brand color `#4652da` | The scale of IDY-2.1, step for step | IDY-2.1 |
| 5 | An installation with brand `#0e7490` and no logo | Its scale in the interface; the colors of the logo unchanged | IDY-1.3, IDY-2.2 |
| 6 | `GET /installation` answered after 100 ms; after 450 ms; after 2 s | Never shown; shown at 400 ms and gone after 900 ms, the screen pressed from 450 ms on; shown at 400 ms until the answer | IDY-3.4 |
| 7 | Five images of the movement; the end of the wait with the bars at their lowest | Each reflection as high as its bar; the bars rise and fade, no jump | IDY-3.1, IDY-3.5 |
| 8 | A dashboard of ten panels loading | Ten skeletons, no logo moving | IDY-3.3 |
| 9 | A busy Button; the same with reduced motion and with a screen reader | The small mark moving in the color of the text; still; the label said once | IDY-3.2, IDY-3.6 |
