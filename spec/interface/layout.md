# 10.2 Layout of a dashboard: sizes of every panel, and print

How panels are placed and sized on a tab, on every screen and on paper. Applies to every panel:
charts, KPI cards, tables, pivot tables, maps, texts, images, buttons, filter controls and
containers.

## LAY-1 Rules

- **LAY-1.1.** **Grid:** 24 columns on a computer; rows of 16 px; 8 px between panels (`grid.row`,
  `grid.gap`, DSG-5.10). Panels snap to the grid and never overlap, so the reading order is the
  same on screen, on paper, with the keyboard and for a screen reader. Reading order is by first
  row, then by first column, of the 24-column placement; the panels of a container follow the
  same order inside it, at the place of the container.
- **LAY-1.2.** **Dashboard width,** chosen by the author (`look.width`, CON-2.12): `full`, or
  `centered` with a maximum between 960 and 2 560 px (when the author gives none: 1 440 px).
- **LAY-1.3.** **Height of a panel,** one of three modes: `fixed` (the rows the author gave);
  `automatic` (it grows with its content up to `maximum_rows`, 40 rows when the author gives
  none, then scrolls inside); `fill` (it takes the height left between its first row and the
  bottom of the viewport, never under the minimum of its type, LAY-1.12).
- **LAY-1.4.** **A panel adapts to its own size, not to the screen's.** Each panel type states what
  it shows in each size class of LAY-1.12 (charts: VIS-9.1; KPI card: KPI-1.12; pivot table:
  TBL-8). The editor never sizes a panel under the minimum of its type.
- **LAY-1.5.** **Arrangement by width** (the widths of DSG-5.6): 24 columns at 1 024 px or more; 12
  columns from 640 to 1 023 px; one column under 640 px. The rearrangement is automatic and
  deterministic. In 12 columns the panels are taken in reading order, each with its columns (at
  most 12) and its rows, placed left to right and wrapped to a new line when the next does not
  fit; a line is as high as its tallest panel. In one column every panel takes the full width,
  in reading order, with its rows. The author MAY change the order for 12 columns and for one
  column and return to automatic (`screens`, CON-2.5). Zoom changes the width in CSS px, so it
  rearranges the same way; nothing is cut (LAY-1.11).
- **LAY-1.6.** **Containers** with their own inner grid of 24 columns, each a panel type
  (CHT-1.1): `container_group` (a frame around panels, with an optional title), `container_tabs`
  (inner tabs), `container_accordion` and `container_section` (a title and the panels under it;
  CON-3.15). A container holds panels, never another
  container of the same kind, and at most two levels of containers. The sections of a tab are
  the outline of the "one long page" layout (NAV-3.24).
- **LAY-1.7.** **Author tools:** alignment guides, match sizes, distribute space, multiple
  selection, compact gaps; move and resize with the keyboard and with buttons, without dragging
  (WCAG 2.5.7; DSG-5.9; the keys are EDT-7.12).
- **LAY-1.8.** **Reader:** any panel opens full screen. Nothing shifts while loading: the skeleton
  has the panel's exact size. A panel outside the view does not query until it is within one
  viewport height of the visible area (DSH-6.7). A panel farther than PRF-3.14 allows is
  unmounted and keeps its size; the live maps on one page are bounded by PRF-3.13.
- **LAY-1.9.** **Fit to screen** (`fit_to_screen`, CON-2.14): the rows of the tab are scaled so
  that its last used row ends at the bottom of the viewport, without scrolling (wall screens).
  When a row would be under 8 px, the tab is not fitted: it scrolls. The check warns
  (`CYX_CHECK_FIT_TOO_TALL`) when that happens in a viewport 1 080 px high. Fit to screen is not
  applied in one column or in print.
- **LAY-1.10.** Everything above is part of the dashboard definition (parity, PRI-24).
- **LAY-1.11.** **Reflow and the meaning of "phone".** At any zoom up to 400 % (a viewport of
  320 × 256 CSS px) every screen, the editor included, keeps all its content and functions with
  scrolling in one direction only; the pivot table, a table, a map and the plot of a chart may
  scroll in two. Sticky areas (DSH-1) stop being sticky when together they would take more than
  30 % of the height of the viewport. The kind of screen is decided by the device, not by the
  width alone: `phone` is a primary pointer that is coarse (`pointer: coarse`) and a width under
  640 px; `tablet` is a coarse primary pointer and a width from 640 to 1 023 px; everything
  else is `computer`, however narrow or zoomed its window. "Not available on a phone" (EDT),
  "hide on a phone" (`screens.phone.hidden`), the test `screen_is` (CON-2.7) and the bounds "on
  a phone" of PRF-3 and MAP-6 use this kind. The number of columns uses only the width
  (LAY-1.5): a computer at 400 % shows one column with every panel and every function.
- **LAY-1.12.** **Size classes and sizes per type.** The size class of a panel comes from its own
  box in CSS px, header included: the highest class whose width and height it reaches.

| Size class | Width at least | Height at least |
|---|---|---|
| `large` | 640 px | 320 px |
| `medium` | 400 px | 240 px |
| `small` | 240 px | 144 px |
| `very_small` | below `small` in width or in height | |

  The minimum and the suggested size of each panel type, as columns × rows of the 24-column
  grid, are these. The editor stops a resize at the minimum and adds a panel at its suggested
  size (CON-5.4); a placement under the minimum that arrives in a document or an edit is a
  warning of the check (`CYX_CHECK_PANEL_TOO_SMALL`) and is drawn in the class its box gives.
  Capabilities publish both tables (CON-12).

| Panel type | Minimum | Suggested |
|---|---|---|
| `kpi` | 3 × 5 | 4 × 7 |
| `bar`, `line`, `area` | 3 × 5 | 12 × 20 |
| `pie` | 4 × 10 | 8 × 20 |
| `bullet` | 6 × 4 | 12 × 6 |
| `combined`, `scatter`, `waterfall`, `slope`, `rank_over_time`, `heatmap`, `treemap`, `funnel`, `flow`, `radar` | 6 × 12 | 12 × 20 |
| `calendar` | 8 × 10 | 24 × 14 |
| `table` | 6 × 8 | 12 × 24 |
| `pivot` | 8 × 12 | 24 × 30 |
| `map` | 6 × 12 | 12 × 24 |
| `text`, `image` | 2 × 2 | 8 × 6 |
| `button` | 2 × 2 | 3 × 3 |
| `controls`, `placeholder` | 3 × 3 | 6 × 4 |
| `container_group`, `container_tabs`, `container_accordion`, `container_section` | 6 × 6 | 24 × 24 |

## LAY-2 Print

Print is the browser's own print and its "Save as PDF" (4.1); Ceyx makes no file of its own
(EXP-2.6).

- **LAY-2.1.** Theme. Print uses the light theme, or high-contrast light when the person uses
  high contrast (DSG-1.6); never a dark background. Under forced colors the browser decides.
  Patterns (VIS-14.7) are on when the person uses them or chooses them in the print dialog of
  LAY-2.6.
- **LAY-2.2.** Page. Size and margins are the browser's. The arrangement is the 12-column one in
  portrait and the 24-column one in landscape (LAY-1.5), and the size class of each panel is
  taken from its printed size (LAY-1.12; 1 px = 0.75 pt). No text is under 9 pt.
- **LAY-2.3.** Nothing is cut in silence. A panel that scrolls inside prints at its full height.
  An accordion and inner tabs print open, one part after another, each under its name. A table
  or a pivot table prints whole when it has at most 5 000 rows [Default]; above that it prints
  its header rows, its totals and the line "N rows: not printed. Export the table to have all
  of it", never a first part (PRI-1). A chart that scrolls on screen prints its N marks and "and
  M more" (CHT-4.2). A panel in a state other than Ready prints the text of its state (DSH-6).
- **LAY-2.4.** Charts print as vector graphics, or as images of at least 300 dots per inch at
  their printed size; maps as images of that resolution, with the credit of the base map
  (MAP-3.3). A link prints its text and its address.
- **LAY-2.5.** The print styles are image-tested on A4 and on Letter, portrait and landscape, with
  the reference dashboards of PRF-2 (TST-2).
- **LAY-2.6.** Start. "Print" is an action of the dashboard menu and of the command palette. It
  opens the print dialog of Ceyx: "this tab" (the default) or "all tabs", and "patterns". A
  panel shown full screen prints alone. Then LAY-2.7 runs and Ceyx calls the browser's print.
  When the person uses the browser's print directly, every panel without a result prints its
  title and "Not loaded. Use Print in the dashboard menu"; never a skeleton or a blank.
- **LAY-2.7.** Loading first. Before the browser's print opens, Ceyx asks for every panel of what
  is printed that has no result in this opening, panels never brought into view and unmounted
  ones (LAY-1.8) included, in the same session (PRI-10) and through the same queue as any other
  request (CON-9). It shows "n of N panels" and can be cancelled. Above 60 panels [Default] the
  print is refused before anything is asked (`CYX_LAY_PRINT_TOO_LARGE`): Ceyx says the count
  and the limit and offers one tab at a time.
- **LAY-2.8.** What is printed is the view on screen: the same filters, choices, selections,
  drill, table views and opened nodes (`ceyx.view_state`, CON-8). Not printed: the app frame,
  the navigation, menus, buttons, filter controls, the × of chips, tooltips, notices, scroll
  bars and focus rings. Nothing moves; fit to screen (LAY-1.9) is not applied.
- **LAY-2.9.** Page breaks. A chart, a KPI card, a map, a text or an image is never cut between
  two pages; one taller than a page is scaled down to one page, keeping its proportions and
  LAY-2.2. A table breaks only between rows and repeats its header rows on every page
  (TBL-7.4). With "all tabs", each tab starts a new page, in tree order (NAV-3.1); detail tabs
  are not printed unless one is the open tab. A section title stays on the page of its first
  panel.
- **LAY-2.10.** Header. Each printed tab starts with: the company logo when one is installed; the
  title of the dashboard and the path of the tab (NAV-3.7); the filters, selections and drill in
  force, as one text (DSH-1.6); "Data as of" with "today", the time zone and the marks of past
  or stale data, as the header of the screen shows them (DSH-7).
- **LAY-2.11.** Footer and receipts. The foot of each panel shows its "data as of" and its
  receipt identifier (RCT-4.6). The print ends with the list "Receipts": per panel its title,
  receipt identifier and state of the signature; and the address "these exact figures" of the
  view (CON-8.14). Print carries the same receipts as the screen; no figure is printed without
  one (PRI-4).
- **LAY-2.12.** A public view prints under the same rules, with what the public may see of a
  receipt (CON-18).

## Errors

| Code | When | Class | Message | Rule |
|---|---|---|---|---|
| `CYX_LAY_PRINT_TOO_LARGE` | What is to be printed has more panels than the limit of LAY-2.7 | `limit` | Too many panels to print at once. Print one tab at a time. | LAY-2.7 |

The findings of the check that enforce this chapter (`CYX_CHECK_PANEL_TOO_SMALL`, LAY-1.12;
`CYX_CHECK_FIT_TOO_TALL`, LAY-1.9) are defined with the other quality rules (CON-36.1).

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Two placements that overlap | Rejected by the contract (`CYX_CON_PLACEMENT_OVERLAP`) | LAY-1.1 |
| 2 | `centered` with maximum 800 | Rejected: under 960 | LAY-1.2 |
| 3 | `automatic` table of 500 rows, no `maximum_rows` | Grows to 40 rows, then scrolls inside | LAY-1.3 |
| 4 | Tab with panels of 8, 8, 8 and 16 columns, viewport 800 px wide | Line 1: 8; line 2: 8; line 3: 8; line 4: 12 (the 16 cut to 12); reading order kept | LAY-1.5 |
| 5 | The same at 500 px | One column, four panels in reading order | LAY-1.5 |
| 6 | Computer, zoom 400 % (320 × 256 CSS px), a dashboard and the editor | One column; every panel and every function present; no two-way scroll outside tables, maps and plots; the editor edits | LAY-1.11 |
| 7 | Panel hidden on a phone; computer window 500 px wide; then a phone | Shown on the computer; hidden on the phone | LAY-1.11 |
| 8 | Sticky header and filter bar of 100 px in a viewport 256 px high | Not sticky | LAY-1.11 |
| 9 | A `bar` panel of 620 × 330 px, 400 × 240 px, 239 × 300 px | `medium`, `medium`, `very_small` | LAY-1.12 |
| 10 | Resize a `pivot` in the editor toward 6 × 10; import a document with a `pivot` of 6 × 10 | The resize stops at 8 × 12; the check warns `CYX_CHECK_PANEL_TOO_SMALL` | LAY-1.12 |
| 11 | A panel two viewport heights below the view; then scrolled to half a viewport below | No query; then one query, after 150 ms | LAY-1.8, DSH-6.7 |
| 12 | Fit to screen, viewport 1 080 px high: a tab of 60 used rows; a tab of 300 rows | Fitted, last row at the bottom, no scroll; not fitted, scrolls, and the check warns `CYX_CHECK_FIT_TOO_TALL` | LAY-1.9 |
| 13 | Print of a tab, person in the dark theme; in high-contrast dark | Light; high-contrast light | LAY-2.1 |
| 14 | Print, portrait and landscape | 12-column and 24-column arrangements; no text under 9 pt | LAY-2.2 |
| 15 | Print of a table of 4 000 rows; of 2 000 000 rows | Whole, headers on every page, no row cut; headers, totals and "2 000 000 rows: not printed…" | LAY-2.3, LAY-2.9 |
| 16 | Print of a tab with an accordion of three parts, two closed | Three parts printed, each named | LAY-2.3 |
| 17 | Print "all tabs" of a dashboard of 4 tabs and 30 panels, 12 never in view | "n of 30 panels" shown; all 30 printed with results; each tab on a new page | LAY-2.7, LAY-2.9 |
| 18 | Print "all tabs" of a dashboard of 75 panels | `CYX_LAY_PRINT_TOO_LARGE` before any query; one tab at a time offered | LAY-2.7 |
| 19 | Browser's own print with two panels not loaded | Both print their title and "Not loaded…" | LAY-2.6 |
| 20 | Printed tab with two filters and a selection | Header with title, path, the three as text and "Data as of"; no menus or buttons | LAY-2.8, LAY-2.10 |
| 21 | Printed tab of three panels | Each foot has "data as of" and receipt identifier; closing list of three receipts and the address | LAY-2.11 |
| 22 | A chart at a page end | Moved whole to the next page | LAY-2.9 |
| 23 | A panel in error and one waiting for a filter, printed | Each prints its state text | LAY-2.3 |

## To verify

- The bounds of LAY-1.12 against the reference images of each chart type in the four size
  classes (CHT-1.7), before 0.5.0.
- The print limits of LAY-2.3 and LAY-2.7 by measurement on the reference computer (PRF-2),
  before 0.6.0.
