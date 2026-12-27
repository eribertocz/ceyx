# 23. Development workflow

Who does what, how work enters the repository and how implementers and the specification
author work. It is Accipiter's workflow, with the same identifiers, plus what Ceyx adds for a
product with an interface. These rules are exempt from named tests; the checks that enforce
them are listed in TST-1.7.

## FLU-1 Roles

- **FLU-1.0.** One point of contact. The maintainer talks only with the specification
  author. Implementers never address the maintainer: questions, blockers and findings go in
  the issue or the pull request.
- **FLU-1.1.** The specification author writes and keeps the specification, creates the
  issues, starts and follows the implementation sessions, and reviews every pull request.
- **FLU-1.2.** The specification author talks with the maintainer in Spanish, in short and
  plain messages, one question or step at a time, answer first. Everything in the
  repository is in English (FLU-10.1).

## FLU-2 Who does what

- **FLU-2.1.** Each act belongs to the role this table names:

| Act | Maintainer | Specification author | Implementer |
|---|---|---|---|
| Decide product, scope, risk, cost | Yes | Recommends | No |
| Approve a milestone plan or an issue (D-37) | Merges the plan | Yes | No |
| Approve a reference image (FLU-6.5) | Yes | Presents | No |
| Write the specification | Approves | Yes | No |
| Fix an error code, a contract field or a text a person reads | Approves | Yes | No (FLU-4.8) |
| Write code and tests | No | No | Yes, one issue |
| Review a pull request | Final | First | No |
| Merge, tag, release, change repository settings | **Only the maintainer** | Never | Never |

## FLU-3 Repository rules

- **FLU-3.1.** `main` is protected: pull request required, blocking checks green, no force
  push, no deletion. Tags are protected.
- **FLU-3.2.** Only "Squash and merge"; the branch is deleted on merge.
- **FLU-3.3.** Branch names: `issue-<number>-<short-name>` (implementation) and
  `spec/<topic>` (specification). Any other name fails CI.
- **FLU-3.4.** Conventional Commits with the issue number, each with the `Co-Authored-By`
  trailer naming the AI.
- **FLU-3.5.** One issue, one pull request. A pull request changes only what its issue asks.
- **FLU-3.6.** After review starts, responses are new commits; history is never rewritten.

## FLU-4 An implementation issue

- **FLU-4.1.** Exactly one of the labels `spec` or `impl`.
- **FLU-4.2.** An issue is created only when the rules it covers are merged in the
  specification, and is given to an implementer only after the specification author approved
  it, within the plan of its milestone merged by the maintainer (D-37).
- **FLU-4.3.** **One area per issue, neither tiny nor huge.** An issue is cut by kind of work:
  one area (signatures, storage, the folder tree, a screen), so the implementer keeps the
  context of one kind of work. It fits one session and one review, and is one pull request,
  so one run of CI: small issues of one area are one issue. An area is split only
  when it would not fit in one review. Before an issue is opened, the specification author
  checks every file the work will touch, tests and manifests included, and lists each under
  "Files", so that no session is stopped by a missing file (FLU-4.6).
- **FLU-4.4.** **No two open issues touch the same file.** The paths under "Files" of the
  issues of a milestone that may run at the same time are disjoint, generated files and lock
  files included. What several issues need (a shared type, a contract, a door, a dependency,
  a text key, a design token) is delivered first by one issue of its own, and the others
  depend on it.
- **FLU-4.5.** Each issue names the issues it depends on. The issues of a milestone form
  waves: every issue of a wave can run at once, in its own session, as soon as the wave
  before is merged. The specification author plans each milestone to make the waves as wide
  as possible, and presents the plan with the milestone.
- **FLU-4.6.** An issue never needs the unmerged work of another. If an implementer finds it
  must touch a file outside "Files", it stops and says so in its issue (FLU-7.2); the
  specification author changes the plan, never the implementer.
- **FLU-4.7.** An implementation issue has these parts, in this order: the title; the rule
  identifiers it covers; **Read** (the specification files, and only those); **Files** (the
  paths it may touch); the reference images, when the work is visible (FLU-6.5); acceptance
  (the tests that must pass, the quality bar); what it must not do.
- **FLU-4.8.** Every error code, contract field and text a rule needs is fixed in the
  specification before the issue is created (FLU-4.2): the registries are generated from
  `spec/`, which an implementation session never changes (FLU-5.1). An implementer that needs
  a code, a field or a text the specification does not give opens a `spec-defect` issue and
  waits (FLU-7.2); it never adds one.
- **FLU-4.9.** An issue is approved when the maintainer merges a specification pull request
  that adds its number to `.github/approved-issues.txt`, one number per line. The specification
  author adds there the issues of a plan the maintainer approved; the maintainer sets no label.
  The parts "Read" and "Files" are fixed at that merge: CI reads them from the revision of the
  issue that was current at the time of the merge commit (CIN-3.5). The specification author
  never edits those parts of an approved issue: a correction is a new issue that replaces it,
  listed the same way. Until the issue that teaches `scope` this list is merged, the label
  `approved` also approves, as before.

## FLU-5 Separation between sessions

- **FLU-5.1.** A specification session changes only the specification scope
  (`.github/specification-scope.txt`); an implementation session never changes it. CI
  checks the branch name against the files changed. The one exception is a paired pull
  request (CIN-3.11): it carries, unchanged, the commits of the `spec/` branch it is paired
  with, written by the specification author.
- **FLU-5.2.** Implementers and the specification author are denied, by
  `.claude/settings.json`: merge, approve, tag, release, and changing repository settings.
- **FLU-5.3.** If a command or a tool is denied, the session stops. It never reaches the same
  result through another command, another tool or a program of its own. An implementer
  reports it in its issue; the specification author tells the maintainer.
- **FLU-5.4.** Sessions are cloud sessions started in this repository.

## FLU-6 Review

- **FLU-6.1.** Every implementation pull request is reviewed by the specification author
  against the specification, and then by the maintainer.
- **FLU-6.2.** It is merged only if: every rule of its issue has passing tests; CI is green;
  it changes no file outside its issue; visible work equals its reference images (image
  tests, TST-2.1) and the maintainer has seen it on a preview; every deviation is explained
  and accepted.
- **FLU-6.3.** A specification pull request is reviewed by the maintainer. One that changes
  what another module depends on carries the label `cross-module`.
- **FLU-6.4.** Visible work is shown to the maintainer as a preview that opens on a phone
  (CIN-3.6), never as a description alone.
- **FLU-6.5.** The authority on how something looks is its reference image: an image file
  committed under `spec/interface/reference/`, named by the rule it shows, approved by the
  maintainer when its milestone is approved. An image test compares against it (TST-2.1). A
  link to a mockup outside the repository, where an interface chapter gives one, is a "review
  link": it helps the maintainer review and is never an authority; an implementer does not
  need to open it. A reference image changes only in a pull request that shows the old and the
  new side by side, approved by the maintainer.
- **FLU-6.6.** **No screen without the maintainer's yes.** The maintainer approves the sketch of
  every screen a person can see (a page, a dialog, a panel, a message that covers a screen, and
  each redesign of one) before its issue is approved (FLU-4.9). The specification author presents
  it as an HTML page that opens on a phone, at 390 and 1 440 px, light and dark, and says which of
  the two kinds it is:
  - **Functional:** it works and its look is provisional. The author says so in those words, and
    names the version and the issue that will bring the same screen to its final quality, already
    written in the plan. A look at it and a yes are enough.
  - **Final:** the quality of chapter 29. It needs an explicit yes to that sketch, by name.
  With the sketch the author names every library the screen runs in the browser beyond Svelte,
  the framework of them all: what it does there, its version, its license, its weight in the page
  and the alternative (for example, the library of a text editor for YAML). The maintainer
  approves it or asks for another, and the sketch uses the one approved. A screen of HTML, CSS and
  our own code alone names none. A library changed or added later is presented again.
  A yes to something else, a merge or silence is not an approval. The specification author writes
  each answer in the issue of the screen, with its kind, its date and what was shown. Without it
  the issue is not approved, the work does not start and the version is not released. A
  functional screen whose later issue is dropped or moved is presented again.
- **FLU-6.7.** **And the maintainer's yes to the real screen.** Once a screen is built, and before
  its pull request is offered for the merge, the specification author shows the maintainer the
  screen as the program draws it: a preview, or a page with its image tests, at 390 and 1 440 px,
  light and dark, with every state the sketch showed, and says in plain words that it is no longer
  a sketch. What moves is shown moving, or the author says that the images do not show it. The pull
  request is offered for the merge only after an explicit yes to that. A yes to the sketch, a
  silence and a merge are none of them that yes. If the maintainer asks for more, the pull request
  waits and the round starts again: a sketch when a part, text or movement changes, then the real
  screen. The comment of the review keeps the date of each yes.
  - **Every issue that changes what a person sees, with no exception:** a new screen, a repair, a
    color, a text, an icon or a movement. Its pull request shows the maintainer each part it
    changes, with the screen as it was beside it when there was one, before the merge and one
    issue at a time: several are never shown as one yes. An issue of several screens shows all.
  - The specification author writes in the list of the version (`status.md`) each issue with
    visible work and the date of its yes; the version is not released while one is missing.

## FLU-7 Doubts of the implementer

- **FLU-7.1.** What is invisible from outside (private names, internal structures, test
  organization) the implementer decides and explains in the pull request.
- **FLU-7.2.** What is observable (a result, an error code, a contract field, anything a
  person sees or does, security, determinism) is never decided in code: the implementer
  opens a `spec-defect` issue and waits.

## FLU-8 Other modules

- **FLU-8.1.** Ceyx never changes another module's repository. Requests to Accipiter, Menura
  or Mergus are written by the specification author, in English, and sent by the maintainer.
  Each is a row of the waiting list RDM-5.
- **FLU-8.2.** Ceyx depends only on what other modules have published, never on their
  internal code or an unmerged branch.
- **FLU-8.3.** A change in another module that affects Ceyx enters as a specification issue
  with the label `cross-module`.

## FLU-9 Repository configuration

- **FLU-9.1.** `CODEOWNERS` gives the whole repository to the maintainer and, explicitly,
  `spec/` (the reference images included), `.github/`, the CI scripts, the approved dependency
  lists (`deny.toml`, `browser-dependencies.toml`), lint configuration,
  `texts-same.txt`, `architecture/order.toml`, `size-exceptions.toml`,
  `perf/reference-machine.toml` and the committed counts of PRF-7.2.
- **FLU-9.2.** An implementation pull request never weakens a check. If a check blocks
  legitimate work, the implementer says so in its issue.

## FLU-10 Language

- **FLU-10.1.** English only in the repository: code, identifiers, comments, documentation,
  commits, branches, issues, pull requests and review comments.
- **FLU-10.2.** No commercial business intelligence product, and no other product that
  competes with Ceyx or with a module of the platform, is named anywhere in the repository, and
  nothing is compared with one. What Ceyx uses or works with is named plainly: its libraries,
  its tools, the identity providers, the object stores, the browsers and the screen readers.

## FLU-11 Who decides what

- **FLU-11.1.** Technical decisions are the specification author's, each with its reason.
- **FLU-11.2.** The maintainer is consulted on product, scope, risk and cost, and on every
  change to something the maintainer approved before: the plan of a milestone, a reference image,
  a merged rule that changes what a person sees or does, a budget of PRF-1, an approved
  dependency.
- **FLU-11.3.** Always with a recommendation: the problem in one sentence, the options with
  their consequences, the recommendation and why.
- **FLU-11.4.** Without an answer, the specification author does not decide in the
  maintainer's place: it goes on with what does not depend on it.

## FLU-12 Automatic follow-up by the specification author

- **FLU-12.1.** The specification author follows the repository without being asked and acts
  on each event as this table says. It prepares and notifies; only the maintainer merges and
  tags (FLU-2.1).

| Event | What the specification author does |
|---|---|
| An implementer asks or reports a blocker in its issue | Answers in the issue; for a specification defect, opens the specification pull request that corrects it |
| A pull request is opened or updated | Subscribes to it and reviews it (FLU-6.1); a blocking finding is explained in the pull request |
| CI of a pull request fails | Checks that the implementer reacts; a failure caused by the specification or a check is corrected through its own channel |
| A pull request is ready: CI and `full-matrix` green on its head (CIN-3.12), no blocking finding | Tells the maintainer in one short message, with the link and its recommendation |
| The maintainer merges a pull request | Archives the session of its issue, updates `status.md`, and starts the sessions of the issues that depended on it |
| Accipiter, Menura or Mergus publish something that affects Ceyx | Opens a `cross-module` issue with its analysis (FLU-8.3) |
| The plan of a version is about to be written, or a version is about to be released | Reads the last release of each neighbor and brings RDM-9.1 and RDM-5 up to date (RDM-9.2) |
| Every gate of a version passes | Tells the maintainer the version is ready to tag, with the release notes |

- **FLU-12.2.** While `main` is red (CIN-3.7), a red nightly `full-matrix` included, the
  specification author starts no new wave, publishes no new issue and starts no new session:
  it gives the issue that repairs it to an implementer first, and new work resumes once the
  check that failed is green on `main`. In every round it reads the last runs of the checks of
  CIN-2.1 on `main`, `full-matrix` first, and the `full-matrix` of every open pull request,
  not only CI.
- **FLU-12.3.** How it hears of events. It subscribes to every open pull request with the
  session tool `subscribe_pr_activity`, which delivers comments, reviews, CI results and the
  merge into its session. That covers no issue: for issues, their comments, and as a safety
  net, a scheduled task of its session sweeps the repository every hour (`create_trigger`) and
  acts the same way. A sweep that finds nothing writes nothing.
- **FLU-12.4.** One session per issue. The specification author starts one implementation
  session for each approved issue whose dependencies are merged, with `create_session`, this
  repository as `source_url`, and only the issue number and the instruction to follow
  `AGENTS.md` as its prompt. The maintainer neither starts it nor talks with it. A session
  that fails or stops is reported to its parent, which reads why and resumes or re-plans.
- **FLU-12.5.** When the pull request of an issue is merged, or the issue is closed without
  one, the specification author archives its session (`archive_session`). A session is never
  reused for another issue.
- **FLU-12.6.** If a tool of this follow-up is missing or denied, the specification author
  does not look for another way: it tells the maintainer, with the exact steps to do it by
  hand (FLU-5.3).

## FLU-13 Economy of implementation sessions

- **FLU-13.1.** An implementation session writes no text between tool calls and ends with one
  line (`PR: <link>` or `Blocked: <link>`). It reads only `AGENTS.md`, the principles and the
  files under "Read". Its commands print one line per check and the detail only of what fails.
  It does one issue and is then closed. Its subagents, at
  most two at once, only read: a search over many files, or a second review that does not know its
  opinion. It makes no web searches unless the issue says so. Decisions go in the pull
  request, questions in the issue.

## FLU-14 Each version starts from a clean session, and is handed over

- **FLU-14.1.** The specification author starts every milestone in a cleared session: it
  knows nothing but what the repository holds. Nothing that matters may live only in a
  conversation or outside the repository.
- **FLU-14.2.** [`.claude/handoff.md`](../../.claude/handoff.md) is the hand-over, in at most
  one page, rewritten whole when a version is released. It holds:
  - what was released, with its tag and date;
  - the next version, with its dates of implementation, freeze and tag (moved earlier when the
    work ends early), and its issues in order;
  - the neighbors read that day, and the link of the dependency board, eribertocz/ornis#28;
  - the open items;
  - the requests to other modules and their answers;
  - the maintainer's decisions since the last hand-over;
  - the decisions pending;
  - the points to verify.
  The plan of the version in course, row by row, is [`spec/status.md`](../status.md).
- **FLU-14.3.** To resume, the specification author reads `AGENTS.md`, the hand-over and the
  recipe (FLU-14.4), then the roadmap, the coverage file of the version and the files that file
  names. It reads the decisions log only for a reason it cannot find in the rules.
- **FLU-14.4.** [`.claude/lessons.md`](../../.claude/lessons.md) is the recipe. It grows and is
  never rewritten whole. It holds, each as one rule:
  - what made the work faster, and the good practices applied;
  - every mistake, with how to avoid it, written the day it is found;
  - how to work with implementation sessions and with the maintainer;
  - the economy of tokens;
  - and what is particular to this repository.
- **FLU-14.5.** When a version is released, its specification author, before leaving:
  - leaves the next version ready: its rules written and its issues created by area and type of
    work, medium or large, never small, each with every file checked (FLU-4.3), so that the
    version has few pull requests and few waits for CI;
  - rewrites the hand-over (FLU-14.2);
  - adds to the recipe (FLU-14.4);
  - closes everything: no session working, no pull request open without a written reason, no
    old scheduled task.
- **FLU-14.6.** The next specification author knows the version is already specified: it
  reviews it, fixes the gaps and starts. It never redoes what is done.
- **FLU-14.7.** One place: the hand-over lives only in `.claude/handoff.md` and the recipe only
  in `.claude/lessons.md`, with the same names in every repository of the platform. Any file or
  rule that says the same elsewhere is moved into them and removed.

## FLU-15 Files delivered before 0.1.0

- **FLU-15.1.** The specification author delivers, before the first implementation issue, the
  files that set the rules of the work: `AGENTS.md`, `CLAUDE.md`, `.claude/settings.json` and
  its skills (implement an issue, review a pull request, add a conformance case), `.github/`
  without workflows (issue and pull request templates, `CODEOWNERS`,
  `specification-scope.txt`), the approved dependency lists, `size-exceptions.toml`,
  `architecture/order.toml`, `texts-same.txt`, and the script that builds
  the index of the specification and checks its structure (`scripts/build_index.py`,
  `spec-structure`, CIN-1.5).
- **FLU-15.2.** What is code is built by the first issues of 0.1.0, by implementers, and
  reviewed like any other work: the workflows, the `justfile` (`just check`,
  `just conformance`), the scripts of the checks of CIN-1.4, the schema of a conformance case
  (CFS-1.1), and the contract schemas with their examples and test kit (CON-1.1).
  `perf/reference-machine.toml` is written when the runner of the speed checks exists and is
  approved by the maintainer (PRF-2.1).

## Errors

This chapter defines no error code.

## Test cases

Each row is a check of CI (CIN-1.4) run against a pull request made for the test.

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A branch named `feature/x` | `scope` fails | FLU-3.3 |
| 2 | An issue with both labels, or with none | `issue-label` fails | FLU-4.1 |
| 3 | A commit of a session without the `Co-Authored-By` trailer | `co-author` fails | FLU-3.4 |
| 4 | An implementation pull request that changes a file under `spec/` | `scope` fails | FLU-5.1 |
| 5 | A pull request that changes a path its issue does not list under "Files" | `scope` fails | FLU-3.5, FLU-4.6 |
| 6 | The same, after the implementer added the path to the issue's body | `scope` still fails: it reads the approved revision | FLU-4.9 |
| 7 | An implementation pull request that adds an error code no rule defines | `error-registry` fails | FLU-4.8 |
| 8 | Visible work that differs from its reference image | `image` fails | FLU-6.2, FLU-6.5 |
| 9 | A pull request that changes a reference image without the old and the new side by side | `image` fails | FLU-6.5 |
| 10 | A pull request body in another language | `language` warns | FLU-10.1 |
| 11 | A session tries to merge | Denied by the settings; the session stops | FLU-5.2, FLU-5.3 |
