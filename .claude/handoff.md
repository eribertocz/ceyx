# Hand-over

One page, rewritten whole at each release (FLU-14.2). Read with `AGENTS.md` and
`.claude/lessons.md`. The plan of 0.5.0, row by row, is `spec/status.md`.

## Released

- 0.1.0 "Foundations", 2026-12-12. 0.2.0 "Sign-in and frame", 2026-12-18. 0.3.0 "Library",
  2026-12-23.
- 0.4.0 "Delivery", 2026-12-27; notes `spec/releases/0.4.0.md`.

## Next version: 0.5.0 "First figure"

- **Rules:** written, 251 (`spec/coverage/0.5.0.md`). **Plan:** `spec/status.md`, 20 issues in 5
  waves. Estimated tag: 2027-01-03 (RDM-8.2).
- **Issues that exist:** wave 1, #858 to #862, and #864 "One form" (wave 4, not approved yet). #858 is
  merged first: it repairs `main` (#857).
- **Issues to create:** 14, written in `drafts/issues-0.5.0/`, by area, each with its files. They are
  created wave by wave; each file is read again against `main` before, and goes away when its issue
  exists. The texts of every screen are written (`spec/interface/navigation-figures.md`).
- **Paired branches written:** `spec/identity-values` (#862), `spec/health-accipiter` ("Viewing"),
  `spec/one-form` (#864). Before its wave each one merges `main`; the last two enter
  `.github/paired-branches.txt` with the approval of their issues. A paired branch never has a pull
  request of its own.
- **Approved sketches,** as the least each screen must be: the dashboard with figures and the folder
  trees with an arrow. The identity (chapter 30) is the maintainer's own package, used as it is.
- **Waiting for the maintainer's yes (FLU-6.6):** the thumbnails of the library,
  https://claude.ai/artifact/RXAtgBsT81Hqu9b8K2ows2. A yes is written in the draft "Library screens".
- **For wave 5:** the count of UXQ-7.2 on every screen, made once the screens of wave 4 are merged, so
  that it is made once; then the sketch of each one over the bound.
- **Before 1.0.0 nothing of an older version is kept (RDM-8.14, D-44),** without exceptions: the
  maintainer's rule. Its removal is #864; what comes back in 1.0.0 is listed in RDM-8.16, as
  `spec/one-form` leaves it. Tell `ornis` on #614 when the release sheet changes with it (REL-2.2).

## Neighbors (RDM-9.1)

- Read on 2026-12-25: Accipiter 0.8.0, Menura 1.7.0, Mergus 0.8.0, `ornis` 0.2.2. Board:
  eribertocz/ornis#28. 0.5.0 needs Accipiter 0.8.0 (RDM-4.4), released: nothing holds it back.
- `ornis` waited for 0.4.0, and asked for the sign-in that explains itself (#614).
- Mergus: we owe it signed statements in the test kit and the icons of its sections (12, the list in
  `spec/contracts/host.md`) before 0.17.0, and a manifest field for the tree before 0.19.0. It owes us
  its trial in Firefox and WebKit (its 0.10) and its measured size (its 0.11).
- Nucifraga: its 21 requests (#828) are planned by version (RDM-9.4).

## Requests to other modules (in `drafts/`, sent only by the maintainer)

P-1, P-2 (to rewrite: Menura 1.5.0 has windows), P-3, P-4 (to align with CON-22) and P-6 are written
and not sent; P-5 (RDM-5.17 to RDM-5.30) is not written.

## The maintainer's decisions since the last hand-over

- Every issue with visible work shows them the real result, before and after, and waits for its own
  yes, besides the yes to the sketch (FLU-6.7). Sketches are web pages, never images.
- Every screen is simple at first sight (UXQ-7). Folder trees use an arrow.
- No check repeats what already passed for the same content (CIN-3.17). What is downloaded to build
  is verified first (ENG-7.5).
- Two versions more: 0.20.0 "Assistant" and 0.21.0 "Whole platform"; 1.0 about 2027-04-03. Ceyx is
  not for use before 1.0: no security advisory for the versions before it.
- The specification author writes to its own sessions with `send_message` (AGENTS.md).

## Open items and points to verify

- For 0.6.0, to decide with the maintainer: the reference computer (PRF-2.3) needs a runner with a
  graphics processor, and the standard ones have none.
- Not checked by hand in 0.4.0: iPhone, Mac, VoiceOver and JAWS (its notes say so).
- The check `changes` is to be a required check of `main`: the maintainer's setting.
- The ontology of Apache Ossie (6.7): look at each reading of the neighbors whether it is released.
