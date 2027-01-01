# 10.1 Design system

The values every screen, chart and hosted piece is drawn with: colors, type, space, states,
motion, icons and languages. The approved reference images live in `spec/interface/reference/`
(CHT-1.7); a mockup is never the authority.

## DSG-1 Layers of values
- **DSG-1.1.** **Primitive values:** the scales of DSG-2.6, DSG-3.1, DSG-3.4 and DSG-5.10 (colors,
  sizes, spacing, times). Nothing else exists: a value outside them fails CI.
- **DSG-1.2.** **Semantic values:** roles that point to a primitive value. The closed list of roles
  and the primitive of each, per theme, is DSG-2.3. There are four themes over the same scales:
  light, dark, high-contrast light and high-contrast dark, named in data `light`, `dark`,
  `high-contrast-light` and `high-contrast-dark`. Each is chosen step by step; none is an
  automatic inversion of another.
- **DSG-1.3.** **Component values:** a component uses only semantic values. A literal color, size or
  duration in a component fails CI.
- **DSG-1.4.** The single source of every value is the tokens document (`ceyx.design_tokens`,
  CON-23). The CSS custom properties of the door `design/` (9.8) and the values hosted pieces
  receive are generated from it; CI fails when they differ.
- **DSG-1.5.** High contrast: text at least 7:1 on its surface, borders and marks at least 4.5:1,
  focus always visible, no information by tint alone. A person turns it on or off in Preferences
  (`preferences.high_contrast` = `on` or `off`, CON-19.6); with `system`, the default, it follows
  the system's "more contrast" setting (`prefers-contrast: more`).
- **DSG-1.6.** High contrast exists in light and in dark: the person's theme (light or dark) picks
  which. DSG-2.3 and DSG-3.1 list its values, and the checks of DSG-2.4 and DSG-3.5 run in all four
  themes.
- **DSG-1.7.** Forced colors are a separate mode. Under `forced-colors: active` Ceyx uses system
  colors only: text `CanvasText`, surfaces `Canvas`, links and actions `LinkText`,
  `text-on-action` `Canvas` (a link's own pair, reversed), controls `ButtonFace` and `ButtonText`,
  focus `Highlight`, `::selection` `HighlightText` on `Highlight`, disabled `GrayText`. A selected
  item (DSG-6.3) keeps `CanvasText` on `Canvas` with a 2 px `Highlight` border and its check mark.
  Focus rings are `outline`, never a shadow. What the engines draw follows DSG-1.9.
- **DSG-1.8.** Precedence, strongest first: forced colors; the person's high contrast; the
  dashboard's `look.theme` (CON-2); the person's theme. `look.density` is only the default of a
  dashboard: the person's density wins when the person set one. A dashboard never turns off high
  contrast, reduced motion (DSG-7.3), patterns (VIS-14.7) or a person's density.
- **DSG-1.9.** Under forced colors the chart, table and map engines read the system colors when
  they draw (canvas included) and draw again when they change. Series are told apart by the
  patterns of VIS-14.7 and by direct labels; magnitude by labelled classes (DSG-3.9).

## DSG-2 Color
- **DSG-2.1.** Text has a contrast of at least 4.5:1 on its surface (WCAG 2.2 formula); large text
  (24 px or more, or 18.66 px bold) at least 3:1; marks, the borders of controls and the focus ring
  at least 3:1. In high contrast DSG-1.5 replaces these numbers. The check is DSG-2.4.
- **DSG-2.2.** The company brand (4.1) replaces the blue scale: the administrator gives one color
  and Ceyx derives the scale and accepts or refuses it by DSG-2.5.
- **DSG-2.3.** The semantic values and their primitive in each theme are these; a pair "a / b" is
  surface / text:

| Semantic value | Light | Dark | High-contrast light | High-contrast dark |
|---|---|---|---|---|
| `surface-sunken` (page) | `#f9fafd` | `#0c0e16` | `#ffffff` | `#000000` |
| `surface` (panel, layer 0) | `#ffffff` | `#191b26` | `#ffffff` | `#000000` |
| `surface-raised-1` (menus, notices) | `#ffffff` | `#232632` | `#ffffff` | `#000000` |
| `surface-raised-2` (dialogs) | `#ffffff` | `#232632` | `#ffffff` | `#000000` |
| `surface-dimmed` | `#f9fafd` | `#0c0e16` | `#ffffff` | `#000000` |
| `text` | `#191b26` | `#f2f3f8` | `#0c0e16` | `#ffffff` |
| `text-muted`, `text-dimmed` | `#595d6c` | `#a1a4b2` | `#343746` | `#c7cad5` |
| `text-on-action` | `#ffffff` | `#121540` | `#ffffff` | `#000000` |
| `border` (decorative) | `#e0e2ea` | `#343746` | `#191b26` | `#e0e2ea` |
| `border-control`, `axis`, `no-data` | `#7c7f8f` | `#7c7f8f` | `#191b26` | `#e0e2ea` |
| `action`, `focus` | `#5057dc` | `#93a3ff` | `#2d308d` | `#b1befe` |
| `selection` | `#f4f6fe` | `#121540` | `#e5eaff` | `#121540` |
| `highlight` | `#f47230` | `#e76624` | `#c85101` | `#f47230` |
| `highlight-outline` | `#ef6d2a` | `#e76624` | `#c85101` | `#f47230` |
| `positive` | `#0b7a3b` | `#3ecf7a` | `#0b5a2a` | `#86efac` |
| `negative` | `#c62828` | `#ff7b72` | `#8e1616` | `#fca5a5` |
| `warning` | `#8a5300` | `#fcb453` | `#6b4000` | `#fde68a` |
| `positive-surface` | `#e5faea` | `#16321f` | `#ffffff` | `#000000` |
| `negative-surface` | `#ffefee` | `#41211e` | `#ffffff` | `#000000` |
| `warning-surface` | `#fff2de` | `#39280a` | `#ffffff` | `#000000` |
| `mark-dimmed`, `mark-neutral` | `#7c7f8f` | `#7c7f8f` | `#595d6c` | `#a1a4b2` |
| `zero-line` | `#343746` | `#c7cad5` | `#0c0e16` | `#ffffff` |
| `grid-line` (decorative) | `#e0e2ea` | `#232632` | `#a1a4b2` | `#595d6c` |
| `skeleton` (decorative) | `#f2f3f8` | `#232632` | `#c7cad5` | `#343746` |
| `scrim` | `#0c0e16` at 60 % | `#0c0e16` at 60 % | `#0c0e16` at 60 % | `#000000` at 60 % |
| `chip-filter` | `#e5eaff` / `#2d308d` | `#121540` / `#ced7ff` | `#ffffff` / `#2d308d` | `#000000` / `#b1befe` |
| `chip-selection` | `#343746` / `#ffffff` | `#c7cad5` / `#0c0e16` | `#0c0e16` / `#ffffff` | `#ffffff` / `#000000` |
| `chip-drill` | `#f2f3f8` / `#191b26` | `#232632` / `#f2f3f8` | `#ffffff` / `#0c0e16` | `#000000` / `#ffffff` |

  In high contrast every layer and every state surface has a 1 px `border-control` border, since
  the surfaces are equal; state surfaces differ by their icon and word (DSG-2.6).
- **DSG-2.4.** The tokens document declares every foreground and background pair in use, with its
  kind (text, large text, mark). CI computes the contrast of exactly those pairs in the four themes
  against DSG-2.1 and DSG-1.5, and fails when a pair fails or when a component uses a pair that is
  not declared. A rule of a `.svelte` or `.css` file that sets `color`, `fill`, `stroke`,
  `border-color` or `outline-color` and `background` or `background-color` to color tokens uses
  that pair (foreground, background); a rule that sets one side only uses none. `boundaries` holds
  this part. At least these are declared: `text`, `text-muted`, `text-dimmed`, `action`,
  `positive`, `negative` and `warning` on the four surfaces; `border-control`, `focus`, `axis`,
  `zero-line` and `no-data` on the four surfaces; `text` and `text-muted` on `selection`; `focus`
  on `selection`; `text-on-action` on `action`; each state color and `text` on its state surface;
  `text-dimmed` and `mark-dimmed` on `surface-dimmed`; `mark-dimmed` and `highlight-outline` on
  `surface`; the three chips. Computed on 2026-12-09, the values of DSG-2.3 pass all of them (260
  checks; smallest margin 0.03).
- **DSG-2.5.** Brand derivation. The brand color is converted to OKLCH (L, C, h). The nine steps
  of the brand scale have the lightness 0.955, 0.906, 0.822, 0.721, 0.621,
  0.515, 0.422, 0.358, 0.303; hue h; and chroma 0.018, 0.039, 0.075, 0.119, 0.158, 0.175, 0.142,
  0.117, 0.093 multiplied by C ÷ 0.175 (at most 1.25), then brought inside sRGB by the gamut mapping of CSS
  Color Module Level 4 (its binary search on chroma in OKLCH, until the clipped color is within
  an OKLab distance of 0.02 of the searched one, with a search tolerance of 0.0001); each channel is rounded to the nearest of its 256 levels. Same input, same
  bytes. The brand scale takes the place of the indigo in `action`, `focus`, `selection`,
  `chip-filter` of DSG-2.3, step for step (IDY-2.4); `text-on-action` keeps its value. It is accepted only if, in the four
  themes, the pairs of DSG-2.4 that use those values pass, and `action` differs from `positive`,
  `negative`, `warning` and `highlight` by an OKLab distance (× 100) of at least 10 under normal
  vision and 5 under the protan and deutan simulations of DSG-3.2. A brand whose hue is within
  30° of the hue of `positive` (151°), `negative` (27°), `warning` (71°) or `highlight` (44°), or
  whose chroma is under 0.03, is refused. A refusal (`CYX_DSG_BRAND_REFUSED`, ADM-2.5) names the
  test that failed and "the nearest that passes": the brand with its hue moved by the fewest whole
  degrees (the lower hue on a tie) that passes, or none when no hue passes. The tests run in
  this order, and the refusal names the first that fails: `chroma` (under 0.03); `hue positive`,
  `hue negative`, `hue warning`, `hue highlight` (a difference of 30° or less); then per theme,
  in the order light, dark, high-contrast light, high-contrast dark, the pairs of DSG-2.4 that use
  the brand values in the order DSG-2.4 lists them (`contrast <theme> <foreground> on
  <background>`), then the distances of `action` from `positive`, `negative`, `warning` and
  `highlight` under normal, protan and deutan vision (`distance <theme> <vision> <slot>`).
  `action`, `text-on-action` and the text of `chip-filter` are of the kind text; `focus` is of
  the kind mark; the four surfaces are `surface-sunken`, `surface`, `surface-raised-1` and
  `surface-raised-2`. The simulations are those of DSG-3.2 at severity 1.0. A moved hue is tested
  on the scale derived from (L, C, h ± d) before any rounding, and the color named is (L, C,
  h ± d) brought inside sRGB and rounded as above. The brand never
  changes the chart palettes, the magnitude and two-direction scales (DSG-3.4), the state colors
  or the highlight.
- **DSG-2.6.** The primitive color scales are these:

| Scale | Steps (light to dark) | Use |
|---|---|---|
| Indigo (brand) | `#f4f6fe #e5eaff #ced7ff #b1befe #93a3ff #6e7cf5 #5057dc #3b3db5 #2d308d #202366 #121540` | Action, focus, selection, filter chip, bar and hero |
| Cool gray | `#ffffff #f9fafd #f2f3f8 #e0e2ea #c7cad5 #a1a4b2 #7c7f8f #595d6c #343746 #232632 #191b26 #0c0e16 #000000` | Surfaces, borders, text |
| Orange (highlight) | `#f47230 #ef6d2a #e76624 #c85101` | One highlighted mark in a chart; never an action, never a state |
| Green (positive) | `#e5faea #0b7a3b #16321f #3ecf7a #0b5a2a #86efac` | Positive state and its surface |
| Red (negative) | `#ffefee #c62828 #41211e #ff7b72 #8e1616 #fca5a5` | Negative state and its surface |
| Amber (warning) | `#fff2de #8a5300 #39280a #fcb453 #6b4000 #fde68a` | Warning state and its surface |

  A state is always shown with an icon or sign and a word, never by color alone.

## DSG-3 Chart colors
- **DSG-3.1.** Categorical, eight slots in fixed order, never cycled. Light: `#5057dc #b88303
  #029393 #ae1b80 #7a793b #976bc6 #185f92 #924a03`. Dark: `#6977f0 #d1a018
  #0da5a9 #ab3f84 #74a869 #ab88da #1f709f #aa6838`. High-contrast light: `#3c4af4 #a661fc #8b39be
  #be2891 #d0a105 #139c02 #02b097 #0db1fd`. High-contrast dark: `#5f6ef9 #af79ff #c74fc0 #de3c74
  #eec846 #38a710 #1bb9ad #0bbefe`. The two of high contrast have hue families of their own. It is the default palette, named `ceyx`
  (`look.palette`, CON-2.12); DSG-3.10 and DSG-3.11 give the others. What happens with a ninth
  series is VIS-4.2.
- **DSG-3.2.** Separation. In every theme, every pair of the eight slots (28 pairs, since color
  follows the member and any two can be neighbors) has an OKLab distance (× 100) of at least 10.5
  under normal vision and at least 5.5 under simulated protan, deutan and tritan vision (Machado,
  Oliveira and Fernandes 2009, severity 1.0, applied in linear RGB), and at least 7.5 under the
  same three simulations at severity 0.6, the partial forms most people with color blindness
  have. These numbers can be met by eight hues; color never carries identity alone (VIS-14.1). The check of DSG-3.5 prints the seven matrices per theme.
- **DSG-3.3.** A member keeps its color in every chart and at every drill level of a dashboard
  (TBL-10.7), by the assignment of DSG-3.7.
- **DSG-3.4.** Magnitude: one hue, eight steps, `#e8f1fc #cfe2fa #a3c8f5 #6ea8ee #3b87e3 #1463c9
  #0e4a99 #0b3a78`; the lowest class takes the step nearest to the surface, so the order is
  reversed in the dark themes. Two directions: seven steps from orange to blue through neutral
  gray, `#c2410c #d37d63 #deb2a6 #e3e6ea #9cb2d1 #587eb6 #0e4a99`, the same order in every theme.
  With fewer classes, steps are taken evenly spaced and always include the ends (and the middle,
  for two directions). Never a rainbow.
- **DSG-3.5.** The palette check (`palette`, CIN-1.4) runs in CI for the four themes on the
  values of the tokens document: the contrast of the pairs of DSG-2.4, the separations of
  DSG-3.2, the outline steps of DSG-3.6, the distances of DSG-3.8 and the text color of each
  step of DSG-3.9. While the tokens document holds no scale of DSG-3.4, it checks no step of
  DSG-3.9 and prints `DSG-3.9: the tokens document holds no scale; nothing checked`. It is the authority: a palette value that fails it is rejected, and the values of the
  tokens document are corrected until it passes, before 0.2.0 is released (see "To verify"). It
  also prints the APCA lightness contrast (Lc) of each pair of DSG-2.4, from the working draft of
  WCAG 3, as information that fails nothing, until a published version of WCAG adopts it.
- **DSG-3.6.** Mark contrast. Every mark has at least 3:1 against its surface (4.5:1 in high
  contrast), by its fill or by a 1 px outline in a darker step of the same hue (token
  `<theme>.color.chart.<palette>.outline.<N>`, beside the slots of its palette); lines, points and text in a series color use the outline step. A slot
  that passes by its fill has no outline step. The light and
  dark themes need none. The outline steps are, in high-contrast light: slot 2 `#9750eb`, slot 5 `#987000`, slot 6
  `#008900`, slot 7 `#00856f`, slot 8 `#007bbf` (fills at 3.66, 2.39, 3.63, 2.74 and 2.41). High-contrast dark needs none. `highlight` uses `highlight-outline`. A step is found by
  lowering the OKLCH lightness of the fill by 0.005 at a time (raising it, in a dark theme), each
  step brought inside sRGB by the gamut mapping of CSS Color 4 (as DSG-2.5) and rounded to 8 bits
  per channel, until the contrast is reached. `palette` checks, per theme and palette, that a
  slot under the contrast has an outline step equal to this derivation, and that a slot that
  passes by its fill has none; a failure names the theme, the palette and the slot.
- **DSG-3.7.** Colors are assigned per dashboard and field, not per chart: first the members the
  author fixed (EDT-16.2); then the other members in the order the model gives the field, else in
  order of first appearance following the tree order of the dashboard (NAV-3.1) and, inside a
  panel, the order of its query; up to eight. A field with more than eight distinct members
  across the dashboard gets no categorical color by member: its charts use slot 1 with direct
  labels, or small multiples (VIS-4.2). The assignment is part of the plan (CHT-1.6), so it is the
  same for every reader of the same result, in exports and in print.
- **DSG-3.8.** Reserved meanings. `highlight` is not a categorical slot: a chart that highlights
  one mark draws the others in `mark-neutral` and uses no categorical color. A chart that uses the
  state colors (variance, format by value) uses no categorical color. No categorical slot is
  within an OKLab distance (× 100) of 10.5 of `positive`, `negative` or `highlight` of its theme.
- **DSG-3.9.** A scale used as background. Each step lists the text color that gives at least
  4.5:1 on it: `text` of the light theme (`#0e1116`) on magnitude steps 1 to 5 and on two-direction
  steps 2 to 6; `#ffffff` on magnitude steps 6 to 8 and on two-direction steps 1 and 7 (lowest:
  4.57). A step on which neither passes is not in a scale. Cells, regions and heatmap tiles have
  a 1 px `border-control` outline, so the lightest class is seen on its surface. "No data" is a
  pattern of dots in `no-data` on `surface`, distinct from every class in forced colors and in
  gray print. The legend of a scale always states the range of each class as text.
- **DSG-3.10.** Predefined palettes. Besides `ceyx`, the design system offers three categorical
  palettes of eight slots, each with its values for the four themes: `soft` (lower chroma, for
  dense dashboards), `vivid` (higher chroma, for screens on a wall) and `color_safe` (a
  separation of at least 12 under each simulation of DSG-3.2). Each passes every check of
  DSG-3.5, as `ceyx` does, and its values are tokens (CON-23.4). The author chooses one per
  dashboard (`look.palette`, CON-2.12); the palette colors every chart, KPI card, table and map of
  the dashboard that uses categorical color, and nothing else changes: the magnitude and
  two-direction scales (DSG-3.4), the state colors and `highlight` stay those of DSG-2.6.
- **DSG-3.11.** The company's palette. The administrator may give one categorical palette of
  eight colors for the light themes and eight for the dark themes (CFG-9.11). Ceyx derives the
  outline steps of DSG-3.6 in each of the four themes and accepts the palette only if every
  check of DSG-3.5 passes in all four; otherwise Ceyx does not start (ADM-1.5) and the refusal
  (`CYX_DSG_PALETTE_REFUSED`) names the theme, the check and the slots that fail. An accepted
  palette is offered as `company`, and a new dashboard starts with it; without it, with `ceyx`.
  A dashboard whose palette is not offered (a palette removed, or a dashboard imported from
  another installation) is drawn with `ceyx`, and its check names the missing palette (CON-2.9).
- **DSG-3.12.** How a palette is made. Every palette of DSG-3.1 and DSG-3.10 is built in OKLCH:
  eight hues spread around the circle, never two of the same family; a chroma and a lightness
  chosen per theme so that no slot stands out from the others more than its neighbors do; in the
  dark themes the values are raised in lightness and lowered in chroma, never inverted; the
  order of the slots puts the most distant colors next to each other. Before a palette enters,
  the palette check (DSG-3.5) draws its sheet, the eight slots in the four themes with sample
  bars, lines and points, and the maintainer approves it from that sheet as a reference image
  (FLU-6.5); a change of its values needs the same approval. The sheet is an SVG written to the
  path given on the command line, and CI keeps it as an artifact: one row per theme on its
  `surface`, one column per slot in slot order, each cell a bar of 40 × 24 px, a line of 40 px at
  2 px and a point of radius 4 px. The approved sheet is `spec/interface/reference/palette-ceyx.svg`,
  compared byte for byte; while it does not exist, the check writes the sheet and passes on it.

## DSG-4 Type
- **DSG-4.1.** Interface typeface: Inter, self-hosted (9.8), in the four weights the design
  system uses (400, 500, 600, 700), one static file each, from the approved package.
- **DSG-4.2.** Six sizes and no other, as size/weight: 40/600 main figure; 28/700 screen title;
  18/600 panel title; 15/400 text; 14/400 table value; 12/500 label; and, only for the value of a large KPI
  card (KPI-1.6), 56/600 display. No text below 12 px. The px
  values are at the browser's default font size (DSG-4.7).
- **DSG-4.3.** Figures are tabular (`font-variant-numeric: tabular-nums`) in columns, right-aligned,
  and where they change in place. No other text is: it would widen the hyphen of names and words.
- **DSG-4.4.** Numbers and dates are formatted with `Intl` as DSG-4.5 decides; the minus sign shown
  is U+2212 (DSG-4.6).
- **DSG-4.5.** Who decides a format. This rule is the only authority; other rules cite it.
  1. The words and the locale: DSG-4.12.
  2. The unit and the currency code come only from the catalog (`business.unit`); the default
     number of decimals is the scale of the result's type, and at most one for a percentage calculated in
     Ceyx (its exact value as KPI-1.22 says). The author may only lower the decimals
     shown and choose a short form (EDT-5.9); never a unit, a currency or a scale.
  3. Grouping is always on (`useGrouping: 'always'`), so 1234 and 12 345 align in a column.
  4. Short forms use Ceyx's own texts per language (ENG-3.17), not `Intl` compact notation:
     "mil", "M", "mil M" in Spanish; "K", "M", "B" in English. An axis that uses one says it in
     its title.
  5. Weeks are ISO weeks (Monday first; Menura QRY-4.1). Labels of week and quarter are Ceyx
     texts ("S05 2026", "T1 2026"; "W05 2026", "Q1 2026"); the year of a week is its ISO year.
  6. A column that holds more than one currency shows the code in every cell.
  7. A public view: DSG-4.9.
  8. Files: DSG-4.10.
  9. The text produced for a value, a locale and the pinned browser versions of CIN-5 is fixed by
     the test cases below; a difference between browsers is a defect.
- **DSG-4.6.** Minus sign and the clipboard. Display replaces the `minusSign` part of
  `formatToParts` with U+2212. A copy puts two forms on the clipboard: `text/plain` with the exact
  value (PRI-3): ASCII minus (U+002D), no grouping, no unit, no short form, and the decimal mark
  of `formats`; and `text/html` with the text as shown. A rounded or short text is never the only
  form. A screen reader gets the number through an accessible name it reads as negative ("minus
  1 234,5" in the interface language).
- **DSG-4.7.** Sizes of type, and every height that contains text, are in `rem` (16 px = 1 rem); a
  row or header height is a minimum. With the text spacing of WCAG 1.4.12 (line height 1.5,
  paragraph spacing 2, letter spacing 0.12, word spacing 0.16 times the size) or a default font
  size of 200 %, no text is cut or overlaps: rows and panel headers grow. The compact row holds
  one line of text; two lines only in comfortable.
- **DSG-4.8.** Typefaces of dashboard content (CON-2 `look.typeface`), a closed set, all
  self-hosted under OFL-1.1 (9.8): `sans` Inter (the default); `serif` Source Serif 4; `condensed`
  IBM Plex Sans Condensed; `mono` IBM Plex Mono; and `company`, the company typeface when one is
  installed by configuration (CFG-9.3, ADM-10.5). Each has one fallback stack: `system-ui, sans-serif` for `sans`, `condensed` and
  `company`; `ui-serif, serif`; `ui-monospace, monospace`. Text of the data in a script the
  typeface lacks uses the fallback and is wrapped in `<bdi dir="auto">`. A company typeface is
  accepted as DSG-4.11 says. Hosted pieces receive the font files by CON-20; map labels by
  MAP-3.
- **DSG-4.9.** A public view uses the dashboard's `language` and the default locale (DSG-4.5).
- **DSG-4.10.** Files: CSV and Parquet are never formatted by locale; the options are those of
  EXP-3 (DSG-4.5).
- **DSG-4.11.** A company typeface (ADM-10.5) is accepted only with tabular figures, U+2212,
  U+2026, U+00A0, U+202F and every letter of the interface languages (DSG-9.1), else
  `CYX_DSG_TYPEFACE_REFUSED`; when its line metrics differ from Inter's by more than 5 %, Ceyx
  sets `size-adjust` so that they match. Each file is checked:
  1. Tabular figures: a `tnum` feature in `GSUB`, or the ten digits U+0030 to U+0039 with one
     advance width in `hmtx`; either is enough.
  2. The letters: `A`–`Z`, `a`–`z`, `Á É Í Ó Ú Ü Ñ á é í ó ú ü ñ`, and `¿ ¡`, which the Spanish
     texts use.
  3. The line metrics are `(ascender − descender + line gap) / unitsPerEm`, from `OS/2`
     (`sTypoAscender`, `sTypoDescender`, `sTypoLineGap`) when bit 7 of `fsSelection` is set,
     else from `hhea`. Inter's is 2 478 / 2 048 (Inter 4: `unitsPerEm` 2 048, ascender 1 984,
     descender −494, line gap 0). The difference is `|company − Inter| / Inter`; above 0.05,
     `size-adjust` is `Inter / company` as a percentage with two decimals, rounded half to
     even (`size-adjust: 96.25%`).
- **DSG-4.12.** `preferences.language` (`es` or `en`, DSG-9) decides the words.
  `preferences.formats`, a BCP 47 locale with a region from the closed list capabilities publish
  (CON-12) [Default: `es-ES`, `es-MX`, `es-AR`, `es-BO`, `es-CL`, `es-CO`, `es-PE`, `es-US`,
  `en-US`, `en-GB`], decides decimal mark, grouping mark, date order and where a currency stands
  (DSG-4.5). At first sign-in it is the first of the browser's languages found in the list, else
  the installation's default locale [Default `es-ES`]; the person changes it in Preferences.

## DSG-5 Space, shape, layers
- **DSG-5.1.** Spacing: 2, and multiples of 4: 4, 8, 12, 16, 24, 32, 48.
- **DSG-5.2.** Radius: 4 chart marks, 6 controls, 12 panels, full for chips.
- **DSG-5.3.** Layers: 0 panel, 1 menus and notices, 2 dialogs. Dark: a higher layer is a lighter surface.
- **DSG-5.4.** Two densities, chosen by each person (`preferences.density`, CON-19.6):
  comfortable (row 44 px) and compact (row 32 px). Every pointer target is at least 24 × 24 CSS px, or has 24 px between
  its center and the center of the next target, in both densities. On a coarse pointer (`pointer:
  coarse`) a target is at least 44 × 44 CSS px and rows that are targets keep 44 px in compact
  too. A chart mark smaller than this is reached through the nearest-mark area of VIS-8.4.
- **DSG-5.5.** Focus: a 2 px ring in `focus`, 2 px away from the element, drawn as `outline`, on
  every focusable element, always visible with the keyboard; at least 3:1 against what is beside
  it (DSG-2.4).
- **DSG-5.6.** Screen widths, in CSS px: narrow under 640, medium 640 to 1023, computer 1024 to
  1439, wide 1440 or more. A width only rearranges; it never removes a function. What "phone"
  means for a function is LAY-1.11.
- **DSG-5.7.** A focused element is never fully covered by a sticky, frozen, pinned or floating
  area: the scroll padding of a scrolling area equals the size of those areas. A grid: DSG-5.11.
- **DSG-5.8.** When the focused element is removed (a chip, a panel, a row), focus moves to its
  next sibling, else the previous one, else the heading of its container. Closing a layer (menu,
  sheet, dialog, detail window, full screen) returns focus to the element that opened it. Dialogs
  and sheets keep focus inside and are `aria-modal`.
- **DSG-5.9.** Every result reached by dragging, by a path gesture, with several fingers or by a
  long press is also reached with single clicks or taps and with the keyboard: a width by a
  "Width…" action (a number, narrower, wider); a range on an axis by choosing a start mark and an
  end mark, or "From… To…"; an area by "select marks in view" and add or remove per mark; a range
  of cells by click, then Shift+click; a swipe by previous and next buttons; a long press by a
  "Select several" button; a move or a resize by buttons (LAY-1.7).
- **DSG-5.10.** The tokens document also holds these values, and CON-23.1 lists them:

| Token | Value |
|---|---|
| `line-height` per size | 1.1 for 56; 1.2 for 40 and 28; 1.3 for 18; 1.45 for 15, 14 and 12 |
| `stroke.1`, `stroke.1-5`, `stroke.2` | 1, 1.5 and 2 px |
| `space.2` | 2 px |
| `radius.mark` | 4 px |
| `font.family.code` | `ui-monospace, monospace` (identifiers for machines, DSG-11.6) |
| `mark.bar.min`, `mark.bar.max` | 4 px, 48 px (thickness of a bar) |
| `easing.enter` | `cubic-bezier(0, 0, 0.2, 1)` |
| `easing.exit` | `cubic-bezier(0.4, 0, 1, 1)` |
| `easing.move` | `cubic-bezier(0.4, 0, 0.2, 1)` |
| `duration.touch`, `duration.open`, `duration.move` | 120 ms, 200 ms, 320 ms (DSG-7.1) |
| `delay.feedback` | 200 ms (no "updating" mark before it, DSH-6.1) |
| `delay.rest` | 300 ms (pointer at rest before a tooltip or a preview) |
| `delay.long-wait` | 10 s (DSH-6.1) |
| `delay.notice` | 6 s (what was done stays in sight, NAV-21.6) |
| `row` per density | 44 px comfortable, 32 px compact (minimums, DSG-4.7) |
| `panel-header` per density | 44 px comfortable, 32 px compact (minimums) |
| `breakpoint` | 640, 1024, 1440 px (DSG-5.6) |
| `icon.16`, `icon.20`, `icon.24` | 16, 20 and 24 px (the icon sizes of DSG-8.1) |
| `dialog.width` | 560 px (the widest a dialog is, DSG-10.4) |
| `frame.bar.collapsed`, `frame.bar.expanded` | 56 px, 240 px (the left bar, NAV-2.1) |
| `logo.width`, `logo.height` | 160 px, 32 px (the box of the logo, ADM-10.3) |
| `signin.card.width`, `signin.logo.width`, `signin.logo.height` | 400 px, 240 px, 72 px (the card and the box of the logo on the Sign-in screen, NAV-13.2) |
| `grid.row`, `grid.gap` | 16 px, 8 px (LAY-1.1) |
| `size-class` | The bounds of LAY-1.12 |
| `map.land`, `map.water`, `map.boundary`, `map.road`, `map.label` | Per theme: `surface-sunken`; blue step 1 (light themes) or step 9 (dark themes); `border-control`; `border`; `text-muted` (MAP-3.1) |

- **DSG-5.11.** A grid scrolls the focused cell clear of its frozen panes (DSG-5.7).

## DSG-6 States every component has
- **DSG-6.1.** Anything shown when the pointer is over an element (a tooltip, a preview, the
  children of a collapsed item, a full name) is also shown on keyboard focus and on touch. It
  can be dismissed with Escape without moving the pointer, can itself be pointed at without
  closing, and stays until dismissed or until its trigger has neither pointer nor focus.
  Shortened text gives its full text as the accessible name. It appears after `delay.rest`.
- **DSG-6.2.** "Dimmed" is drawn with the semantic values `text-dimmed`, `mark-dimmed` and
  `surface-dimmed`, never with an opacity. Dimmed text keeps 4.5:1 and dimmed marks 3:1 on their
  surface (DSG-2.4), and each dimmed item carries a second cue: an icon or a word. Only
  `disabled` (cannot be operated, cannot take focus) may go below those numbers.
- **DSG-6.3.** Every component that can be in one of these states draws it as stated:

| State | What is drawn |
|---|---|
| Default | Its semantic values |
| Hover | `surface-sunken` behind it, or `border-control`; never the only sign of anything |
| Pressed | `selection` behind it for `duration.touch` |
| Focus | The ring of DSG-5.5 |
| Selected | `selection` behind it, a check mark, and `aria-selected` or `aria-current`; a 1 px edge of 45 % `action` over `surface` in light and dark, a 2 px `action` border in high contrast |
| Disabled | `text-muted` on its surface, `aria-disabled`, no focus, no action |
| Loading | A skeleton in `skeleton` with the final shape and size; `aria-busy` |
| Empty | "No results", its cause and one action; inside a dialog, "No results" alone, the Close of the dialog being the way out |
| Error | The cause, the request identifier and "Retry" (ERR-1.7) |

- **DSG-6.4.** Empty is never drawn like error (SC-12): empty uses `text-muted` and no state
  color; error uses `negative` with its icon and the word "Error".

## DSG-7 Motion
- **DSG-7.1.** Three durations: 120 ms response to touch; 200 ms open and close; 320 ms transform
  (chart marks changing value, drill, tab change).
- **DSG-7.2.** Marks transform from their old value to the new one with `easing.move`; they never
  jump. What leaves uses `duration.touch` and `easing.exit`; what arrives uses `duration.open` and
  `easing.enter`.
- **DSG-7.3.** With reduced motion (the system's `prefers-reduced-motion: reduce`, or
  `preferences.reduced_motion` = `on`, CON-19.6) no position, size or shape is animated, DSG-7.2
  included (DSG-7.5). A change may cross-fade opacity for at most 120 ms. The progress line and
  skeletons are static. View transitions (NAV-9.1) are off. Maps: MAP-7.7 and MAP-3.5; screen
  mode: NAV-3.22.
- **DSG-7.4.** Nothing flashes more than three times in any second. A movement that starts by
  itself, lasts more than 5 s and is shown beside other content can be paused, stopped or
  hidden (screen mode: NAV-3.22).
- **DSG-7.5.** With reduced motion, chart marks take their new value without moving (DSG-7.2):
  at most a cross-fade of opacity of 120 ms.

## DSG-8 Icons
- **DSG-8.1.** Lucide (9.8), 1.5 px stroke, sizes 16, 20 and 24 (tokens `icon.16`, `icon.20`, `icon.24`), in the color of the text beside
  them. A button with only an icon has an accessible name and a tooltip (DSG-6.1) and meets
  DSG-5.4 whatever the size of its icon. An icon that only repeats the text beside it is hidden
  from a screen reader.
- **DSG-8.2.** **The icons of the frame.** Home is `house`; the control that expands the left
  bar (NAV-2.1) is `panel-left-open`, and `panel-left-close` while the bar is expanded. Collapsed,
  an item of the bar is its icon alone, and its text is its tooltip and its accessible name.

## DSG-9 Languages
- **DSG-9.1.** The interface exists in Spanish (`es`) and English (`en`), complete in both. Every
  text of the interface comes from the text catalog (ENG-3.17); none is written in a component.
- **DSG-9.2.** The interface language is `preferences.language` (CON-19.6). At first sign-in it is
  the first of the browser's languages that is `es` or `en`, else the installation's default
  language [Default `es`]; the person changes it in Preferences and the change applies without a
  reload. Without a session, NAV-6.5 decides.
- **DSG-9.3.** The texts an author writes in a dashboard are in one language, the dashboard's
  `language` (CON-2), and are shown as written in every interface language.
- **DSG-9.4.** Names and descriptions of metrics, fields and datasets are shown as the catalog
  gives them. Ceyx asks the catalog in the interface language (`Accept-Language`, Accipiter
  DIS-10.2) and never translates or changes them (PRI-5).

## Errors
| Code | When | Class | Message | Rule |
|---|---|---|---|---|
| `CYX_DSG_BRAND_REFUSED` | The brand color of the configuration fails a test of DSG-2.5 | `invalid_document` | The brand color cannot be used. | DSG-2.5 |
| `CYX_DSG_TYPEFACE_REFUSED` | A company typeface file is missing, unreadable or not a usable WOFF2 file, or lacks tabular figures or a required character | `invalid_document` | The typeface lacks characters Ceyx needs. | DSG-4.11 |
| `CYX_DSG_PALETTE_REFUSED` | The company's chart palette fails a check of DSG-3.5 in a theme | `invalid_document` | The chart palette cannot be used. | DSG-3.11 |

A language or a `formats` locale outside its closed list is refused as any preference is
(`CYX_PERSON_PREFERENCE_INVALID`, CON-19.6).

## Test cases
| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A component with a literal color or a pair not declared | CI fails and names it | DSG-1.3, DSG-2.4 |
| 2 | Every declared pair, four themes | All at or above 4.5:1 / 3:1; 7:1 / 4.5:1 in high contrast | DSG-2.1, DSG-1.5, DSG-2.4 |
| 3 | `prefers-contrast: more`, person's theme dark, `high_contrast` = `system` | High-contrast dark | DSG-1.5, DSG-1.6 |
| 4 | `forced-colors: active`, bar chart of three series on a canvas | System colors only; series by pattern and label; focus ring is an outline | DSG-1.9 |
| 5 | Dashboard `look.theme` = `light`, person in high-contrast dark; then person in dark | High-contrast dark stays; then light | DSG-1.8 |
| 6 | Dashboard `look.density` = `compact`, person set comfortable | Comfortable | DSG-1.8 |
| 7 | Brand `#7c3aed`; brand `#0e7490` | Accepted; scales `#f0eefe #e1dbfe #c7bafd #a991f9 #8e67f0 #723dd6 #562da3 #432480 #331d62` and `#eaf2f5 #d2e3ea #aacbd8 #78aec2 #4592ac #0a738f #08566c #094354 #0a3441` | DSG-2.5 |
| 8 | Brand `#c62828` (hue 27°); brand `#0f766e`; brand `#808080` | `CYX_DSG_BRAND_REFUSED`: within 30° of `negative`, nearest `#983eb8`; 8.0 from `positive`, nearest `#04747c`; no hue, none | DSG-2.5 |
| 9 | Palette check, four themes | The seven 8 × 8 matrices of each theme printed; a pair under 10.5 (normal), 5.5 (severity 1.0) or 7.5 (severity 0.6) fails | DSG-3.2, DSG-3.5 |
| 10 | Light theme, bar in slot 5 on `#ffffff` | Fill `#d0a157` with a 1 px outline `#b98b41`; a line in slot 5 is `#b98b41` | DSG-3.6 |
| 11 | A field with 11 members over two panels (top 8 each, different sets) | No color by member: slot 1 with direct labels, or small multiples | DSG-3.7 |
| 12 | The same member in two panels and in an exported image | Same slot in the three | DSG-3.3, DSG-3.7 |
| 13 | Chart with one highlighted bar | That bar in `highlight`, the others in `mark-neutral` | DSG-3.8 |
| 14 | Heatmap cell on magnitude step 5 and step 6 | Text `#0e1116` (5.19:1) and `#ffffff` (5.74:1); 1 px outline | DSG-3.9 |
| 15 | −1234.5, `formats` `es-ES`, `en-US` | "−1.234,5", "−1,234.5" (U+2212) | DSG-4.5, DSG-4.6 |
| 16 | 1234, `formats` `es-ES` | "1.234" | DSG-4.5 |
| 17 | 2 500 000 000 short, language `es`, `en` | "2,5 mil M", "2.5 B" by `formats` | DSG-4.5 |
| 18 | Copy the cell "−1.234,5" (`es-ES`) whose exact value is −1234.5678 | `text/plain` "-1234,5678"; `text/html` "−1.234,5" | DSG-4.6 |
| 19 | Public view of a dashboard with `language` `en`, browser in Spanish | English words, installation default locale | DSG-4.9 |
| 20 | Text spacing of WCAG 1.4.12; default font size 200 % | No text cut or overlapping; rows and headers grow | DSG-4.7 |
| 21 | Member name in a script Inter lacks | Fallback stack, inside `<bdi dir="auto">`; nothing shifts after load | DSG-4.8 |
| 22 | Company typeface without U+2212 | `CYX_DSG_TYPEFACE_REFUSED` | DSG-4.11 |
| 22a | A typeface without `tnum` whose ten digits share one advance; one without `ñ`; one without `¿` | Accepted; refused; refused | DSG-4.11 |
| 22b | A typeface whose line metrics are 2 800 / 2 048, without bit 7; the same with bit 7 and typographic metrics of 2 478 / 2 048 | `size-adjust: 88.50%`; no `size-adjust` | DSG-4.11 |
| 23 | 16 px icon button, fine pointer; coarse pointer, compact density | Target 24 × 24; 44 × 44 | DSG-5.4 |
| 24 | Tab through a dashboard with a sticky header and frozen columns | The focused element is never fully covered | DSG-5.11 |
| 25 | End the focused session, the last of the list of sessions (SGN-4.6); close a dialog | Focus on the session before it; on the button that opened the dialog | DSG-5.8 |
| 26 | Tooltip by pointer, by focus; Escape; pointer moved onto it | Shown in both; closes; stays | DSG-6.1 |
| 27 | A dimmed, operable value in a list | `text-dimmed` at 4.5:1 or more, with a word or an icon; no opacity | DSG-6.2 |
| 28 | Reduced motion, a filter changes a bar chart | No bar moves; a cross-fade of 120 ms at most | DSG-7.5 |
| 29 | First sign-in, browser languages `fr`, `en-GB`, `es` | Language `en`, formats `en-GB` | DSG-9.2, DSG-4.12 |
| 30 | `preferences.formats` = `fr-FR` | `CYX_PERSON_PREFERENCE_INVALID` | DSG-4.12 |
| 31 | Interface in English, dashboard `language` `es`, catalog in Spanish | Interface English; author texts and model names unchanged | DSG-9.3, DSG-9.4 |
| 32 | `forced-colors: active` on the frame and the Preferences screen | System colors only; focus ring is an outline, never a shadow | DSG-1.7 |
| 33 | Narrow width, focus moved to the last control above the bottom bar | The control is scrolled clear of the bar | DSG-5.7, NAV-2.3 |
| 34 | Reduced motion, moving between two screens | No view transition and nothing moves | DSG-7.3, NAV-9.2 |
| 35 | The palettes `soft`, `vivid` and `color_safe` in the four themes | Every check of DSG-3.5 passes; `color_safe` at 12 or more under each simulation | DSG-3.10 |
| 36 | A dashboard with `look.palette` `vivid`: a bar chart, a KPI card and a table colored by member | All three in the slots of `vivid`; the magnitude scale and the state colors unchanged | DSG-3.10 |
| 37 | A company palette whose slots 2 and 4 are 9 apart in the dark theme; then one that passes | `CYX_DSG_PALETTE_REFUSED` naming the dark theme, the separation and slots 2 and 4; then `company` offered and chosen for a new dashboard | DSG-3.11 |
| 38 | The palette sheet of `ceyx` | The eight slots in the four themes with sample bars, lines and points; the same image as the approved one | DSG-3.12 |
| 39 | Two slots 12 apart at severity 1.0 of deutan and 9 at severity 0.6 | `palette` fails, naming the pair, the simulation and the severity | DSG-3.2 |
| 40 | A pair of DSG-2.4 at 4.6:1 whose APCA Lc is 52 | `palette` passes and prints Lc 52 beside the pair | DSG-3.5 |
| 41 | The left bar collapsed, then expanded | Home drawn with `house` and its text as tooltip; the control with `panel-left-open`, then `panel-left-close` and the text of Home beside its icon | DSG-8.2 |
| 42 | The Empty state inside a dialog | "No results" alone: no cause and no action; the Close of the dialog closes it | DSG-6.3 |

## To verify
- The expected scales and nearest colors of test cases 7 and 8, computed again with the gamut
  mapping of CSS Color 4 (DSG-2.5) by the specification author in S5, before 14b.
- The values of the palettes `soft`, `vivid` and `color_safe` of DSG-3.10, made as DSG-3.12
  says and written here by the specification author with the check of DSG-3.5 before 0.15.0
  starts.
- The categorical values of DSG-3.1 against DSG-3.2 and DSG-3.8. Computed on 2026-12-09 with
  the method of DSG-3.2, they do not pass for every pair (adjacent slots do, at 20 or more under
  normal vision). Pairs under 15 with normal vision: light 1–7, 2–4, 2–5, 2–8, 5–8; dark the
  same and 3–6, 4–8. Lowest under simulation: light 3.6 (2–6, protan), dark 0.4 (3–5, deutan).
  Slots within 15 of a state color: light 6 (`positive`) and 8 (`negative`); dark 2, 3, 4, 5, 6
  and 8. Slot 2 of the light theme equals `highlight`. The palette is made again as DSG-3.12 says, and
  its values are corrected in the tokens document, with the `chart.N.outline` tokens DSG-3.6 needs,
  by the specification author until the check of DSG-3.5 passes and the maintainer approves its
  sheet, before 0.2.0; until then identity never rests on color (VIS-14.1). The check is built
  and tested on invented documents by row C4 (#254), and enters `just check` and CI only once the
  values pass, in its own row after them.
- The default list of `formats` locales (DSG-4.5) against the first installations.
- The line metrics of Source Serif 4, IBM Plex Sans Condensed and IBM Plex Mono against the
  panel-header heights of DSG-5.10, by image test.
