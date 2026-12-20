# Hand-over

One page, rewritten whole at each release (FLU-14.2). Read with `AGENTS.md` and
`.claude/lessons.md`. The plan of the version in course, row by row, is `spec/status.md`.

## Released

- 0.1.0 "Foundations", tag `v0.1.0`, 2026-12-12.
- 0.2.0 "Sign-in and frame", tag `v0.2.0`, 2026-12-18; notes `spec/releases/0.2.0.md`.

## Version in course: 0.3.0 "Library"

- **Dates:** the plan was approved on 2026-12-19 (#593); implementation until 2026-12-23,
  freeze and tag on 2026-12-24 (RDM-8.2, RDM-8.5), earlier if every row is done.
- **Issues:** in the order of the waves of `spec/status.md`, "Plan of 0.3.0". The row "Issues"
  names each issue and what it replaces.
- **Next version:** 0.4.0 "Delivery" (#614), the branch `spec/version-delivery` (#621), paired
  with #620. Its chapter and its issues are written before 0.3.0 is tagged (FLU-14.7).

## Neighbors (read 2026-12-19, RDM-9.1)

- Accipiter 0.4.0, Menura 1.5.0 and Mergus 0.7.0.
- Ceyx talks to Accipiter alone. The first figure needs Accipiter 0.8.0, which has no date.
- Dependency board: https://github.com/eribertocz/ornis/issues/28. The request of `ornis` to
  Ceyx is #614.

## Open items

- Before the plan of the first figure: split the check (CON-6, CON-36) by stage; how the
  definition as a file is handed over (EXP-7.1); the history without a summary until CON-7.
- Row M1 measures bounds never measured (STO-12.6, STO-12.7); a miss goes to the maintainer
  with options (RDM-8.2).
- C2 (#286) waits for a tool outside Ceyx and moves to the next version if it is not ready.
- Specification defects to check before closing: #521, #345. #373 and #386 close with rows B0
  and C6; #286 is row C2.
- Still open from 0.2.0: its checklist of TST-2.2 for sign-in, its pass on real phones, and the
  approval of its reference images.

## Requests to other modules (in `drafts/`, sent only by the maintainer)

| Request | To | State |
|---|---|---|
| P-1 How a metric adds (RDM-5.3) | Accipiter | Written, not sent |
| P-2 Windows, member groups, statement rows, irregular hierarchies (RDM-5.7) | Menura, through Accipiter | Written, not sent; to rewrite: windows released (Menura 1.5.0), statement rows planned (1.9.0) |
| P-3 Structured filters (RDM-5.8) | Menura | Written, not sent |
| P-4 Host contracts (RDM-5.11) | Mergus | Written, not sent; to align with CON-22.3 and CON-22.11 first |
| P-5 The open needs of RDM-5.17 to RDM-5.30 | Accipiter | Not written |
| P-6 The model editor (RDM-5.32, RDM-5.33) | Accipiter | Written, not sent; not urgent |

## The maintainer's decisions since the last hand-over

- 2026-12-19: the plan of 0.3.0 (#593); a new 0.4.0 "Delivery" under C6 1.0 of `ornis`, every
  later version moved up by one (#614); CI runs one pull request at a time (CIN-3.17).
- 2026-12-20: the version hand-over (FLU-14, #614): this file and `.claude/lessons.md`.

## Decisions pending

- Whether to send P-1 to P-4 and P-6; the maintainer decides when.

## Points to verify

- At the release: the gates of CIN-4.2 and the rows R2 to R6 of `spec/status.md`.
- Before the plan of the first figure: the neighbors again (RDM-9.2), and whether
  Accipiter 0.8.0 is near.
