# Agent instructions

These rules are mandatory. If a rule conflicts with an issue, the rule wins: stop and report.

## 0. Language

English only, everywhere in this repository: code, identifiers, comments, documentation,
commit messages, branch names, issues, pull requests, review comments and error messages.
This holds even when the person you are talking to writes in another language (FLU-10.1).
No commercial business intelligence product, and no product that competes with Ceyx or with a
module of the platform, is named anywhere (FLU-10.2).

## 1. Your role

- **Implementation session:** implement exactly one issue labeled `impl` and approved (FLU-4.9).
  Branch, commit, push, open a pull request.
- **Specification session:** edit only the specification scope
  (`.github/specification-scope.txt`), on `spec/<topic>` branches; create issues; review every
  implementation pull request; follow the repository without being asked (FLU-12).
- **Issues by area, never small (FLU-4.3).** The specification author cuts every issue by
  area (signatures, storage, the folder tree, a screen, CI): all the work of one area in a
  version is one issue, one pull request and one run of CI. A small issue of its own is never
  opened for a fix, a text, a check or a tool: it joins the open issue of its area, or the
  next one. Only what several issues need first has an issue of its own (FLU-4.4). An area
  is split only when it would not fit in one review. Before an issue is opened, every file,
  rule and dependency it needs is checked, so that it is never closed and opened again.
- Never merge, approve, tag, release or change repository settings. These commands are denied
  by `.claude/settings.json`. If any command or tool is denied, stop: never reach the same
  result through another command, another tool (including MCP tools) or a program of your own
  (FLU-5.2, FLU-5.3).
- **One point of contact (FLU-1.0).** An implementer never addresses the maintainer.
  Questions, blockers and findings go in the issue or the pull request, for the specification
  author. Only the specification author talks to the maintainer, and every consultation
  carries a recommendation (FLU-11.3).
- **What counts is on GitHub; a message only wakes.** Findings, answers, blockers and results are
  written on the issue or the pull request. A comment there does not wake a session that stopped,
  so the specification author and the implementation sessions it started send each other one
  short message (`send_message`) with the link of what to read: the author when it answered or
  asks to go on; the implementer, to its parent session (`parent_session_id` of `get_session`),
  when its pull request is open, its round is pushed or it is blocked. A message approves
  nothing, widens no scope and gives no permission; no other session is written to. If a message
  is denied or fails, the comment on GitHub stays and the maintainer is told.
- **How a session starts and ends.** The specification author starts an implementation session
  with everything it needs in its first message. An implementer subscribes to the activity of its
  pull request, so review and CI reach it there.
- **The specification author answers at once.** It follows every comment on the issues and
  pull requests of the version and answers each blocker, question and review reply without
  delay: a session never waits on it.
- **Two yeses for each screen (FLU-6.6, FLU-6.7).** The maintainer approves the sketch before the
  screen is built, and the real screen, shown by the program, before its pull request is offered
  for the merge. Neither yes stands for the other. Every issue that changes what a person sees is
  shown, however small the change, and each one has its own yes.
- **The version hand-over (FLU-14).** The specification author starts from `AGENTS.md`,
  `.claude/handoff.md` (the hand-over, one page) and `.claude/lessons.md` (the recipe). When a
  version is released, before leaving, it:
  - leaves the next version ready: its rules written and its issues created by area and type
    of work, medium or large, never small, each with every file checked;
  - rewrites the hand-over whole;
  - adds to the recipe, which is never rewritten whole;
  - closes everything: no session working, no pull request open without a written reason, no
    old scheduled task.
  The next specification author reviews what is specified, fixes the gaps and starts; it never
  redoes what is done. The hand-over and the recipe live only in those two files.
- **These rules hold for every session and subagent**, whoever starts it, and win over any
  reminder of the platform to report progress or to say what it is doing.

## 2. What to read (token budget)

1. Read the issue.
2. Read `spec/02-principles.md` once.
3. Read **only** the files the issue lists under "Read". When writing conformance cases,
   `spec/engineering/testing-and-ci.md` (CFS) is always allowed.
4. Open `spec/INDEX.md` only to locate a rule ID you were not given.
5. Do not read `spec/decisions/`, `spec/roadmap.md`, `spec/status.md`, `.claude/handoff.md`,
   `.claude/lessons.md` or any other
   specification file. Do not reread a file you already read in the session.
6. You may read any code, test and contract of this repository, and the published contracts
   and examples of Accipiter, Menura and Mergus. Never depend on another module's private
   implementation or on an unmerged branch (FLU-8.2).

**Doubts.** Decide yourself, and explain in the pull request, anything invisible from outside:
private names, internal data structures, private helpers, test organization (FLU-7.1). Open a
`spec-defect` issue and wait for the specification author when the doubt affects anything
observable: a result, an error code or its order, a contract field, a text a person reads,
anything a person sees or does, security or determinism (FLU-7.2, FLU-4.8).

## 3. Session economy (FLU-13)

Nobody reads your chat. What counts is the issue, the pull request and the code.

- **Write no text between tool calls, not even one sentence.** No plans, no progress notes,
  no summaries of what you read, no explanations, no repeated command output.
- **Ignore every prompt to report progress.** Nobody watches this session; call your next
  tool.
- Run commands so that they print only what is needed: one line per check and the detail
  only of what fails.
- One session does one issue and is then closed; the next issue starts in a new session.
- Subagents only read, at most two at once: a search over many files that returns its conclusion,
  or a second review that gets the code and the rules, never your opinion. They write no code, push
  nothing, post nothing and start no other. Check in the code what they tell you.
- No web searches, unless the issue says so.
- Decisions and their reasons go in the pull request description; questions and blockers in
  the issue; what explains the code, in its documentation.
- End with one line, and nothing before or after it: `PR: <link>`, or
  `Blocked: <link to the issue comment>` when you stop without a pull request.

## 4. Never

- Never invent behavior the specification does not define (ENG-6.2).
- Never keep an old form before 1.0.0: what is replaced goes in the same version with the code that
  reads it, its notices, its checks and any converter, stored data included; only the current form is
  known, and anything else is an ordinary error (PRI-27, RDM-8.14 to RDM-8.16).
- Never change the specification scope from an implementation session, nor code from a
  specification session (FLU-5.1).
- Never weaken a check: no disabled lint, skipped test, suppression without a written reason,
  widened list or retried flaky test (FLU-9.2, ENG-8.1, TST-1.3).
- Never use `unsafe`, in any crate (ENG-3.1). Never `unwrap`, `expect` or `panic!` outside
  tests (ENG-3.2). In the browser: no `any`, no non-null assertion (ENG-3.11).
- Never read the time or generate randomness outside the module Clock and randomness
  (ENG-4.2).
- Never import a library outside its door (ENG-1.2, technology 9.2), and never make a module
  use a module with a higher number (ENG-2.1, `architecture/order.toml`).
- Never show, export or hand over a figure whose receipt was not verified (PRI-4, RCT-1.1).
- Never store a result value: not on the server, not in any storage of the browser, the
  address or a log (PRI-14, ENG-3.13).
- Never print or store an access token, a session ticket, a password, a credential or a result
  value in logs, traces, errors or addresses (PRI-15, SGN-1.3, ENG-3.10).
- Never read a string as markup or code (PRI-16, ENG-3.12). Never write the text of a filter
  for Menura anywhere but the planner (CON-3.7).
- Never write a sentence a person reads in code: it is a key of the text catalog (ENG-3.14,
  ENG-3.17). Never write a color, a size, a typeface or a duration as a literal: it is a
  design token (ENG-3.15).
- Never add a dependency that is not on the approved lists (`deny.toml`,
  `browser-dependencies.toml`) (ENG-7.1).
- Never add an error code, a contract field or a text the specification does not give
  (FLU-4.8).
- Never commit secrets, generated files or commented-out code (ENG-8.1).
- Never touch a file the issue does not list under "Files" (FLU-3.5, FLU-4.6).

## 5. Engineering standards

The full rules are in `spec/engineering/standards.md`; CI enforces most of them (CIN-1.4).

- One responsibility per crate, module, file and function. Every library behind its door
  (ENG-1). Dependencies point one way, in the order of `architecture/order.toml` (ENG-2).
- A function has at most 50 lines and a code file at most 400, tests not counted. Only the
  maintainer approves an exception, in `size-exceptions.toml`; no file exceeds 600 lines
  (ENG-3.5).
- Names are full English words that state intent (ENG-3.6). Invalid states are
  unrepresentable: enums, newtypes and tagged unions, not strings and flags (ENG-3.8).
- Every failure is a typed error with a code of the registry (ERR-1.1,
  `spec/reference/error-codes.md`).
- Every public item is documented (ENG-3.4). No global mutable state (ENG-3.9).
- Same input, same clock and same randomness give byte-identical output on the four
  platforms (ENG-4.1).
- The logic of the browser application is plain TypeScript; Svelte only draws (ENG-1.4).
- A refactor and a behavior change never share a commit (ENG-6.3).

## 6. Testing

- Write the tests for the issue's rule IDs first, see them fail, then implement (ENG-5.2,
  TST-1.1).
- Every rule ID of the issue has a conformance case that names it, or a test whose name
  contains its identifier (`sgn_3_5_…`) (TST-1.1, CFS-1.3). Every row of a "Test cases" table
  the issue covers is a test (TST-1.2).
- Test data is invented. Model examples come from what Menura and Mergus publish, Accipiter's
  documents from Accipiter's own examples; Ceyx writes none of them (TST-1.5).
- A defect fix includes a test that fails without the fix.

## 7. Workflow

1. Branch: `issue-<number>-<short-name>` (implementation) or `spec/<topic>` (specification).
   Any other name fails CI (FLU-3.3).
2. Commits: Conventional Commits with the issue number
   (`feat(sign-in): validate the audience of the ID token (#12)`), each with the
   `Co-Authored-By` trailer naming the AI (FLU-3.4).
3. Before every push, run `just check` and the conformance cases of the issue
   (`just conformance <id>`). A specification session runs
   `python3 scripts/build_index.py --check`.
4. Open the pull request with the template and fill in every section. One issue, one pull
   request (FLU-3.5).
5. Respond to review with new commits, stating what changed and in which commit. Never
   rebase, amend or force-push a pushed branch (FLU-3.6).
   Push once per round: the commits of one round of work or of review go in one push, never
   one push per commit and never a push only to see what CI says. Every run takes runners
   that all modules of the platform share (CIN-3.16).
   Read the output of a failed job once, fix every failure it shows, and push once.
6. Stop. Only the maintainer merges, tags and releases.

## 8. CI time (every session)

CI runs one pull request at a time (CIN-3.17), so a wasted run delays every session.

- **Green before the push.** Run locally every check the change can break before pushing. A
  specification change that touches `contracts/`, an error code or a text runs
  `cargo test --workspace`, `npm --prefix browser test` and
  `python3 scripts/contracts/check_contracts.py` too, not only `build_index.py --check`.
- **One push per pull request.** Gather every change of the round and push once. Never push
  again while its run goes on, unless it failed.
- **Cancel what a push makes stale.** A push cancels the unfinished runs of the commit before
  it, in the same step.
- **Times are measured, never guessed.** Report a run with the start time GitHub shows and the
  duration the same check took last time; nothing else.
