# 10.6 Quality of charts and of motion

These rules hold for every chart, whatever its type. The catalog of types and the rules of each
type are in the chapter "Charts".

## VIS-1 Parts

- **VIS-1.1.** The title and the description live in the header of the panel (10.5), never inside the plot.
- **VIS-1.2.** The plot has: marks, axes, grid, legend or direct labels, value labels, reference values,
  notes of the author. Each part is optional and has an automatic default.
- **VIS-1.3.** A person who gives only the intent of a chart gets these defaults (PRI-24); the same intent
  always gives the same chart.

## VIS-2 Axes and grid

- **VIS-2.1.** The axis of a bar or of an area starts at zero, always. A line may use a range that does not
   start at zero.
- **VIS-2.2.** Four to six ticks, on round numbers. The unit is said once (in the subtitle or the axis
   title), not on every tick. Large numbers are shortened by the rules of the language.
- **VIS-2.3.** A time axis writes each level once: the month on every tick, the year only where it changes.
- **VIS-2.4.** Labels are never drawn at an angle. Long names: two lines, then fewer labels, then cut with
   the full name on pointer or touch. For long names the default is horizontal bars.
- **VIS-2.5.** Grid: light horizontal lines only; no frame around the plot.
- **VIS-2.6.** One scale per chart by default. A second scale is allowed only in the combined chart (bars
   and a line): each axis is titled, each series says which axis it uses, and the check of the
   editor proposes two aligned panels as the clearer choice.
- **VIS-2.7.** A logarithmic scale is a choice of the author and is labeled as such.
- **VIS-2.8.** Time is continuous: a period without data keeps its place on the axis. Dates use the time
   zone of the session.
- **VIS-2.9.** With negative values the zero line is drawn stronger and bars grow from it in both
   directions.
- **VIS-2.10.** Small panels of one chart share one scale by default. The author may link the scale of
    several panels of a tab, so that they compare honestly, or free each one; a panel with its
    own scale beside linked ones says so.
- **VIS-2.11.** When data changes the axis adjusts with it. In the Highlight and Compare modes of 10.9 the
    axis stays fixed, so the person compares against the same ruler.
- **VIS-2.12.** An extreme value is never cut in silence. The author may cut the axis; the cut mark and the
    true value are then shown on the bar.

## VIS-3 Order

- **VIS-3.1.** Categories are ordered by value, largest first, unless the field has an order of its own
  (time, or an order the model declares). "Other" and "no value" always go last.
- **VIS-3.2.** The person can change the order from the chart; it is a step of undo and travels in the
  address.

## VIS-4 Color

- **VIS-4.1.** Color follows the member, never its position: the same member has the same color in every
   panel of the dashboard and under any filter or order.
- **VIS-4.2.** Eight categorical colors (10.1), in fixed order. A ninth series is never given a new color:
   the chart shows the main ones and says how many more there are (CHT-4.2), or is split in
   small panels. An "Other" mark exists only when the model gives that group.
- **VIS-4.3.** A quantity uses one hue from light to dark; a quantity with a middle point uses two hues and
   a neutral middle.
- **VIS-4.4.** The colors of states (good, warning, bad) are reserved and always come with a word or an icon.
- **VIS-4.5.** Text is never in the color of a series: names and values use the text colors.
- **VIS-4.6.** The author may fix the color of a member for the whole dashboard (for example, a brand).
- **VIS-4.7.** Fills are flat. No gradients, shadows or 3D on marks.

## VIS-5 Marks

- **VIS-5.1.** Bars: rounded 4 px at the data end, square at the base; 2 px between neighbors; a maximum
  thickness of 48 px, so few bars do not become blocks; a minimum of 4 px.
- **VIS-5.2.** Lines: 2 px. Markers only on few points, on pointer, and for a point with no neighbors.
- **VIS-5.3.** Areas: a 2 px line on top and a light fill.
- **VIS-5.4.** Stacked parts and overlapping marks are separated by 2 px of the surface color.
- **VIS-5.5.** A missing value is a gap, never a zero. A period not yet complete is dashed (as in 10.3).
- **VIS-5.6.** One single point is drawn as a point with its value, not as a line.

## VIS-6 States of a mark

The same five states in every chart, so a person learns them once:

| State | Look |
|---|---|
| Rest | The color of its series. |
| Pointer over | The mark is emphasized; the others step back slightly. |
| Selected | Full color with an outline; the rest dimmed (10.9). |
| Dimmed | Lighter, still readable and still reachable. |
| Keyboard focus | The focus ring of 10.1. |

Pointing at a name in the legend emphasizes its series. A color never changes to show a state:
color is identity; states use emphasis, outline and dimming.

## VIS-7 Names and values

- **VIS-7.1.** One series: no legend. Up to four series: the name beside the mark (the end of the line),
  no legend when the names do not collide. More: a legend on top, in the order of the marks.
- **VIS-7.2.** Value labels are selective: by default the last, the maximum and the minimum. "All" is a
  choice of the author and labels that collide are dropped, never overlapped.
- **VIS-7.3.** The format of a number comes from the model where it gives one, else from the author; the same
  metric has the same format in every panel. Figures use tabular digits.
- **VIS-7.4.** Within one chart all value labels use the same number of decimals. The detail window always
  gives the exact value.
- **VIS-7.5.** Numbers and dates are written by the rules of the person's language and region.
- **VIS-7.6.** No text in a chart is smaller than 12 px.
- **VIS-7.7.** A note of the author is tied to a point of the data (a date, a member), not to a place on the
  screen: it follows its point through filters and sizes. When its point is filtered out the
  note leaves with it, and the panel says how many notes are not in view.

## VIS-8 Detail window (pointer, touch, keyboard)

- **VIS-8.1.** One design for every chart: a heading (the category or the date), then one row per series
   with its mark, its name and its exact value.
- **VIS-8.2.** On lines and areas a vertical guide shows all the series at that point.
- **VIS-8.3.** It appears at once, beside the mark, never over it, and never leaves the screen.
- **VIS-8.4.** The area that reacts is larger than the mark: the nearest mark answers.
- **VIS-8.5.** Touch: one touch shows it and it stays; a touch outside closes it.
- **VIS-8.6.** Keyboard: the arrows move between marks and the window follows; Enter opens the actions.
- **VIS-8.7.** Fixed, it offers the actions of the mark: filter, exclude, drill, receipt (TBL-10, 10.9).
- **VIS-8.8.** It shows only values that came from the query service or the calculations of PRI-2.

## VIS-9 The chart adapts to its size

- **VIS-9.1.** A chart adapts to the size of its own panel (10.2). Parts leave in this order: value labels,
  legend, axis titles, tick labels, axes. The smallest form keeps only the shape.
- **VIS-9.2.** Too many categories for the space: the main ones and "and N more" (CHT-4.2), or the chart
  scrolls.
  Marks are never squeezed below their minimum.
- **VIS-9.3.** Very many points: the line is reduced to what the pixels can show, keeping every maximum and
  minimum. The reduction is of drawing only; values and exports are complete.
- **VIS-9.4.** Up to a set number of marks the chart is drawn as vector; above it, on a canvas. The look is
  the same in both. Print uses vector or a high-resolution image.

## VIS-10 Looking closer

- **VIS-10.1.** Dragging along a time axis selects a range and offers two actions: look closer (only this
  chart) or filter (10.9). On touch, two fingers do the same.
- **VIS-10.2.** Looking closer changes no data and no other panel. The chart says it is not showing the whole
  range, and one action returns to it.

## VIS-11 Reference values

- **VIS-11.1.** A target, an average or a limit drawn on a chart is the result of a query or a constant the
  author typed, and is labeled as one or the other. Ceyx does not compute them (PRI-2).

## VIS-12 Motion

Motion has one purpose: that the eye follows what changed. Times and curves are those of 10.1.

| Change | Motion |
|---|---|
| First load | Marks grow from the base, all together. |
| Data changes (filter, selection) | Each mark moves from its old value to the new; axes adjust at the same time. |
| Order changes | Marks slide to their new place. |
| A member enters or leaves | It fades in or out; the others make room. |
| Drill | The mark the person chose opens into its parts (chapter "Pivot and drill"). |
| Type of chart changes (editor) | Cross-fade. |

Rules:

- **VIS-12.1.** A mark is the same member before and after: motion never swaps identities.
- **VIS-12.2.** Numbers never show invented intermediate values: labels, ticks and the detail window change
   to the new value at once (as in 10.3).
- **VIS-12.3.** A new change during a motion starts from where the marks are; motions do not queue.
- **VIS-12.4.** The chart answers to pointer, touch and keyboard during a motion.
- **VIS-12.5.** 60 frames per second (4.1). Above a set number of marks the motion becomes a cross-fade;
   Ceyx never animates at the cost of dropped frames.
- **VIS-12.6.** No decorative motion: nothing bounces, spins, loops or draws itself slowly.
- **VIS-12.7.** With "reduce motion" there is no movement: the change is immediate, with a fade of opacity.
- **VIS-12.8.** Motion never delays reading: a person can read the new values from the first frame.
- **VIS-12.9.** All marks of a change move together; there is no cascade from one mark to the next.
- **VIS-12.10.** Color does not animate: a mark never passes through the color of another member.

## VIS-13 Each rule is a test

- **VIS-13.1.** Every rule of this section that can be measured has a test: the drawing of each type of chart
  in each state is compared with an approved image, in light, dark and high contrast, in the four sizes; motion
  is measured in frames per second on the reference dashboards of 4.1.
- **VIS-13.2.** The same data, size and theme give the same drawing, pixel for pixel, so the comparison is
  exact.
- **VIS-13.3.** An accessibility check (9.4) runs on every type of chart.

## VIS-14 For everyone

- **VIS-14.1.** Identity never depends on color alone: a name or a legend is always present; textures are
  available for print in black and white and for high-contrast modes.
- **VIS-14.2.** The palettes of light and dark are separate and each is validated (10.1).
- **VIS-14.3.** Every chart has a sentence that summarizes it for a screen reader, and "show as table" (10.5).
- **VIS-14.4.** Marks are reachable by keyboard, with a visible focus ring (10.1).

## VIS-15 Never drawn

Bars that do not start at zero; 3D, shadows or gradients on marks; a rainbow for a quantity; a
value on every point by default; a ninth color; labels at an angle.

## Reference mockup

Reference mockup, reviewed by the maintainer: https://claude.ai/artifact/MBMRgwEuAje7TkSNYW4M9p
