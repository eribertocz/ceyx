# 10.6 Quality of charts and of motion

These rules hold for every chart, whatever its type. The catalog of types and the rules of each
type are in chapter 14 (CHT); the colors, sizes, times and curves named here are values of the
design system (10.1). The review link at the end of the file is never authority: the authority
is the approved reference image (CHT-1.7).

## VIS-1 Parts

- **VIS-1.1.** The title and the description live in the header of the panel (DSH-5.1), never
  inside the plot.
- **VIS-1.2.** The plot has: marks, axes, grid, legend or direct labels, value labels, reference
  values, notes of the author. Each part is optional and has an automatic default.
- **VIS-1.3.** A person who gives only the intent of a chart gets these defaults (PRI-24); the
  same intent always gives the same chart.

## VIS-2 Axes and grid

- **VIS-2.1.** The axis of a bar or of an area starts at zero, always. A line may use a range
  that does not start at zero.
- **VIS-2.2.** Four to six ticks, on round numbers. The unit is said once (in the subtitle or
  the axis title), not on every tick. Numbers are shortened as DSG-4.5 says.
- **VIS-2.3.** A time axis writes each level once: the month on every tick, the year only where
  it changes. The labels of periods follow DSG-4.5.
- **VIS-2.4.** Labels are never drawn at an angle. Long names: two lines, then fewer labels, then
  cut, with the full name given as DSG-6.1 says. For names that would be cut the default is
  horizontal bars.
- **VIS-2.5.** Grid: horizontal lines only, 1 px, in the grid value of DSG-2.3; no frame around
  the plot.
- **VIS-2.6.** One scale per chart by default. A second scale is allowed only in the combined
  chart (bars and a line): each axis is titled, each series says which axis it uses, and the
  check proposes two aligned panels (a quality rule of CON-36.1).
- **VIS-2.7.** A logarithmic scale is a choice of the author and is labeled as such.
- **VIS-2.8.** Time is continuous: a period without data keeps its place on the axis. The
  periods of the axis come from Accipiter (CHT-4.5); the browser never derives a period. Dates
  use the time zone of the session (DSH-7.1).
- **VIS-2.9.** With negative values the zero line is 2 px, against 1 px for the grid, and bars
  grow from it in both directions.
- **VIS-2.10.** Small multiples of one chart share one scale by default. The author may link the
  scale of several panels of a tab (`interactions.linked_scales`, CON-2.3), so that they compare
  honestly, or free each one; a panel with its own scale beside linked ones says so.
- **VIS-2.11.** When data changes the axis adjusts with it. In the Highlight and Compare modes
  (SEL-3.3) the axis stays fixed, so the person compares against the same ruler.
- **VIS-2.12.** An extreme value is never cut in silence. The author may cut the axis; the cut
  mark and the true value are then shown on the bar.

## VIS-3 Order

- **VIS-3.1.** Categories are ordered by value, largest first, unless the field has an order of
  its own (time, or an order the model declares). "No value" goes last; so do the count of the
  rest ("and N more", CHT-4.2) and "Other", which exists only when the model gives that
  remainder (RDM-5.7).
- **VIS-3.2.** The person can change the order from the chart. A change of order always asks
  Accipiter again, with the new order and the same limit; the browser never reorders the marks
  it holds. Under a limit the panel says what it now shows ("lowest 12 of 300"). Order by name
  is Menura's order of text, by Unicode code point (Menura QRY-4.5): the same for every reader,
  and not the order of a language. Ties are broken as CHT-4.6 says. A stacked or grouped chart
  is ordered by the whole, which is its own query, or by one series the person names. The change
  is a step of undo and travels in the address (`panels`, CON-8.2).

## VIS-4 Color

- **VIS-4.1.** Color follows the member, never its position: the same member has the same color
  in every panel of the dashboard and under any filter or order, as DSG-3.7 assigns it.
- **VIS-4.2.** Eight categorical colors (DSG-3.1), in fixed order. A ninth series is never given
  a new color and no color is used twice: the chart shows the main ones and says how many more
  there are (CHT-4.2), or becomes small multiples. A field with more than eight members across
  the dashboard gets no color by member (DSG-3.7): one color with direct labels, or small
  multiples. An "Other" mark exists only when the model gives that remainder (RDM-5.7).
- **VIS-4.3.** A quantity uses one hue from light to dark; a quantity with a middle point uses
  two hues and a neutral middle (DSG-3.4). A scale used behind text follows DSG-3.9.
- **VIS-4.4.** The colors of states (good, warning, bad) are reserved and always come with a
  word or an icon. A chart that uses them uses no categorical color, and the highlight color is
  not a categorical color (DSG-3.8).
- **VIS-4.5.** Text is never in the color of a series: names and values use the text colors.
- **VIS-4.6.** The author may fix the color of a member for the whole dashboard, for example a
  brand (EDT-16, `look`, CON-2.3).
- **VIS-4.7.** Fills are flat. No gradients, shadows or 3D on marks. The one exception is the fill that fades
  under the line of a KPI card's trend, which tells no amount (KPI-2.3).
- **VIS-4.8.** Every mark has at least 3:1 against its surface, by its fill or by the outline of
  DSG-3.6; lines and points use the darker step DSG-3.6 names.

## VIS-5 Marks

The sizes are tokens of DSG-5.10; the values in px are given for reading.

- **VIS-5.1.** Bars: rounded 4 px (`radius.mark`) at the data end, square at the base; 2 px
  (`space.2`) between neighbors; a maximum thickness of 48 px (`mark.bar.max`), so that two or
  three bars do not become blocks; a minimum of 4 px (`mark.bar.min`).
- **VIS-5.2.** Lines: 2 px. A marker is drawn on every point only when the series has 12 points
  or fewer; otherwise only on the point under the pointer or the focus, and on a point with no
  neighbors.
- **VIS-5.3.** Areas: a 2 px line on top and a fill in the area step of the same hue (DSG-3.6).
- **VIS-5.4.** Stacked parts and overlapping marks are separated by 2 px of the surface color.
- **VIS-5.5.** A missing value is a gap, never a zero. A period in progress (CHT-4.4) is drawn
  dashed or hatched, and these two looks mean nothing else (VIS-14.7).
- **VIS-5.6.** One single point is drawn as a point with its value, not as a line.

## VIS-6 States of a mark

- **VIS-6.1.** Every chart uses the same five states, with the values of DSG-3.8 and DSG-6.2, so
  a person learns them once:

| State | When | Look |
|---|---|---|
| Rest | No other state holds | The color of its member or series |
| Pointer over | The pointer is in the area of the mark (VIS-8.4) | The mark takes the emphasis outline of DSG-3.8; the others stay as they are |
| Selected | The mark is in a selection (SEL-5.1) | Its color with the selection outline of DSG-3.8; the marks not selected are dimmed |
| Dimmed | Another mark is selected, or its series is not the one pointed at in the legend | The `mark-dimmed` value (DSG-6.2): at least 3:1, still readable and still reachable |
| Keyboard focus | The mark has the focus (VIS-14.5) | The focus ring of DSG-5.5 |

- **VIS-6.2.** Pointing at a name in the legend, or giving it the focus, emphasizes its series
  and dims the others.
- **VIS-6.3.** A color never changes to show a state: color is identity; states use outline and
  dimming.

## VIS-7 Names and values

- **VIS-7.1.** One series: no legend. Up to four series: the name beside the mark (the end of
  the line), with no legend when the names do not collide. More: a legend on top, in the order
  of the marks.
- **VIS-7.2.** Value labels are selective: by default the last, the maximum and the minimum.
  "All" is a choice of the author; labels that collide are dropped, never overlapped.
- **VIS-7.3.** Who decides the format of a number or a date is fixed by DSG-4.5 and by no other
  rule. The same metric has the same format in every panel. Figures use tabular digits
  (DSG-4.3).
- **VIS-7.4.** Within one chart all value labels use the same number of decimals. The detail
  window always gives the exact value (PRI-3).
- **VIS-7.5.** Numbers and dates are written as DSG-4.5 says; the minus sign as DSG-4.6.
- **VIS-7.6.** No text in a chart is smaller than 0.75 rem (12 px at the default size, DSG-4.7).
- **VIS-7.7.** A note of the author (`notes`, CON-3) is tied to a point of the data (a date, a
  member), not to a place on the screen: it follows its point through filters and sizes. When
  its point is filtered out the note leaves with it, and the panel says how many notes are not
  in view.

## VIS-8 Detail window (pointer, touch, keyboard)

- **VIS-8.1.** One design for every chart: a heading (the category or the date), then one row
  per series with its mark, its name and its exact value.
- **VIS-8.2.** On lines and areas a vertical guide shows all the series at that point.
- **VIS-8.3.** It appears without delay, beside the mark, never over it, and never leaves the
  screen. It behaves as DSG-6.1 says: it shows on focus too, can be pointed at, and closes with
  Escape.
- **VIS-8.4.** The area that reacts is larger than the mark: the nearest mark within 24 px of
  the pointer answers.
- **VIS-8.5.** Touch: one touch shows it and it stays; a touch outside closes it.
- **VIS-8.6.** Keyboard: the keys of VIS-14.5 move between marks and the window follows; Enter
  opens the actions of the mark (NAV-10.1).
- **VIS-8.7.** Fixed, it offers the actions of the mark: filter, exclude, drill, receipt
  (SEL-1.2, TBL-10.2, DSH-8.6).
- **VIS-8.8.** It shows only values that came from Accipiter or the calculations of PRI-2.

## VIS-9 The chart adapts to its size

- **VIS-9.1.** A chart adapts to the size of its own panel, by the size classes of LAY-1.12.
  Parts leave in this order: value labels, axis titles, tick labels, axes. With two or more
  series the legend or the direct labels never leave: a chart too small for them becomes small
  multiples, one per series, or shows only its title and the action "show as table". Only a
  chart of one series reduces to its shape alone.
- **VIS-9.2.** Too many categories for the space: the main ones and "and N more", which opens
  the table view (CHT-4.2). Scrolling inside the panel is only what CHT-4.2 allows. Marks are
  never squeezed below their minimum (VIS-5.1).
- **VIS-9.3.** More points than pixels: the line is reduced to what the pixels can show, keeping
  every maximum and minimum. The reduction is of drawing only, done off the main thread
  (PRF-3); values and exports are complete.
- **VIS-9.4.** A chart is drawn as vector up to the number of marks PRF-3 fixes, and on a canvas
  above it. The look is the same in both. Print follows LAY-2.4.

## VIS-10 Looking closer

- **VIS-10.1.** Dragging along a time axis selects a range and offers two actions: look closer
  (only this chart) or filter (SEL-1.9). The same range can be given without dragging: by
  activating a first and a last mark, or by typing "From… To…" (DSG-5.9); touch uses these too.
- **VIS-10.2.** Looking closer changes no data and no other panel, and asks nothing. The chart
  says it is not showing the whole range, and one action returns to it. The range is kept in
  the view state (`panels`, CON-8.2).

## VIS-11 Reference values

- **VIS-11.1.** A reference value drawn on a chart (a target, a limit) is one of three things,
  and is labeled as what it is: (a) a metric asked without the "by" field of the chart, drawn as
  one line; (b) a metric asked with it, drawn as a mark per category; (c) a constant the author
  typed. Ceyx computes none (PRI-2): "the average of the categories shown" is not offered, and
  the editor says the model must provide it.
- **VIS-11.2.** A constant keeps the unit of the metric it was typed against (`reference_values`,
  CON-3). When the unit of that metric in the catalog differs, the constant is not drawn and the
  panel says "reference in another unit" (KPI-1.5).

## VIS-12 Motion

Motion has one purpose: that the eye follows what changed.

- **VIS-12.1.** A mark is the same member before and after: motion never swaps identities.
- **VIS-12.2.** Numbers never show invented intermediate values: labels, ticks and the detail
  window change to the new value at once (KPI-1.9).
- **VIS-12.3.** A new change during a motion starts from where the marks are; motions do not
  queue.
- **VIS-12.4.** The chart answers to pointer, touch and keyboard during a motion.
- **VIS-12.5.** Motion holds the frame rate of PRF-1. Above the number of moving marks PRF-3
  fixes, per chart and per screen, the motion becomes a cross-fade; Ceyx never animates at the
  cost of dropped frames.
- **VIS-12.6.** No decorative motion: nothing bounces, spins, loops or draws itself over time.
- **VIS-12.7.** With reduced motion (DSG-7.3) no position, size or shape is animated: the change
  is immediate, with the cross-fade DSG-7.3 allows.
- **VIS-12.8.** Motion never delays reading: a person can read the new values from the first
  frame.
- **VIS-12.9.** All marks of a change move together; there is no cascade from one mark to the
  next.
- **VIS-12.10.** Color does not animate: a mark never passes through the color of another member.
- **VIS-12.11.** Each change has exactly this motion, with the durations of DSG-7.1 and the
  curves of DSG-5.10:

| Change | Motion |
|---|---|
| First load | Marks grow from the base, all together. |
| Data changes (filter, selection) | Each mark moves from its old value to the new; axes adjust at the same time. |
| Order changes | Marks slide to their new place. |
| A member enters or leaves | It fades in or out; the others make room. |
| Drill | The mark the person chose opens into its parts (TBL-9.5). |
| Type of chart changes (editor, exploration) | Cross-fade. |

## VIS-13 Each rule is a test

- **VIS-13.1.** Every rule of this chapter that can be measured has a test. The drawing of each
  type of chart in each state of VIS-6.1 and DSH-6.11 is compared with its approved image
  (CHT-1.7), in the themes and languages of TST-2.3 and in the four size classes of LAY-1.12.
  Motion is measured as PRF-7 says, on the reference dashboards of PRF-2.
- **VIS-13.2.** The same data, size, theme, language and pinned browser give the same drawing.
  The comparison is exact: it fails when one pixel differs. There is no tolerance.
- **VIS-13.3.** The accessibility checks of TST-2.4 run on every type of chart (9.5).

## VIS-14 For everyone

- **VIS-14.1.** Identity never depends on color alone: a name or a legend is always present
  (VIS-9.1), and the patterns of VIS-14.7 are available.
- **VIS-14.2.** Every theme has its own palette (light, dark and the high contrast of DSG-1.6)
  and each is validated (DSG-3.5).
- **VIS-14.3.** The accessible name of a chart is its title. Its description is, in this order:
  the author's `description` (CON-3), in the language of the dashboard (NAV-6.7); then one
  sentence in the language of the interface, made by a fixed template of the text catalog
  (ENG-3.17) from: the type, the metrics, the "by" field, the number of marks, the first and the
  last date, the first and the last value of a time series, and the largest and the smallest
  value shown. Each value is read from a mark on screen: no new figure (PRI-2). The sentence
  never states a trend, a cause or an average. In English: "<Type> of <metric> by <field>, <n>
  <members>. Largest: <member>, <value>. Smallest: <member>, <value>." and, for a time series,
  "<Type> of <metric> from <first date> to <last date>. First: <value>. Last: <value>. Largest:
  <date>, <value>. Smallest: <date>, <value>." "Show as table" is the next control that takes
  the focus.
- **VIS-14.4.** Marks are reachable by keyboard as VIS-14.5 says, with the focus ring of
  DSG-5.5.
- **VIS-14.5.** Keyboard model. A chart is one tab stop (`role="application"`), named by its
  title and described by VIS-14.3. Inside it: Left and Right move along the "by" field; Up and
  Down between series; Home and End go to the first and the last mark; Page Up and Page Down
  move by 10 % of the marks; Space selects (SEL-5.2); Enter opens the actions of the mark, and so
  does Shift+F10 (NAV-10.1); Alt+Down drills down and Alt+Up drills up (TBL-10.2); Escape closes
  the innermost open layer and, when none is open, leaves the marks for the panel (NAV-10.2).
  Each move announces once "member, series, value, position n of N".
- **VIS-14.6.** When marks are drawn on a canvas, a parallel layer of elements that take the
  focus carries the focus, the name and the ring of DSG-5.5 for each mark. Above 5 000 marks the
  keyboard reaches the values through the table view only, and the chart says so.
- **VIS-14.7.** Patterns. Eight fill patterns and eight line forms (dash and marker shape) are
  tokens, in the fixed order of the colors, and follow the member as color does. None is
  diagonal hatching or a plain dash, which mean only "in progress" (VIS-5.5). They are on under
  forced colors (DSG-1.7), in high contrast (DSG-1.6) and when the person chooses "patterns" in
  Preferences (CON-19) or in the print dialog (LAY-2); the legend shows them. They enter the
  tokens document as the tokens `pattern.1` to `pattern.8` and `dash.1` to `dash.8` of the group
  `pattern` (CON-23.4), with the values this rule gives them.

## VIS-15 Never drawn

Bars that do not start at zero; 3D, shadows or gradients on marks; a rainbow for a quantity; a
value on every point by default; a ninth color; labels at an angle.

## Errors

This chapter defines no error code. A chart that cannot be drawn as asked falls back as CHT-3.3
and CHT-6 say, and a failed query is the "Error" state of DSH-6.11.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A reader orders ascending a bar chart that shows 12 of 300 | One new query with the new order and limit 12; "lowest 12 of 300" | VIS-3.2 |
| 2 | Order by name with "Ávila", "Zamora", "avila" | Accipiter's order by code point: "Zamora", "avila", "Ávila"; the same in Spanish and English | VIS-3.2 |
| 3 | A field with 11 members over two panels of one dashboard | No color by member: one color with direct labels, or small multiples | VIS-4.2 |
| 4 | A line of 12 points; a line of 13 points | Markers on every point; markers only on the point pointed at | VIS-5.2 |
| 5 | A two-series chart in the smallest size class | Small multiples or title with "show as table"; never marks without names | VIS-9.1 |
| 6 | A one-series chart in the smallest size class | Shape only | VIS-9.1 |
| 7 | A chart with one mark more than the vector number of PRF-3 | Drawn on a canvas; image equal to the vector look; focus layer present | VIS-9.4, VIS-14.6 |
| 8 | A range given by activating two marks, without dragging | Same offer as the drag: look closer or filter | VIS-10.1 |
| 9 | An author asks for "average of the bars" as a reference | Not offered; the editor says the model must provide it | VIS-11.1 |
| 10 | A constant typed against a metric in EUR; the catalog now says USD | Not drawn; "reference in another unit" | VIS-11.2 |
| 11 | Reduced motion and a filter change | No mark changes position over time; at most the cross-fade of DSG-7.3 | VIS-12.7 |
| 12 | The same case drawn twice in the pinned browser | Zero pixels differ; a change of one pixel fails | VIS-13.2 |
| 13 | A bar chart of Sales by Region, 5 regions, with an author description | Name: the title. Description: the author's text, then "Bar chart of Sales by Region, 5 regions. Largest: North, 1 204. Smallest: Islands, 87." | VIS-14.3 |
| 14 | Keys Right, Up, End, Page Down, Enter, Alt+Down, Escape inside a chart | Each does what VIS-14.5 says; each move announced once | VIS-14.5 |
| 15 | A scatter chart of 6 000 points with the keyboard | The chart says values are reached through the table view; the table view has them all | VIS-14.6 |
| 16 | Forced colors with a chart of 3 series, one period in progress | Three patterns from the tokens, shown in the legend; only the period in progress is hatched | VIS-14.7 |
| 17 | Pointer over a mark | Emphasis outline on it; the other marks unchanged; no color changes | VIS-6.1, VIS-6.3 |

Review link (never authority): https://claude.ai/artifact/MBMRgwEuAje7TkSNYW4M9p
