# Hand-over

One page, rewritten whole at each release (FLU-14.2). Written 2026-12-28, for the specification author
of **0.5.0 "First figure"**. The version is specified: review it, fix the gaps, go on; redo nothing.

## Start here, in this order

1. Read `AGENTS.md`, this page, `.claude/lessons.md` and `spec/status.md` ("Plan of 0.5.0").
2. Read the neighbors (below), #614 and eribertocz/ornis#28.
3. Follow the sessions of #880, #909 and #922, and review each pull request.
4. Of wave 3 only #900 has not started: it waits for #893 (`spec/status.md`).

## Where everything is

| What | Where |
|---|---|
| The plan: 20 issues, 5 waves, who waits for whom | `spec/status.md` |
| The rules of the version | `spec/coverage/0.5.0.md` |
| The 4 issues still to create, whole, with their files | `drafts/issues-0.5.0/` |
| The words of every new screen, in both languages | `spec/interface/navigation-figures.md` |
| The versions up to 1.0 and what other modules give us or wait for | `spec/roadmap.md`: RDM-2, RDM-5, RDM-9 |
| How the work is done, and every mistake made | `.claude/lessons.md`, `spec/engineering/development-workflow.md` |

**Released:** 0.1.0 (2026-12-12), 0.2.0 (12-18), 0.3.0 (12-23), 0.4.0 "Delivery" (12-27, `spec/releases/0.4.0.md`).
**0.5.0:** estimated tag 2027-01-03 (RDM-8.2). 1.0: about 2027-04-03.

## The issues of 0.5.0

| Wave | State |
|---|---|
| 1 | Merged: #858, #861, #868, #872 and #884 |
| 2 | Merged: #881, #887, #895 and #901. #907 (#906). #880 KPI card: built (#893), takes the new style, approved on 2027-01-01 (`spec/kpi-style`); then the yes to the real screen |
| 3 | Merged: #910 planner. #909 publishing: built, #912. #922 viewing (in the place of #921, #915 and #898): built, #920. #914 repaired `main`, red after #913. #900 the folder trees waits for #893 |
| 4 | Drafts `dashboard`, `library-screens`; #864 "One form", created and not approved |
| 5 | Drafts `simple`, `whole-path` |

For each wave: read its drafts against `main`, create the issues, delete the drafts, and approve them all in
one pull request (`.github/approved-issues.txt`, and `.github/paired-branches.txt` for a paired one).

**Paired branches, written, never with a pull request of their own** (CIN-3.11): `spec/identity-wait`
(#868, listed) and `spec/identity-last` (#884, listed: the frames of a panel on top of it); `spec/viewing-events` (#922, listed; it holds `spec/health-accipiter`); `spec/publishing-rules` (#909, listed); `spec/kpi-style` (#880, listed); `spec/one-form` (#864). Before its wave each merges
`main` and runs `build_index.py`: a conflict in `spec/coverage/README.md` is only the generated file.

## Waiting for the maintainer

- The real screen of the KPI card (#893). Its sketch, https://claude.ai/artifact/Gc25QxWkLHX7QtWqfWDBLW, and every other
  one of 0.5.0 have their yes, as a base to go beyond. The last was that of the thumbnails,
  2026-12-29. Each real screen still needs its own yes (FLU-6.7).
- The package `ceyx` made public on GitHub. Then tell `ornis` on #614 that 0.4.0 can be used.
- The result of the two commands that verify the signature of 0.4.0 (`docs/installation.md`).
- The check `changes` made a required check of `main`.
- Whether P-2 and P-3 (Menura) and P-6 and P-8 (Accipiter) of `drafts/` are sent; asked four times. P-7 is sent: eribertocz/accipiter#586.

## The repositories to follow

Read the last release, the notes and the roadmap of each at the start and at each version (RDM-9.2). Read
whole on 2026-12-25; since then their `main` moved to the numbers in brackets, whose content is not read.

| Repository | Read | What is between us |
|---|---|---|
| `accipiter` | 0.8.0 (0.9.0) | Gives every figure and its receipt. 0.5.0 needs 0.9.0, released: nothing holds it back |
| `menura` | 1.7.0 (1.8.0) | The model, reached only through Accipiter. Look whether the ontology of Apache Ossie (6.7) is released |
| `mergus` | 0.8.0 (0.9.1) | We owe signed statements in the test kit and 12 icons (`spec/contracts/host.md`) before our 0.17.0, and a field for the tree before 0.19.0. It owes its trial in Firefox and WebKit, and its size |
| `ornis` | 0.2.2 (0.2.3) | Installs Ceyx. Its requests are #614; the board of the platform is its #28. It waits for the sign-in that explains itself (#881), and is told on #614 when `spec/one-form` changes the release sheet (REL-2.2) |
| `nucifraga` | #828 | Its 21 requests are planned by version (RDM-9.4). Private: copy nothing from it here |

## Rules of the maintainer that are easy to miss

- **Before 1.0.0 nothing of an older version is kept, without exceptions** (RDM-8.14, D-44). From 1.0.0, RDM-8.15.
- Every screen: a yes to its sketch (a web page, never an image, naming its libraries) before it is built,
  and another to the real screen, before and after, before its merge (FLU-6.7). Silence is never a yes.
- A link to merge is given only when it can be merged now. Messages in Spanish, very short, plain words.
- Every screen is simple at first sight (UXQ-7). No check repeats what passed for the same content (CIN-3.17).
- A run of `main`, or of another session, is cancelled only with their yes, asked each time.

## To decide or check later

- Wave 5: count UXQ-7.2 on every screen once wave 4 is merged, then a sketch of each one over the bound.
- For 0.6.0: the reference computer (PRF-2.3) needs a runner with a graphics processor.
- Not checked by hand in 0.4.0: iPhone, Mac, VoiceOver, JAWS. P-5 (RDM-5.17 to RDM-5.30) is not written.
