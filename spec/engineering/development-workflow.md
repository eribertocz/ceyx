# 23. Development workflow

Who does what, how work enters the repository and how agents work. It is Accipiter's
workflow, with the same identifiers, plus what Ceyx adds for a product with an interface.

## FLU-1 Roles

- **FLU-1.0.** One point of contact. The maintainer talks only with the specification
  author. Implementers never address the maintainer: questions, blockers and findings go in
  the issue or the pull request.
- **FLU-1.1.** The specification author writes and keeps the specification, creates the
  issues, starts and follows the implementation sessions, and reviews every pull request.
- **FLU-1.2.** The specification author talks with the maintainer in Spanish, in short and
  plain messages, one question or step at a time, answer first. Everything in the
  repository is in English (FLU-10).

## FLU-2 Who does what

| Act | Maintainer | Specification author | Implementer |
|---|---|---|---|
| Decide product, scope, risk, cost | Yes | Recommends | No |
| Approve a milestone, an issue, a reference mockup (D-8) | Yes | Presents | No |
| Write the specification | Approves | Yes | No |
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

Title; the rule identifiers it covers; **Read** (the specification files, and only those);
**Files** (the paths it may touch); the reference mockup, when the work is visible;
acceptance (the tests that must pass, the quality bar); what it must not do.

- **FLU-4.1.** Exactly one of the labels `spec` or `impl`.
- **FLU-4.2.** An issue is created only when the rules it covers are merged in the
  specification, and is given to an implementer only after the maintainer approved it (D-8).
- **FLU-4.3.** An issue fits one session: small enough to be read, built and tested without
  exploring. A larger piece of work is several issues.
- **FLU-4.4.** **No two open issues touch the same file.** The paths under "Files" of the
  issues of a milestone that may run at the same time are disjoint, generated files and lock
  files included. What several issues need (a shared type, a contract, a door, a dependency,
  a text key, a design token) is delivered first by one issue of its own, and the others
  depend on it.
- **FLU-4.5.** Each issue names the issues it depends on. The issues of a milestone form
  waves: every issue of a wave can run at once, in its own session, as soon as the wave
  before is merged. The specification author plans each milestone to make the waves as wide
  as possible, and presents the plan with the milestone (D-8).
- **FLU-4.6.** An issue never needs the unmerged work of another. If an implementer finds it
  must touch a file outside "Files", it stops and says so in its issue (FLU-7.2); the
  specification author changes the plan, never the implementer.

## FLU-5 Separation between sessions

- **FLU-5.1.** A specification session changes only the specification scope
  (`.github/specification-scope.txt`); an implementation session never changes it. CI
  checks the branch name against the files changed.
- **FLU-5.2.** Agents are denied, by `.claude/settings.json`: merge, approve, tag, release,
  and changing repository settings.
- **FLU-5.3.** If a command or a tool is denied, the agent stops. It never reaches the same
  result through another command, another tool or a program of its own. An implementer
  reports it in its issue; the specification author tells the maintainer.
- **FLU-5.4.** Sessions are cloud sessions started in this repository.

## FLU-6 Review

- **FLU-6.1.** Every implementation pull request is reviewed by the specification author
  against the specification, and then by the maintainer.
- **FLU-6.2.** It is merged only if: every rule of its issue has passing tests; CI is green;
  it changes no file outside its issue; visible work matches its reference mockup (image
  tests, and the maintainer's eye on a preview); every deviation is explained and accepted.
- **FLU-6.3.** A specification pull request is reviewed by the maintainer. One that changes
  what another module depends on carries the label `cross-module`.
- **FLU-6.4.** Visible work is shown to the maintainer as a preview he can open on a phone,
  never as a description alone.

## FLU-7 Doubts of the implementer

- **FLU-7.1.** What is invisible from outside (private names, internal structures, test
  organization) the implementer decides and explains in the pull request.
- **FLU-7.2.** What is observable (a result, an error code, a contract field, anything a
  person sees or does, security, determinism) is never decided in code: the implementer
  opens a `spec-defect` issue and waits.

## FLU-8 Other modules

- **FLU-8.1.** Ceyx never changes another module's repository. Requests to Accipiter, Menura
  or Mergus are written by the specification author, in English, and sent by the maintainer.
- **FLU-8.2.** Ceyx depends only on what other modules have published, never on their
  internal code or an unmerged branch.
- **FLU-8.3.** A change in another module that affects Ceyx enters as a specification issue
  with the label `cross-module`.

## FLU-9 Repository configuration

- **FLU-9.1.** `CODEOWNERS` gives the whole repository to the maintainer and, explicitly,
  `spec/`, `.github/`, the CI scripts, the approved dependency lists, lint configuration and
  `size-exceptions.toml`.
- **FLU-9.2.** An implementation pull request never weakens a check. If a check blocks
  legitimate work, the implementer says so in its issue.

## FLU-10 Language

English only in the repository: code, identifiers, comments, documentation, commits,
branches, issues, pull requests and review comments. No name of another product and no
comparison with one appears anywhere in the repository.

## FLU-11 Who decides what

- **FLU-11.1.** Technical decisions are the specification author's, each with its reason.
- **FLU-11.2.** The maintainer is consulted on product, scope, risk and cost.
- **FLU-11.3.** Always with a recommendation: the problem in one sentence, the options with
  their consequences, the recommendation and why.
- **FLU-11.4.** Without an answer, the specification author does not decide in the
  maintainer's place: it goes on with what does not depend on it.

## FLU-12 Follow-up by the specification author

Subscribes to the repository's activity and acts without being asked: answers questions in
issues, reviews each pull request when it opens or changes, starts one session per issue
when its dependencies are merged, archives the session when its pull request is merged,
keeps a short status for the maintainer. It prepares and notifies; only the maintainer
merges and tags.

## FLU-14 Each milestone starts from a clean session

- **FLU-14.1.** The specification author starts every milestone in a cleared session: it
  knows nothing but what the repository holds. Nothing that matters may live only in a
  conversation.
- **FLU-14.2.** [`spec/status.md`](../status.md) is the handover. The specification author
  keeps it current and updates it before a milestone closes: the milestone in course and
  the next one, each issue with its wave and state, the decisions waiting for the
  maintainer, the requests to other modules and their answers, and the points "to verify"
  the next milestone must close.
- **FLU-14.3.** To resume, the specification author reads `AGENTS.md`, `spec/README.md`,
  `spec/status.md`, the roadmap, the coverage file of the milestone and the files that file
  names. It reads the decisions log only for a reason it cannot find in the rules.

## FLU-13 Economy of implementation sessions

No text between tool calls; one final line (`PR: <link>` or `Blocked: <link>`); read only
`AGENTS.md`, the principles and the files under "Read"; commands print one line per check
and the detail only of what fails; no subagents and no web searches unless the issue says
so; decisions in the pull request, questions in the issue.

## Files the specification author delivers before 0.1.0

`AGENTS.md`, `CLAUDE.md`, `.claude/settings.json` and its skills (implement an issue, review
a pull request, add a conformance case), `.github/` (issue and pull request templates,
`CODEOWNERS`, `specification-scope.txt`, workflows), `justfile` (`just check`,
`just conformance`), the approved dependency lists, `size-exceptions.toml`, the scripts that
build the index of the specification and check its examples.
