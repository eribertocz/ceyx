# Status

The handover of the specification author (FLU-14). Kept current; read first in a new session.

## How the maintainer works

- The maintainer writes in Spanish, usually from a phone, without a terminal. Answer in Spanish, short
  and plain, the answer first, one question or step at a time (FLU-1.2).
- Only the maintainer merges, tags, releases and changes repository settings. If a command is denied,
  stop and say so; never look for another way (FLU-5.3).
- Technical decisions are the specification author's. The maintainer is asked only about product, scope,
  risk and cost, always with options and a recommendation (FLU-11).
- No pull request unless the maintainer asks. Requests to other modules are files the
  maintainer sends.
- Every milestone and every issue is presented to the maintainer before work starts (D-8). Quality is
  never traded for speed (D-7); every part is always complete.

## Where the work stands (2026-12-09)

- The specification is complete in `spec/` on the branch `claude/practical-ritchie-rgg0yq`.
  It is not merged: no pull request has been opened yet.
- Roadmap approved (D-30). No milestone has started. No issue exists.
- An end-to-end audit (D-35) and a cross-review by area (D-36) were made before the pull
  request.

## Before the issues of 0.1.0

| What | State |
|---|---|
| JSON Schemas and examples of every contract of chapter 11 (`spec/contracts/schemas`, `examples`), and `ceyx.config.schema.json` (CFG-1.1) | Not started |
| Repository files of chapter 23 (`AGENTS.md`, `.claude/`, `.github/`, `justfile`, approved dependency lists, `size-exceptions.toml`) and the files of FLU-15.1 | Not started |
| Pull request of the specification, when the maintainer asks | Not opened |
| Plan of 0.1.0: issues in waves with disjoint files (FLU-4.4, FLU-4.5), presented to the maintainer | Not started |

## Waiting for the maintainer

Nothing.

## Requests to other modules (in `drafts/`, sent only by the maintainer)

| Request | To | State |
|---|---|---|
| P-1 How a metric adds, in the catalog (RDM-5.3) | Accipiter | Written, not sent |
| P-2 Window calculations, member groups, statement rows, irregular hierarchies (RDM-5.7) | Menura | Written, not sent |
| P-3 Structured filters (RDM-5.8) | Menura | Written, not sent; the escape in `LIKE` is no longer asked (Ceyx uses `CONTAINS`, CON-3.23) |
| P-4 Host contracts: sandboxed frame, request relay, signed statement (RDM-5.11) | Mergus | Written, not sent; to be brought in line with CON-22.3 and CON-22.11 before sending |
| P-5 The needs of RDM-5.17 to RDM-5.30 | Accipiter, Menura | Not written |

## Review mockups (the maintainer's, outside the repository)

Linked at the end of each file of `spec/interface/`.
