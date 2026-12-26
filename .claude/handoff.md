# Hand-over

One page, rewritten whole at each release (FLU-14.2). Read with `AGENTS.md` and
`.claude/lessons.md`. The plan of the version in course, row by row, is `spec/status.md`.

## Released

- 0.1.0 "Foundations", 2026-12-12. 0.2.0 "Sign-in and frame", 2026-12-18.
- 0.3.0 "Library", 2026-12-23; notes `spec/releases/0.3.0.md`.

## Version in course: 0.4.0 "Delivery"

- **Plan:** `spec/status.md`, eight issues (#772 to #779), approved on 2026-12-23 with up to five
  sessions at once.
- **Started on 2026-12-23:** #816 (replaces #799), #773, #796 (replaces #777), #793 (replaces #778) and #824 (replaces #809); then #803 (replaces #774) and #819 (replaces #804),
  which need #816; #801 (defects of 0.3.0 the chaos found: feeds and activity log), and #810 (replaces #776), which needs #824;
  #805 (metrics and traces, never sent until now), which needs #803;
  #830 (storage at size; replaces #806), #846 (CI and release; replaces #807) and #832 (records on any runner), which need the first wave, #822 (fluidity), after #810, and #848 (every part fits on a tablet, from the manual check).
- **Final sketches (FLU-6.6):** the 25 of the direction "Depth" (DSG-12) were approved on 2026-12-23
  as the least the screens must be; the link is in #779. The maintainer wants a page, never an image,
  and a finish that goes beyond it (UXQ-5, UXQ-6).
- **Paired branches:** `spec/delivery-contracts` (#775, #776), `spec/browser-lint` (#793, which merges
  first of its wave: it takes the matrix of CI from four parts to eight), `spec/depth` (#824, the
  tokens of DSG-12 and the rules of the finished screens).
- **Before the tag of 0.4.0:** the maintainer makes the package of the image public (`ghcr.io`).

## Neighbors (RDM-9.1)

- Read on 2026-12-23: Accipiter 0.5.1, Menura 1.6.2, Mergus 0.8.0, `ornis` 0.2.1.
- 0.5.0 waits for Accipiter 0.7.0, "Discover", estimated for 2026-12-31.
- Mergus: we owe it signed statements in the test kit, and the icons map, play, settings and
  layers, before 0.17.0, and a manifest field for the tree before 0.19.0. It owes us its trial in
  Firefox and WebKit (its 0.10) and its measured size (its 0.11).

## Open items

- Pending since 0.2.0: the manual checklist (TST-2.2) and the pass on real phones (TST-3.4), to be
  done in 0.4.0 on its new screens. The notes of 0.3.0 say so.
- The screens of 0.2.0 and 0.3.0 are approved as functional and provisional only (#779).
- The ontology of Apache Ossie is awaited by the platform (6.7): at each reading of the neighbors
  (RDM-9.2), see whether Ossie released it. Menura plans it, tentatively, for 1.13.0 to 1.15.0;
  Accipiter follows Menura (its decision 0110).
- Before the plan of 0.5.0: the first comparison of UXQ-2.4; the split of the check (CON-6, CON-36)
  by stage; how the definition as a file is handed over (EXP-7.1).
- `preview-publish` fails to start each time a pull request closes (`startup_failure`), at least
  since 2026-12-22: find the cause before #778 is approved, and add it there.

## Requests to other modules (in `drafts/`, sent only by the maintainer)

P-1 (how a metric adds), P-2 (windows, statement rows; to rewrite: Menura 1.5.0 has windows), P-3
(structured filters), P-4 (host contracts; to align with CON-22.3 and CON-22.11) and P-6 (the
model editor) are written and not sent; P-5 (RDM-5.17 to RDM-5.30) is not written. The maintainer
decides when.

## The maintainer's decisions since the last hand-over

- 2026-12-22: no screen is built without their yes to its sketch, functional or final, with its
  libraries named (FLU-6.6); quality at the level of the best in the world, in every version
  (chapter 29); 0.3.0 released with the manual test pending.
