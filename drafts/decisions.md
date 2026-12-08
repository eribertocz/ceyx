# Decisions log (draft)

## D-1 Chart drawing (2026-12-07, maintainer)
- Ceyx stores every chart in its own chart format, independent of any library (inspired by the
  grammar of Vega-Lite, without its client-side computations: PRI-2).
- One Ceyx design layer for every chart: colors, typography, number format, labels, animation,
  light and dark mode, interaction (cross-filter, drill), table view, WCAG 2.2 AA.
- Drawing engines behind one interface:
  - Own engine on D3 (D3 for scales, shapes, layouts and formatting; drawing in SVG for few points
    and Canvas for many) for the most used types: KPI card, bar, line, area, pie and donut,
    scatter, table, waterfall.
  - Apache ECharts for the specialized types of its 2D family.
  - A type moves from ECharts to the own engine only when the own version passes measured
    quality, speed and accessibility checks. Dashboards never change when it moves.
- No 3D charts. Highcharts only after 1.0 and only if Highsoft confirms the license in writing.
- deck.gl over MapLibre draws maps with very many points or lines (chapter "Maps"; confirmed in
  the chapter "Technology", 2026-12-07).
- Visual quality is defined by the quality bar of the chapter "Interface": a reference mockup per
  chart type approved by the maintainer, checkable quality rules, and automatic screenshot
  comparison in CI.

## D-2 Browser framework and libraries (2026-12-07, maintainer)
- Svelte 5 draws the screen, in runes mode forced by the compiler, without SvelteKit.
- The logic of Ceyx is plain TypeScript and never depends on the framework.
- Every library sits behind its own door (one Ceyx module); a CI check rejects imports outside
  it; replacing a library changes only its door.
- Libraries are chosen framework-agnostic.
- Ark UI is the first choice for base components, not a fixed dependency; Zag.js directly is the
  fallback.
- Dependency rule: no risk of abandonment first; a company, foundation or team is preferred.

## D-3 Exports are built by the server (2026-12-07, maintainer)
- The Ceyx server builds CSV, Excel and Parquet exports and streams them to the browser; it never
  stores them.
- It runs the plan of what is shown again in the same Accipiter session, so the rows are exactly
  the ones shown.
- Reasons: exact values with no conversion in the browser; no limit of the browser's memory; one
  path for the three formats; no browser Excel library meets rule 9.1.

## D-4 Context calculations on the server (2026-12-08, maintainer)
- The difference, the percentage difference and the rank of PRI-2 are computed only by the Ceyx
  server, in exact decimal arithmetic, and sent to the browser marked "calculated in Ceyx" with
  their formula.
- Reason: one calculation for the screen and for exports, so both always agree; the browser only
  draws.
