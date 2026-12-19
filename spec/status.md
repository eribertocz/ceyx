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
- The maintainer approves by merging the specification and each milestone's plan; issues are then
  created, approved and followed by the specification author without asking again (D-37). Quality is
  never traded for speed (D-7); every part is always complete.

## Where the work stands (2026-12-19)

- 0.1.0 was released on 2026-12-12 and 0.2.0 on 2026-12-18 (23:23 in Bolivia): the tag `v0.2.0`
  is on `main` 2053a6b, after `full-matrix` run 12 and every check of `main` passed on that
  commit; every job of the release workflow passed and attached its assets. Its notes are
  `spec/releases/0.2.0.md`.
- The first tag of 0.2.0, on f261a7b, attached nothing: the release notes were not yet on that
  commit, and the job `publish` needs them (CIN-4.3). The maintainer deleted that release and
  tag and published again on 2053a6b.
- Pull request #589 (issue #587) was merged on 2026-12-19 after its `full-matrix` run passed;
  `main` 257be1f is green. Issue #577 (`red-main`) is still open from the red runs of
  2026-12-18, all repaired since.
- 0.3.0 inherits NAV-1.7 and NAV-2.7 (the Router and the Not-found screen) and CON-27.4 (the
  routes of the published contracts and tokens). On the phone, the segmented controls of
  Preferences crowd their labels ("Desactivado", "Comfortable") and the icons of the sessions
  draw as empty squares, in both languages: fix them in 0.3.0.
- The three lessons of 2026-12-18 are written in the pull request of the branch
  `spec/full-matrix-before-merge`: `full-matrix` on every pull request that is not text, before
  it merges (CIN-3.12, from 0.3.0); a red nightly `full-matrix` stops new work, and every round
  reads `full-matrix` (FLU-12.2). The workflow change of CIN-3.12 is the first row of the plan
  of 0.3.0. Until it is merged, the specification author has `full-matrix` run on the head of
  every pull request that is not text before giving its link.
- Next: the plan of 0.3.0, reviewed as Milestones 2 of `lessons.md` says, then presented to the
  maintainer.

## How a version is closed (from the release of 0.2.0)

1. Every pull request of the version merged with every check of its head green, `full-matrix`
   included.
2. The release notes `spec/releases/X.Y.Z.md` merged on `main`.
3. `full-matrix` run on `main` at that commit, and every check of `main` green.
4. Nothing else merged; the maintainer publishes the release `vX.Y.Z` on `main` from the page
   `releases/new?tag=vX.Y.Z&target=main&title=Ceyx%20X.Y.Z`, with no description: the job
   `publish` writes the title and the notes.
5. The specification author follows the release workflow until `publish` passes.

## How the specification author works

- Subscribe at once to every open pull request, the implementers' included; every round lists the
  open pull requests first.
- Give the maintainer a link to merge only when every check of the head is green (success or
  skipped), none queued or in progress, and read its state again right before.
- After each merge: archive the session of the merged pull request, launch the sessions it
  unblocks, merge `main` into the specification branches that conflict, check the CI of `main`.
- Before asking the maintainer for any action, verify everything it needs, so it works the first
  time; give a direct link, prefilled where the page allows it.
- An outage gets one re-run of the failed jobs; a second failure is a defect.
- Run `python3 scripts/build_index.py --check` and read its exit code, never through a pipe.
- An implementation session starts with `create_session`: source
  `https://github.com/eribertocz/ceyx`, title `Ceyx #N`, the issue's branch as revision when it
  exists, and this first message: "Implement issue #N of eribertocz/ceyx with the implement-issue
  skill. Do it now. Check CI yourself after each push and do not stop until every check is green or
  you post a blocker on the issue. An outage of a runner is not a blocker: re-run the failed jobs
  once. If you need `full-matrix`, post one comment on #N with the branch name. Write no text in
  this chat, only tool calls and the final line."

## How a specification session starts

The maintainer opens a session on this repository with one message: "You are the specification
author of Ceyx. Read AGENTS.md and spec/status.md, and continue." Everything else is in this file.

## Waiting for the maintainer

- The pull request of `spec/full-matrix-before-merge`, once its checks are green.
- The checklist of TST-2.2 for sign-in and the pass on real phones (release row R4 of 0.2.0),
  by the maintainer or someone they name.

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
