# Hand-over

One page, rewritten whole at each release (FLU-14.2). Read with `AGENTS.md` and
`.claude/lessons.md`. The plan of the version in course, row by row, is `spec/status.md`.

## Released

- 0.1.0 "Foundations", 2026-12-12. 0.2.0 "Sign-in and frame", 2026-12-18.
- 0.3.0 "Library", 2026-12-23; notes `spec/releases/0.3.0.md`.

## Version in course: 0.4.0 "Delivery"

- **Plan:** written in `spec/status.md`, eight issues (#772 to #779), **not approved yet**.
- **Branches ready, each to become a pull request:** `spec/delivery` (rules, plan, this file),
  `spec/delivery-contracts` (paired with #775 and #776), `spec/browser-lint` (paired with #778,
  which merges first of its wave: it takes the matrix of CI from four parts to eight).
- **Before the plan is approved (FLU-6.6):** the maintainer chooses the visual direction of every
  screen, then approves by name the final sketch of each; #779 is then rewritten, and #776 has its
  own two sketches. "Profundidad" was chosen on 2026-12-23 (comments of #779); the final sketches
  are pending. The maintainer wants them as a page to open and use in the browser, never an image.
- **Then:** the numbers enter `.github/approved-issues.txt` and the pairs
  `.github/paired-branches.txt`. #772, #773, #777 and #778 show no screen and need no sketch.
- **Before the tag of 0.4.0:** the maintainer makes the package of the image public (`ghcr.io`).

## Neighbors (RDM-9.1)

- Accipiter 0.4.0, Menura 1.5.0, Mergus 0.7.0, `ornis` 0.2.0. Dates on ornis#28.
- 0.5.0 waits for Accipiter 0.7.0, "Discover".
- Mergus: we owe it signed statements in the test kit, and the icons map, play, settings and
  layers, before 0.17.0, and a manifest field for the tree before 0.19.0. It owes us its trial in
  Firefox and WebKit (its 0.10) and its measured size (its 0.11).

## Open items

- Pending since 0.2.0: the manual checklist (TST-2.2) and the pass on real phones (TST-3.4), to be
  done in 0.4.0 on its new screens. The notes of 0.3.0 say so.
- The screens of 0.2.0 and 0.3.0 are approved as functional and provisional only (#779).
- The ontology of Apache Ossie is awaited by the platform (6.7): at each reading of the neighbors
  (RDM-9.2), see whether Ossie released it and what Menura and Accipiter plan.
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
