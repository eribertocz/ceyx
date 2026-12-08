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
