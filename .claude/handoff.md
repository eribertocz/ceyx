# Hand-over

One page, rewritten whole at each release (FLU-14.2). Read with `AGENTS.md` and
`.claude/lessons.md`. The plan of 0.5.0, row by row, is `spec/status.md`.

## Released

- 0.1.0 "Foundations", 2026-12-12. 0.2.0 "Sign-in and frame", 2026-12-18. 0.3.0 "Library",
  2026-12-23.
- 0.4.0 "Delivery", 2026-12-27; notes `spec/releases/0.4.0.md`.

## Next version: 0.5.0 "First figure"

- **Rules:** written, 246 (`spec/coverage/0.5.0.md`). **Plan:** `spec/status.md`, 20 issues in 5
  waves. Estimated tag: 2027-01-03 (RDM-8.2).
- **Issues:** the 19 are written in `drafts/issues-0.5.0/`, by area, each with its files. They are
  created, wave by wave, once the maintainer approves the plan; each file is read again against `main`
  before its wave, and goes away when its issue exists. Four wait for their table of texts and
  one for the member of `ceyx.health`: each file says so at its start. None is of the first wave.
- **Approved sketches,** as the least each screen must be: the dashboard with figures and the folder
  trees with an arrow. The identity (chapter 30) is the maintainer's own package, used as it is.
- **Still to show before it is built (FLU-6.6):** the thumbnails of the library, and the screens that
  UXQ-7.2 finds over its bound: the specification author counts them first.
- **One form (RDM-8.14, D-44),** the maintainer's rule of 2026-12-27: its issue, #864, is in wave 4 and waits
  for the paired branch `spec/one-form`, still to be written: it also takes out two versions serving at
  once and the reading of older stores (RDM-8.16), and the comparison of contracts in CI.
- **Wave 1 exists:** #858 to #862. #858 is merged first: it repairs `main` (#857). The paired branch
  of #862, `spec/identity-values`, is written.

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
