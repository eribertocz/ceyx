A person opens a dashboard and sees its figures: the panels in view first, each with its state, its menu and its receipt in plain words.

## Version and specification file

0.5.0, the area "Dashboard screen" (plan of 0.5.0 in `spec/status.md`). `spec/interface/dashboard.md`, `spec/behavior/receipt.md`.

## Rule IDs

- NAV-22.1 (its two tables).
- DSH-5.1 to DSH-5.5, DSH-6.1 to DSH-6.13.
- RCT-1.1, RCT-1.3, RCT-1.4, RCT-3.1 to RCT-3.5.
- ERR-5.1, ERR-5.8, ERR-5.9.
- NAV-2.2, NAV-6.3, NAV-6.7, NAV-9.3.
- PRF-3.8, PRF-3.9, PRF-3.12, PRF-3.14, PRF-3.16, PRF-3.25, PRF-3.26.
- SGN-4.11, CON-32.5.

## Read

- `spec/02-principles.md`
- `spec/interface/navigation-figures.md`: NAV-22 and "The texts of a dashboard" and "The texts of the receipt"
- `spec/interface/dashboard.md`
- `spec/interface/layout.md`: LAY-1
- `spec/behavior/receipt.md`: RCT-1, RCT-3
- `spec/behavior/errors.md`: ERR-5
- `spec/interface/navigation.md`: NAV-2, NAV-6, NAV-9
- `spec/interface/excellence.md`
- `spec/interface/identity.md`: IDY-3
- `spec/engineering/performance.md`: PRF-1, PRF-3, PRF-7
- `spec/contracts/viewing.md`: CON-9
- `spec/contracts/results.md`: CON-10
- `spec/contracts/service.md`: CON-14
- `spec/contracts/http.md`: CON-32
- `spec/engineering/standards.md`

## Files

- `browser/src/state/dashboard/`
- `browser/src/state/index.ts`
- `browser/src/server_client/` (but not the library calls of `calls/`, of "Library screens")
- `browser/src/background_work/`
- `browser/src/receipt/`
- `browser/src/grid/`
- `browser/src/dashboard/`
- `browser/src/router/`
- `browser/src/shell/Root.svelte`
- `browser/src/shell/frame/`
- `browser/src/shell/session/`
- `browser/src/shell/screens/DashboardScreen.svelte`
- `browser/src/texts/catalog/english/dashboard.ts`, `browser/src/texts/catalog/spanish/dashboard.ts`
- `browser/src/texts/catalog/english/receipt.ts`, `browser/src/texts/catalog/spanish/receipt.ts`
- `browser/tests/dashboard/`
- `browser/tests/receipt/`
- `browser/tests/background_work/`
- `browser/tests/router/`
- `browser/tests/server_client/`
- `browser/tests/shell/` (but not `home/`)
- `browser/tests/speed/`
- `browser/tests/end-to-end/dashboard/`
- `browser/tests/end-to-end/walks/dashboard.walk.end-to-end.ts`
- `scripts/ci/size_budgets/dashboard.json`
- `browser/src/engines/types/kpi/`, `browser/tests/engines/kpi/`, `browser/tests/end-to-end/gallery/` (only criterion 10)
- `coverage-floors.toml` (only the lines of the modules of the browser)
- `browser/tests/texts/tables/dashboard.ts`

If another file must change, stop and say why in this issue.

## Reference images

The sketch the maintainer approved on 2026-12-25 as the least it must be: https://claude.ai/artifact/2moKt3Sy3wAudbqHXD1vTg; the finish goes beyond it (UXQ-6.4). Libraries: those of 9.4 behind their doors, and no other. The grid here only places panels: moving and sizing them enter with the editor.

## Acceptance criteria

1. Every rule ID above has a test whose name contains its identifier, or a conformance case that names it; every row of their "Test cases" tables that speaks of this area is a test.
2. Each of the eight states is drawn, in the same size, and the change from any of them to any other moves nothing on the page.
3. Panels in view ask first; one far from the view asks nothing and keeps its place.
4. With one panel in error, one waiting and one not current, the rest answer as if alone.
5. From every figure the receipt is reached in at most two presses and its sentences need no technical word: the maintainer reads them in the real screen.
6. Fifty dashboards opened and left, one after the other, leave the memory within PRF-3.9 and no worker or stream behind.
7. When the session ends, or another person signs in, no figure is left in memory, on the screen or in the history of the browser.
8. Every press answers within 100 ms while 40 panels arrive; no task lasts more than 50 ms on the phone of PRF-2.
9. After the build, the real screens in Chromium, computer and phone, light and dark, in Spanish, on a page the maintainer opens (FLU-6.7). The merge waits for their own yes, which the approval of the sketch does not give.
10. The scale of the trends is, without the option `trend_scale`, that of KPI-1.11: shared by the members of one metric, its own for each metric of a grid. The sheet of the KPI card shows both.
11. A card is drawn from its answer and its `parts` (CON-10.19): the column `date_range` is never shown, and a part in `partial` shows its reason while the rest shows its figures.
12. The events `version_published` and `data_published` (CON-14.14) are read: the one who has the dashboard open is told, and nothing on the screen changes until that person presses.
13. The logo that says "wait" (`browser/src/shell/notices/waiting.ts`) is tested with a clock of the test and never with real time: its coverage is the same in every run, on a busy machine too (found in #913, TST-1.3).

## Must not do

- Offer in the menu something that does not work yet: what enters later is not shown.
- Show a figure before the verdict, not even dimmed.
- Keep a result in any storage of the browser or in the address.

## Depends on

"Viewing", "Planner" and "KPI card and its sheet".

## Wave

4, in parallel with "Library screens".

---
_Generated by [Claude Code](https://claude.ai/code)_
