# 30. The identity of Ceyx

How Ceyx looks when it is itself: its logo, its colors and the way it says "wait". The maintainer
drew it and gave it on 2026-12-26 as the official identity, for 0.5.0. The files and values are used as they are:
nothing redraws, approximates or rounds them. The real screens are shown before the merge
(FLU-6.7). Their tables are those of DSG-2.3, DSG-2.6, DSG-3.1 and DSG-3.6.

## IDY-1 The logo

- **IDY-1.1.** **What it says.** Three bars are the data of a dashboard, seen at a glance. The water line
  parts what is shown from where it comes. Each reflection is as high as its bar: Ceyx shows each
  figure exactly as its source gave it, and keeps none. The water is still: a dashboard does not
  change its figures while someone looks at it. The amber bar is the one you were looking for.
- **IDY-1.2.** **Its drawings** are the files of `reference/logo/`, copied byte for byte:

  | File | Where |
  |---|---|
  | `ceyx-mark.svg`, `ceyx-mark-dark.svg` | The mark on a light and on a dark surface, from 40 px |
  | `ceyx-mark-small.svg`, `ceyx-mark-small-dark.svg` | Under 40 px: drawn on a grid of 16 |
  | `ceyx-logo.svg`, `ceyx-logo-dark.svg` | The mark over the name |
  | `ceyx-logo-line.svg`, `ceyx-logo-line-dark.svg` | The mark and the name in one line |
  | `ceyx-favicon.svg` | The tab of the browser; it follows light and dark by itself |
  | `ceyx-icon.svg`, `ceyx-icon-square.svg` | The icon of the application; the square one where the system cuts the corners |
  | `ceyx-icon-192.png`, `ceyx-icon-512.png`, `ceyx-icon-maskable-512.png`, `ceyx-apple-touch-icon.png` | The installed application, by system |
  | `ceyx-mark-ink.svg`, `ceyx-mark-ink-small.svg` | One ink: high contrast, forced colors and print. They take the color of the text, so they stand inside the page |
  | `ceyx-mark-moving.svg`, `ceyx-mark-moving-dark.svg` | The wait (IDY-3) |
  | `ceyx-avatar-1024.png` | Outside the application |

  The name is outlines, so no typeface travels with it.
- **IDY-1.3.** **How it is used.** No gradient, shadow, outline, turn or other color. Free space around it of
  at least a quarter of its height. On a photograph or a color other than those of IDY-1.4, the icon or
  one ink. A brand (DSG-2.5) never changes its colors, and its amber is not a color of the
  interface, where the warning has another.
- **IDY-1.4.** **The drawing follows the surface it is on**, not the theme alone: on the bar at the side
  and on the hero, the dark one; on the top bar of a phone in the light theme, the light one.
- **IDY-1.5.** The logo of the installation (ADM-10.3) goes before that of Ceyx, as today.
- **IDY-1.6.** **The installed application.** The page links a web manifest served with the application, without
  sign-in, as `application/manifest+json`: `name` and `short_name` "Ceyx", `start_url` and `scope` `/`,
  `display` `standalone`, and the icons of 192, 512 and 512 `maskable`. It gives no color and nothing of
  the installation. The page links `ceyx-apple-touch-icon.png` and `ceyx-favicon.svg` too. Ceyx never
  asks a person to install it.

## IDY-2 The colors

- **IDY-2.1.** **The scales.** Indigo, 50 to 950: `#f4f6fe #e5eaff #ced7ff #b1befe #93a3ff #6e7cf5 #5057dc
  #3b3db5 #2d308d #202366 #121540`. Gray, 0 to 950: `#f9fafd #f2f3f8 #e0e2ea #c7cad5 #a1a4b2
  #7c7f8f #595d6c #343746 #232632 #191b26 #0c0e16`. They take the place of "Blue (brand)" and "Cool
  gray" in DSG-2.6. Indigo is for the brand, the actions, the links and the focus; it never says a state.
- **IDY-2.2.** **The roles** of DSG-2.3 and of the tokens document take these values. On 2026-12-26 they passed
  the check `palette` whole:

  | Role | Light | Dark | High-contrast light | High-contrast dark |
  |---|---|---|---|---|
  | `action`, `focus` | `#5057dc` | `#93a3ff` | `#2d308d` | `#b1befe` |
  | `axis`, `border-control`, `no-data` | `#7c7f8f` | `#7c7f8f` | `#191b26` | `#e0e2ea` |
  | `mark-dimmed`, `mark-neutral` | `#7c7f8f` | `#7c7f8f` | `#595d6c` | `#a1a4b2` |
  | `bar-glow` | `#2d308d` | `#202366` | `#ffffff` | `#000000` |
  | `bar-selected-surface` | `#3b3db5` | `#3b3db5` | `#e5eaff` | `#121540` |
  | `bar-selected-text`, `hero-text` | `#ffffff` | `#ffffff` | `#0c0e16` | `#ffffff` |
  | `bar-surface` | `#202366` | `#191b26` | `#ffffff` | `#000000` |
  | `bar-text` | `#ced7ff` | `#c7cad5` | `#0c0e16` | `#ffffff` |
  | `hero-glow` | `#5057dc` | `#3b3db5` | `#ffffff` | `#000000` |
  | `hero-surface` | `#202366` | `#202366` | `#ffffff` | `#000000` |
  | `border` | `#e0e2ea` | `#343746` | `#191b26` | `#e0e2ea` |
  | `grid-line` | `#e0e2ea` | `#232632` | `#a1a4b2` | `#595d6c` |
  | `skeleton` | `#f2f3f8` | `#232632` | `#c7cad5` | `#343746` |
  | `chip-drill-surface` | `#f2f3f8` | `#232632` | `#ffffff` | `#000000` |
  | `chip-drill-text`, `text` | `#191b26` | `#f2f3f8` | `#0c0e16` | `#ffffff` |
  | `chip-filter-surface` | `#e5eaff` | `#121540` | `#ffffff` | `#000000` |
  | `chip-filter-text` | `#2d308d` | `#ced7ff` | `#2d308d` | `#b1befe` |
  | `chip-selection-surface`, `zero-line` | `#343746` | `#c7cad5` | `#0c0e16` | `#ffffff` |
  | `chip-selection-text` | `#ffffff` | `#0c0e16` | `#ffffff` | `#000000` |
  | `negative` | `#c62828` | `#ff7b72` | `#8e1616` | `#fca5a5` |
  | `negative-surface` | `#ffefee` | `#41211e` | `#ffffff` | `#000000` |
  | `positive` | `#0b7a3b` | `#3ecf7a` | `#0b5a2a` | `#86efac` |
  | `positive-surface` | `#e5faea` | `#16321f` | `#ffffff` | `#000000` |
  | `warning` | `#8a5300` | `#fcb453` | `#6b4000` | `#fde68a` |
  | `warning-surface` | `#fff2de` | `#39280a` | `#ffffff` | `#000000` |
  | `scrim` | `#0c0e16` | `#0c0e16` | `#0c0e16` | `#000000` |
  | `selection` | `#f4f6fe` | `#121540` | `#e5eaff` | `#121540` |
  | `surface` | `#ffffff` | `#191b26` | `#ffffff` | `#000000` |
  | `surface-dimmed`, `surface-sunken` | `#f9fafd` | `#0c0e16` | `#ffffff` | `#000000` |
  | `surface-raised-1`, `surface-raised-2` | `#ffffff` | `#232632` | `#ffffff` | `#000000` |
  | `text-dimmed`, `text-muted` | `#595d6c` | `#a1a4b2` | `#343746` | `#c7cad5` |
  | `text-on-action` | `#ffffff` | `#121540` | `#ffffff` | `#000000` |
- **IDY-2.3.** **The chart palette** `ceyx` of DSG-3.1, eight series in this order, approved by the maintainer
  on 2026-12-26. Light: `#5057dc #b88303 #029393 #ae1b80 #7a793b #976bc6 #185f92 #924a03`. Dark:
  `#6977f0 #d1a018 #0da5a9 #ab3f84 #74a869 #ab88da #1f709f #aa6838`. Every one is at least 3:1 on
  its surface, so the two themes have no outline steps (DSG-3.6), and the separations of DSG-3.2
  and the distances of DSG-3.8 pass. The two of high contrast do not change.
- **IDY-2.4.** **What does not change:** the magnitude and two-direction scales of DSG-3.4 and `highlight`.
  A brand of the administrator still takes the place of the indigo, by the derivation of DSG-2.5. Its nine
  steps stand for 100 to 900; a role whose value is the indigo 50 takes the step 1, and 950 the step 9.

## IDY-3 The logo that says "wait"

- **IDY-3.1.** **The movement** is that of `ceyx-mark-moving.svg`: in 3.6 s the bars come out of the water one
  after another and each reflection grows with its bar, a soft wave rocks them, all comes to rest,
  and they go back to the water. It is CSS only and changes only `transform` (UXQ-1.4).
- **IDY-3.2.** **Where:** in two places and nowhere else. While Ceyx opens for the first time, in the middle of
  the window, over the empty page. While the Sign-in screen leaves for the sign-in page, it is the mark that is
  already in its hero (NAV-13.4), which moves in its place and at its size, with
  `ceyx-mark-moving-dark.svg`: nothing is drawn over the screen. Leaving from any other screen shows no logo.
  A panel, a list, a card or a table keeps its skeleton (DSG-6.3, DSH-6.6), and a busy Button its own sign
  (DSG-10.5), on Sign-in too.
- **IDY-3.3.** **It never blinks.** It shows, or the mark of the hero starts to move, only when 400 ms have
  passed, and then lasts at least 500 ms; NAV-1.8 holds until those 400 ms. This never delays what is ready to be
  pressed: what arrives is drawn under it at once, and it leaves over it within `duration.open`. A page the
  browser brings back shows the mark still.
- **IDY-3.4.** **For everyone.** With reduced motion the mark is still. It is `aria-hidden`; a text says the
  wait, once: `start.wait` while Ceyx opens, `signin.leaving` while the Sign-in screen leaves. Before
  `GET /installation` answers, its language is the first of the browser that the interface has, else English. In high contrast and forced colors it is still too, in one ink.

## The texts of the wait

| Key | English | Spanish | Rule |
|---|---|---|---|
| `start.wait` | Opening Ceyx | Abriendo Ceyx | IDY-3.4 |
| `signin.leaving` | Going to the sign-in page | Abriendo la página de inicio de sesión | IDY-3.4 |

## Test cases

| # | Input | Expected | Rule |
|---|---|---|---|
| 1 | The mark at 16, 24, 39, 40 and 64 px | The small drawing in the first three, the whole one in the others | IDY-1.2 |
| 2 | The files the application serves | Byte for byte those of `reference/logo/` | IDY-1.2 |
| 3 | The frame at 1 440 px and at 390 px, light and dark; forced colors | The dark drawing on the bar at the side; on the phone the light one, then the dark one; one ink | IDY-1.4, IDY-1.2 |
| 4 | The tokens document in its four themes | The values of IDY-2.2 and IDY-2.3; the check `palette` passes | IDY-2.1, IDY-2.2, IDY-2.3 |
| 5 | An installation with brand `#0e7490` and no logo | Its scale in the interface; the colors of the logo unchanged | IDY-1.3, IDY-2.4 |
| 6 | `GET /installation` answered after 100 ms; after 450 ms; after 2 s | Never shown; shown at 400 ms and gone after 900 ms, the screen pressed from 450 ms on; shown at 400 ms until the answer | IDY-3.3 |
| 7 | Five images of the movement | Each reflection as high as its bar | IDY-3.1 |
| 8 | A dashboard of ten panels loading; a busy Button; "Sign in" pressed and 450 ms without the page, at 1 440 px and at 390 px; the warning that a session ends, continued | Ten skeletons, no logo; its own sign; the mark of the hero moves in its place, nothing over the screen; no logo | IDY-3.2 |
| 9 | The wait with reduced motion, with forced colors and with a screen reader | Still; still in one ink; the text said once | IDY-3.4 |
| 10 | The manifest, without a session; with a brand and a logo of the installation | Its members and its three icons, each served; the same bytes | IDY-1.6 |
