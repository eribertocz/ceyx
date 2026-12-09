# 10.1 Design system

## DSG-1 Layers of values
- **DSG-1.1.** **Primitive values:** the scales below (colors, sizes, spacing). Nothing else exists.
- **DSG-1.2.** **Semantic values:** roles that point to a primitive value (`surface`, `text`, `text-muted`,
  `border`, `action`, `selection`, `positive`, `negative`, `warning`). Light, dark and high
  contrast are three sets of semantic values over the same scales; dark mode is chosen step by
  step, never an automatic inversion.
- **DSG-1.3.** **Component values:** a component uses only semantic values. A literal color, size or duration
  in a component fails CI.
- **DSG-1.4.** The single source of every value is the tokens document (`ceyx.tokens`, CON-23). The CSS
  custom properties of the door `design/` (9.8) and the values hosted pieces receive are
  generated from it; CI fails when they differ.
- **DSG-1.5.** High contrast: text at least 7:1 on its surface, borders and marks at least 4.5:1, focus
  always visible, no information by tint alone. It is chosen in Preferences and follows the
  system's "more contrast" and forced-colors settings, where the system's colors win.

## DSG-2 Color
| Scale | Steps (light to dark) | Use |
|---|---|---|
| Blue (brand) | `#e8f1fc #cfe2fa #a3c8f5 #6ea8ee #3b87e3 #1463c9 #0e4a99 #0b3a78 #0a2d5c` | Action `#1463c9`; selection `#e8f1fc`; action in dark mode `#5aa2f5` |
| Cool gray | `#ffffff #f6f7f9 #eceef2 #e3e6ea #c9ced6 #9aa3af #6f7985 #5b6470 #3d454f #252b33 #16191d #0e1116` | Surfaces, borders, text |
| Orange (highlight) | `#f47230` (light), `#e76624` (dark) | One highlighted mark in a chart; never an action, never a state |
| States | positive `#0b7a3b` / `#3ecf7a`; negative `#c62828` / `#ff7b72`; warning text `#7a4d00` on `#fff4dc` | Always with a sign and a text, never color alone |

- **DSG-2.1.** Text has a contrast of at least 4.5:1 on its surface; large text (24 px or more) and marks at
  least 3:1. A CI check computes it for every pair of semantic values, in every mode.
- **DSG-2.2.** The company brand (4.1) replaces the blue scale: the administrator gives one color, Ceyx
  derives the scale, runs the same checks and refuses a color that fails.

## DSG-3 Chart colors
- **DSG-3.1.** Categorical, in fixed order, never cycled: light `#257de0 #f47230 #00b894 #f2a600 #ee7fac
  #008a17 #6a4ce2 #ec4647`; dark `#338ced #e76624 #00a888 #d28e05 #e24d8b #0aac23 #9887ef
  #eb6263`. A ninth series folds into "Other" (when the model gives it) or small multiples.
- **DSG-3.2.** Verified 2026-12-08 on Ceyx's surfaces (`#ffffff`, `#171b22`): separation between adjacent
  colors (OKLab ΔE × 100) measured at 10 or more under color blindness, where 8 is required,
  and at 20 or more under normal vision, where 15 is required. In light mode four colors are below 3:1 against the surface, so identity
  is never by color alone: direct labels or the table view are always present.
- **DSG-3.3.** A member keeps its color in every chart and at every drill level of a dashboard (TBL-10.7).
- **DSG-3.4.** Magnitude: one hue, `#e8f1fc` to `#0b3a78`. Two directions: orange `#c2410c` to blue `#0e4a99`
  through neutral gray `#e3e6ea`. Never a rainbow.
- **DSG-3.5.** The palette check runs in CI for both modes; a palette change that fails it is rejected.

## DSG-4 Type
- **DSG-4.1.** Interface typeface: Inter, variable, self-hosted (decision of the maintainer, 2026-12-08).
- **DSG-4.2.** Six sizes and no other: 40/600 main figure; 28/700 screen title; 18/600 panel title; 15/400
  text; 14/400 table value; 12/500 label. No text below 12 px.
- **DSG-4.3.** Figures always tabular (`font-variant-numeric: tabular-nums`) and right-aligned in columns.
- **DSG-4.4.** Numbers and dates in the format of the person's language (`Intl`); the minus sign is U+2212.

## DSG-5 Space, shape, layers
- **DSG-5.1.** Spacing: multiples of 4: 4, 8, 12, 16, 24, 32, 48.
- **DSG-5.2.** Radius: 6 controls, 12 panels, full for chips.
- **DSG-5.3.** Layers: 0 panel (border only), 1 menus and notices, 2 dialogs. In dark mode a higher layer is
  a lighter surface, not a stronger shadow.
- **DSG-5.4.** Two densities, chosen by each person: comfortable (row 44 px) and compact (row 32 px). Touch
  targets are at least 44 px on touch screens in both.
- **DSG-5.5.** Focus: a 2 px ring in the action color, 2 px away, on every focusable element, always visible
  with the keyboard.
- **DSG-5.6.** Screen widths: phone under 640, tablet 640 to 1023, computer 1024 to 1439, wide 1440 or more.

## DSG-6 States every component has
Default, hover, pressed, focus, selected, disabled, loading (skeleton of the final shape), empty
("no results" with its cause and an action), error (cause, request identifier, retry). Empty is
never drawn like error (SC-12).

## DSG-7 Motion
- **DSG-7.1.** Three durations: 120 ms response to touch; 200 ms open and close; 320 ms transform (chart marks
  changing value, drill, tab change).
- **DSG-7.2.** Marks transform from their old value to the new one; they never jump. Leaving is fast,
  arriving is soft (ease-out).
- **DSG-7.3.** Under "reduced motion" of the system, nothing moves: changes are immediate.

## DSG-8 Icons
Lucide (9.8), 1.5 px stroke, sizes 16, 20 and 24, in the text color; an icon-only button has an
accessible name.

## Reference mockup
The design system mockup (second version), reviewed by the maintainer outside the repository.
