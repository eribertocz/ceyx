# 10.2 Layout of a dashboard: sizes of every panel
Applies to every panel: charts, KPI cards, tables, pivot tables, maps, texts, filters, containers.

## LAY-1 Rules

- **LAY-1.1.** **Grid:** 24 columns on a computer; rows of 16 px. Panels snap to the grid and never overlap,
  so the reading order is the same on screen, on paper, with the keyboard and for a screen reader.
- **LAY-1.2.** **Dashboard width,** chosen by the author: full, or centered with a maximum.
- **LAY-1.3.** **Height of a panel,** one of three modes: fixed (the rows the author gave); automatic (grows
  with its content up to a maximum, then scrolls inside); fill (takes the free height of the
  screen).
- **LAY-1.4.** **A panel adapts to its own size, not to the screen's.** Each panel type defines what it shows
  at each size class (large, medium, small, very small): a chart moves its legend below, then
  uses direct labels, then becomes a sparkline with its main figure. Each type has a minimum size
  and a suggested size.
- **LAY-1.5.** **Screens:** 24 columns on a computer, 12 on a tablet, one stacked column on a phone. The
  rearrangement is automatic and deterministic (reading order). The author MAY change the order
  per screen, hide a panel on a phone, and return to automatic. At 200 % zoom the dashboard
  rearranges into fewer columns; nothing is cut.
- **LAY-1.6.** **Containers** with their own inner grid: group, inner tabs, accordion, section with a title.
  Sections are the outline of the "one long page" navigation.
- **LAY-1.7.** **Author tools:** alignment guides, match sizes, distribute space, multiple selection, compact
  gaps; move and resize with the keyboard and with buttons, without dragging (WCAG 2.5.7).
- **LAY-1.8.** **Reader:** any panel opens full screen. Nothing shifts while loading: the skeleton has the
  panel's exact size. A panel outside the view does not query until it is near.
- **LAY-1.9.** **Fit to screen** mode: the tab fills the screen exactly, without scrolling (wall screens).
- **LAY-1.10.** Everything above is part of the dashboard definition (parity, PRI-24).
