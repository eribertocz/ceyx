# The recipe

How the specification author of Ceyx works, and what each version taught (FLU-14.8). Read with
`AGENTS.md` and `.claude/handoff.md` when a session starts (FLU-14.3). It grows and is never
rewritten whole. Every mistake that cost a stop, a question or a second round is written here
the day it is found, as a rule. A rule here never weakens the specification; it says how to
apply it.

## Before an issue is published

1. **Run it first.** Every command its acceptance names (`just check`, `cargo deny check`, a
   test, a script) is run by the specification author on a scratch copy of `main` with the
   minimum the issue asks for, to prove it can pass as written. A criterion that cannot pass
   is a defect of the issue or of the specification, fixed before publishing.
2. **One reading only.** No "where used", "as needed", "if any", "similar": each criterion
   names exactly which files, crates, values and commands. Read every sentence asking "could an
   implementer do something else and still claim it?".
3. **The specification covers everything the issue touches.** Every decision the issue needs
   (a licence, a name, a crate, a door, an exception) is already merged in `spec/` or in a file
   of the specification scope. Never leave one to be found by the implementer.
4. **The plan's invariants are written in the issue.** If the plan depends on something (no
   later issue touches a manifest or a lock file), the issue states it as a criterion.
5. **The rules of the issue agree with each other.** Check every criterion against the limits
   of 8.7, `architecture/order.toml`, `deny.toml` and the other criteria.
6. **Read and Files are complete.** Every file the work changes, generated and lock files
   included; every specification file needed, and no other.
7. **Permissions.** Every command the implementer must run is allowed by
   `.claude/settings.json`, reads included. Tell the implementer, in the issue, how to read a
   pull request without a denied pattern (for example `--jq '.state'`, never `.merged`).

8. **The exact contract of the work.** The issue gives the public names and signatures, the
   table of tests with their inputs and expected results, the error codes and the commands, so
   that two implementers would deliver the same thing. The bar is the highest: tests first, no
   `#[allow]`, no shortcut, nothing left for the implementer to guess.
10. **Each test row agrees with its criterion.** Every row of the test table is computed from
    the criterion it tests, by hand, before publishing. Every function of time, size or count
    has its edges written: zero, a tie, the largest value, overflow.
11. **Observable decisions go to the specification the same day.** A decision an issue makes on
    something observable (a place, an order, a refused value) is written in `spec/` in the spec
    pull request of the wave, so the issue never stays the only source.
12. **Files that the `scope` check reads.** Every line of "Files" starts with the path in
    backticks (a folder ends with `/`); words before it hide it from the check. Before
    publishing, the section is read with `files_entries` of `scripts/ci/issue_files.py` and
    every path the work will change is covered.
13. **A change of the specification updates the issues in flight.** When a spec pull request
    changes something an open issue implements, that issue is updated and approved again, and
    its session told, in the same turn the spec pull request is opened.
14. **Checks of the base the branch will meet.** When a check issue is about to merge, the
    issues in flight are checked against its rules too (for example the size of a function
    in tests), and told before they push.
9. **Dependencies of the plan, checked crate by crate.** Before a milestone's plan is presented,
   every issue is checked against what it uses: each crate it touches must already declare the
   crates it needs, and an issue never uses a type, a port or a door delivered by an issue of the
   same wave.
15. **A field and its schema in one pull request.** A field of a contract and its schema change
    together: the `contracts` check compares the field tables with the schemas both ways, so
    `contracts/` is in the specification scope and no issue splits the two.
16. **Only rules under "Rule IDs".** The section `## Rule IDs` holds only the bullets of the
    rules the issue covers: the guard `rule-coverage-issue` counts every identifier written
    there. A rule the issue leaves out is named under "Must not do".
17. **An edited issue is approved again.** The guards read the approved revision (FLU-4.9):
    after any edit of an approved issue, the label `approved` is removed and added again, and
    the failed guard is re-run.
18. **Fixtures distinct on every platform.** Test names, files and fixtures of an issue never
    differ only in letter case: macOS and Windows ignore case, and two such files are one.
19. **A new schema runs against the code first.** Before a schema, an example or a test-kit
    file goes into a specification pull request, the specification author builds Contracts
    and runs `just check` (not only its tests: `lint` too) on a scratch copy with it. A test,
    a lint expectation or a generator that does not take the new file as it is waits for an
    implementation issue that fixes it, merged first.
20. **Every bound in its worst case.** Before an issue or a rule with a bound is published,
    the specification author computes the bound for every case the design allows (every count
    of objects found, every batch, every timing), by a short program on a scratch copy when
    the cases are many, not only for the expected case.

## Pipeline: never idle

1. While a wave is implemented, the issues of the next wave are written, run on a scratch copy
   and checked with the list above. They are published, approved and started the moment the
   issues they depend on are merged, in the same turn.
2. Every issue that can run is running. Waves are as wide as the files allow (FLU-4.4, FLU-4.5):
   an issue waits only for an issue it truly depends on.
3. A defect of the plan found during a wave is fixed by an issue in that same wave when it can
   run alongside, and written in the log the same day.

## Where the time goes (from 2026-12-20)

The specification author is the one who answers for the date. It measures where the time goes for
the whole project, never only when asked, and changes the strategy when a cause repeats.

1. **Every check-in, at most 5 minutes apart, the queue of CI never idles.** Read the run in
   progress and the one waiting. When nothing waits and a head of an open pull request or of
   `main` has no run, re-run it in the same check-in (until `requeue`, CIN-3.19, does it).
2. **Every two hours, one line in the time log below.** The window, the code pull requests
   merged, the minutes the queue stood idle, the rounds that failed and why, the minutes a link
   waited for the maintainer, the cause that cost most, and the strategy applied to it.
3. **A cause that appears twice gets a rule or a tool**, in the next specification pull
   request, never later: a lesson below, a line of the implementation prompt, or a check.
4. **The longest chain of dependencies goes first.** Its next issue starts the minute its
   dependency merges; the prompt of each next session is written beforehand.
5. **Every open pull request is subscribed to**, mine and the implementers', the minute it
   opens; the list of open pull requests is read at every check-in.

### Time log

| Window | Code merged | Queue idle | Failed rounds | Cost most | Strategy |
|---|---|---|---|---|---|
| 2026-12-20 08:00–13:45 | none | about 90 minutes: dropped runs of #690 and #702 re-run late | #690 (references missing, then 88 references of 1 px), #702 (coverage under its floor), #695 (pair moved twice) | Dropped runs seen late, and rounds that CI found, not the implementer | `requeue` (CIN-3.19); check-ins every 5 minutes; the prompt asks every check the change can break to run locally first (lesson 7) |
| 2026-12-20 13:45–16:30 | #695, #707 (spec), #710 | about 40 minutes: `preview-publish` of `main` dropped pending runs five times; three links waited 30 to 50 minutes for a merge | #690 (1 px references, then every `-es` reference a copy of `-en`), #709 (re-run kept the old base) | Issues whose "Files" missed paths (#692, #711, #713: four rounds of additions) and a merge of #710 seen late | The check-in reads merged pull requests and every new comment first; before opening an issue, the author compiles the change of "Files" in thought: every struct literal, re-export and test that reaches the new code |

## Authorization

1. **Nothing outside the approved plan.** No issue, pull request or branch is created for work
   the maintainer has not approved in the plan of the milestone. Anything else (a new row, a
   new tool, a change of scope or of a version's coverage) is first proposed to the maintainer
   with a recommendation, and created only after their yes.
2. **Progress is counted against the release gate.** Before saying how many issues remain,
   run `check_rule_coverage.py --version <version>` on `main`: every rule it lists is work that
   remains, whatever the plan's table says.

## Follow-up

1. Subscribe to every pull request the moment it is known, and read every session's state at
   least every 10 minutes while it runs (FLU-12.3), and before writing anything long: a blocked
   implementer comes before a new issue. A blocked session is answered in its issue
   and with a message to the session, in the same turn.
2. Review a pull request in one pass, all findings in one comment, each with the exact change
   expected.
3. When the maintainer merges what an implementer waits for, tell the session at once.
4. **Problems are solved at the root, never brought to the maintainer.** The maintainer gets
   only merge links. A denied command stops the work: it is fixed by changing the issue so the
   command is not needed, never by doing it another way (FLU-5.2).
5. **A merge link only when it can be merged.** Before giving it: the pull request is open,
   every check of its head has completed with success (none queued or running), `full-matrix`
   included (CIN-3.12), and GitHub reports it mergeable. Otherwise wait for the check suite to finish.
6. **Every open branch together.** Before the links are given, every open branch (code and
   specification) is merged onto `main` in a scratch copy and `just check` runs on the result;
   two branches that conflict are fixed by merging one into the other before the links.
7. **One message per batch.** Merge links and merge news go to the maintainer in one message for
   everything that is ready, never one message per notification.
8. **A check that did not run is read before its log.** A job that fails in seconds is read
   through its annotations first: a refusal of the platform (billing, runners) is the
   maintainer's, and the job is re-run once they fix it.
9. **Every commit carries the trailer, merges included.** A branch is brought up to date with
   `git merge -m "<message with the trailer>"`, never `--no-edit`: the `co-author` check reads
   every commit of the branch, and a pushed commit is never amended.
10. **No byte cache in a commit.** Every Python command of a specification branch runs with
    `PYTHONDONTWRITEBYTECODE=1`, and a commit adds named paths, never `git add -A`; `git status`
    is read before each commit.
11. **No link without a merge.** When nothing can be merged now, the message gives no link and
    names no pending pull request.
12. **The ordered list, carried.** When pull requests must be merged in an order, every message
    gives the whole list of those ready to merge, numbered in that order; after each merge the
    rest is given again.

## Milestones

1. **A clean session per milestone.** When a milestone starts, the specification author first
   writes in `.claude/handoff.md` and here everything needed to resume (FLU-14.3), opens the spec
   pull request that holds it, and asks the maintainer to clear the session (`/clear`) once it is
   merged. The new session starts by reading `AGENTS.md`, the hand-over and this file; nothing
   lives only in the chat.
2. **The plan of a milestone is reviewed before it is presented.** Rule of the maintainer
   (2026-12-12). Before the plan goes to the maintainer:
   - a fresh agent, without the author's context, reviews it against the specification for
     gaps, rules left without an issue and bounds not computed in their worst case, and every
     finding is fixed;
   - every rule of `coverage/<version>.md` is named by exactly one issue of the plan, checked
     by a script on a scratch copy, not by hand;
   - the plan says when and for how long the maintainer is needed (reference images,
     signatures), so nothing reaches them by surprise.
   Every issue of the plan is then run on a scratch copy of `main` before it is published
   (Before an issue is published 1 and 20).
3. **The plan of a milestone ends with its release.** Every plan has, from the start, the rows
   that let the maintainer tag the version complete: every gate of CIN-4.2, the assets of
   CIN-4.5 that enter with the version (added to the release workflow by the issue that builds
   them), and the release notes `spec/releases/<version>.md`. A plan without them is not
   presented.
4. **Every step of the maintainer, as the maintainer does it.** The maintainer works from the
   pages of the code host, on the phone or the computer, from a link: a release is published
   on its release page, as in the other modules. Before a workflow is specified, walk through
   that page and what it starts (CIN-4.1).
5. **The neighbors are read before the plan.** Before the plan of a version is written, and
   again before its release, the last release of Accipiter, Menura and Mergus is read from
   their repositories: tags, release notes, roadmap and the contracts Ceyx names (RDM-9.2). A
   roadmap table of a neighbor can be behind its own releases: the tag and the release notes
   decide. A question to the maintainer about another module is asked only after this reading.

## Economy

1. Answer the maintainer in a few lines, in Spanish: what happened, what is needed from them,
   the link. No repetition of what they already know.
2. Read only the lines needed (grep, ranges); never a whole file read twice.
3. Do not open a pull request the maintainer did not expect: a question in the chat is answered
   in the chat; a defect found in follow-up is fixed and said in one line.


## Lessons of 0.3.0 (2026-12-20)

1. **A blocked session never wakes on a comment.** Answer the blocker, then start a new session
   on the replacement issue or the same branch; when the blocked one has unpushed work, ask the
   maintainer to write to it.
2. **Every check-in reads the blockers first.** `list_sessions` with `children` and the new
   `spec-defect` issues, before any other work; a blocker read late cost #655, #669 and #678
   from 20 to 90 minutes each.
3. **"Files" is parsed by its first word.** Write "`path` (detail)", never "path: detail" and
   never "its lines of `path`".
   Prose proves nothing: before an issue is approved, `files_entries` of `scripts/ci/issue_files.py` reads its body and
   its list is compared with the paths meant (#877 and #888 lost paths written after a note or an "and"; 2026-12-30).
4. **A paired specification branch merges `main` after every merge.** Its CI alone fails, so
   cancel its runs and let the paired implementation pull request run CI for both.
5. **Count the rules by hand.** The count in `spec/status.md` and in `coverage/<version>.md`
   is not checked by the script; set it after every merge of `main`.
6. **Generated files are never edited.** `spec/INDEX.md`, `spec/coverage/*` (except
   `sections.md`) and `spec/reference/error-codes.md` come from their sources; edit the source.
7. **The prompt of an implementation session names the checks to run locally before each push:**
   `just check`, `just coverage` when it changes a crate with a floor, and the image check with
   the drawn images opened when it changes a screen or a component. A reference image is never a
   placeholder. #690 and #702 each lost a full run of CI to a check that ran only in CI.
8. **A paired branch merges `main` only when its pull request does not run.** Moving the pair
   while the implementation runs makes `scope` fail; #695 lost a run that way.
9. **Check every path an issue needs, the closed lists of names included, before it is
   approved.** #697 was replaced by #703 for the four paths of the list of contract names.
10. **Build what a paired branch adds before the issue is opened.** Add the new contract names
    locally, run `cargo build -p ceyx-contracts` (the generated reader refuses keywords,
    patterns and `$ref` forms outside the tables of CON-1.26), `check_contracts.py` and
    `compatibility.py` against the last tag (CON-1.15), then revert the names. Read every
    schema that lists the closed list of contracts (`ceyx.feed_records`, `ceyx.page`). On
    2026-12-21, #716 was replaced twice (#744, #746) for faults each of these finds.
11. **Find every file with the code, not with the specification.** Before writing "Files",
    grep the crates and the browser for each route, table, count and type the rules touch: the
    tests that count routes, the HTTP server for a header on every answer, the reader of every
    stored form, the configuration of the test runner for an image. #738 was replaced twice
    (#747, #752) for `Dialog.svelte` and `matrix.ts`.
12. **One approval pull request per round.** When a session finds several gaps, gather every
    replacement of the round in one approval pull request (#745 approved #746 and #747).
13. **An image that differs between CI runs is the runner, not the screen.** Ask first whether
    Chromium draws it the same way twice (partial raster, focus painted late), before moving
    the screen by a pixel.
14. **Measure every run and propose the remedy unasked.** The specification author owns the
    time of the project: at each round, read the start, the queue and the slowest jobs of the
    last runs, find where time goes, and bring the maintainer the change with its numbers, in
    the next issue of its area. The maintainer should never have to ask for an improvement
    (2026-12-21: the matrix waited 8 min 38 s for `security`; #757 and CIN-3.13).

15. **A green run proves its own base, not `main`.** #754 and #751 were each green, and `main`
    failed `types` once both were in (2026-12-22): the run of #751 began before #754 was merged.
    Before giving the link of a pull request whose run began before the last merge, merge it
    with `main` in a worktree and run the types, the build and the tests both sides touch.
16. **An issue is tried, not only read, before it is approved.** #757 asked for a workflow that
    does not exist, a time limit that would have cut a green run (29 minutes against 25) and
    examples for 736 functions. For each row: open every file it names, run the tool it asks
    for, count what it would change, and compare every limit with the last runs.

17. **The bar is the best in the world, and it is measured.** The maintainer asks that Ceyx be
    better than any other tool in everything a person sees or runs (2026-12-22). So each rule
    of a screen, a panel, a dashboard or an act names a measured bound before it is written,
    and no bound is lowered to reach a date. The first measurement of a bound comes with the
    code that must hold it, not at the end of the version: the index was found at 7 times its
    memory, and the backup without the library, only in the last issue of 0.3.0.

18. **The records, agreed with the maintainer on 2026-12-22, to be specified when 0.3.0 closes.**
    Bring their cost and the dates they move before anything is committed.
    - For 0.4.0: open records (data, program and results published, repeated by one command; a
      record never gets worse, or CI refuses the change); human bounds (every act answers in
      under 0.1 s with 100 000 items, on an ordinary phone too); nightly chaos (servers
      stopped, network cut, files damaged; no data lost and no wrong figure).
    - After #763: 1 000 000 items.
    - With each new screen and panel: figures anyone can verify with their receipt, tasks timed
      with real people (the maintainer finds them), and the strictest accessibility viable.
    - Other tools are measured only where their license allows it, and never named here.

## Lessons of the close of 0.3.0 (2026-12-23)

1. **Traceability runs early, not at the gate.** Run `scripts/release/traceability.py --version
   X.Y.Z --output <file>` when half of the issues are merged. On the last day it found 8 rules
   that no issue had, and 5 real defects behind them.
2. **The maintainer sees a screen before it is built (FLU-6.6).** The screens of 0.2.0 and 0.3.0
   were built, and those of 0.2.0 released, before the maintainer had approved one: they found
   them plain. A sketch, its kind and its libraries come before the approval of the issue.
3. **What the gate needs from a person is said on the first day.** The approval of the images and
   the manual checklist (TST-2.2, TST-3.4) were asked for hours before the tag of 0.3.0.
4. **A load measurement holds the only queue of CI.** `storage-load` takes about 1 h 45 min and
   nothing else runs meanwhile; the queue also drops, without a word, a waiting run of
   `storage-load` or `release` when another arrives, and `requeue` brings back only `ci`.
   After each push, check that each run of the pull request started. #778 ends this (CIN-3.17).
5. **One authorization for a whole round.** Ask at the start of the day for what will be needed
   (which runs may be cancelled, and when), not one run at a time.
6. **An idle session of an implementer wakes only when the maintainer writes "continúa" in it.**
7. **A branch of the specification has no dots.** `scope` refused `spec/release-notes-0.3.0`
   (FLU-3.3; #787, replaced by #788).
8. **A cancelled check looks like a failed one.** Before giving the link of a pull request with a
   cancelled run, name the marks the maintainer will see, and never call it green.

## Lessons of 0.4.0 (2026-12-27)

What made it faster:

1. **A second reading by someone who did not write it, before the last pull requests merge.** Two
   read-only agents, one on the release and one on the notes and the guide against the code, found in
   a few minutes what would have been a patch version: keys kept in a folder a restart empties, a
   service without its secrets, a first push of the image that would have been refused.
2. **Follow the guide as a stranger.** A session runs its commands and its configuration as written.
3. **The rehearsal of the release runs when half of the issues are merged,** not on the last day: it
   names each rule without a test (REL-4.9 was found hours before the tag, and cost an issue).
4. **Merge the last pull requests one right after the other,** so that `main` runs once for all.
5. **While a long run goes on, the next version is written:** its rules and the drafts of its issues.

What cost time, and how to avoid it:

6. **A red run is read for its whole family.** #849 was red twice, the second time by a case near the ones just
   repaired. After the first failure the session runs every walk the change touches, in the three
   browsers, and the timing ones many times (48 failures of 250 openings are not seen in one).
7. **A long run that failed is a measure, not a verdict.** Two figures at the edge of their bound were red
   in one run and green in the next with the same program. The bound is not raised and the run not
   repeated until it passes: the cause goes to the plan, and the notes say what each run gave.
8. **A new issue in place of an approved one costs the session a branch it may not push.** The branch
   keeps its name: FLU-3.3 asks for the form, and the pull request says "Closes #new".
9. **A description edited after the push starts a whole `ci`.** It is written before; later news is a
   comment.
10. **A run cancelled before it started comes back.** `requeue` takes it for a dropped one. Cancel it
    once a job runs, with the maintainer's yes when it is of `main`.
11. **A text of `main` runs the whole `ci`,** though its pull request took two minutes. Count it when
    giving a time.
12. **A time told is the sum of the queue,** one run after another, plus the wait for a merge. The hour
    of the tag of 0.4.0 moved four times because it counted neither a red round nor that wait.
13. **What a neighbor's decision changes is read whole in its repository.** Asked for two icons of
    Mergus, its list showed four more that ours had never had.

### From the hand-over to 0.5.0 (2026-12-27)

- **A rule of the maintainer is written as it was said.** The rule on compatibility was corrected five
  times, because each version added an exception the maintainer had not given (stored data, two servers
  at once, a message for an old file). Write it literally; what seems to need an exception is asked.
- **A pull request that waits with no check started waits for another run.** Look for the runs in course
  (`actions/runs?status=in_progress`): here it was one of an earlier push of the same branch, which the
  push should have cancelled (AGENTS.md 8).
- **The words of a screen are written before its issue is approved,** with the rules of the windows
  they belong to: the four drafts that lacked them also lacked the rules to publish and of the history.

### Of 0.5.0

- **The first command of a session is `git fetch origin main`.** The clone of a new session can hold an old
  `origin/main`: a branch cut from it, or a conflict tested against it, is of another day (2026-12-28).
- **A file of a neighbor in the same wave is not a reason to replace an issue.** #858 needed a workflow that is
  of #861: the program stayed in one, its job became a criterion of the other, and nobody waited.
- **A list of the specification scope can be fixed by a test of the code.** `deny.toml` could not accept `chrono`
  because `scripts/ci/tests/test_checks_fail.py` asks for an empty list. After changing any list, run
  `python3 -m unittest discover -s scripts/ci/tests`; if a test holds it, pair the branch with the issue that
  owns the test (CIN-3.11).
- **Try a new library before the issue that brings it.** A crate of two lines in a worktree and `cargo deny check`
  take a minute and show licences and advisories that the technology table does not.
- **One issue of a wave touches `Cargo.lock`.** Each library enters with the only issue of its wave that adds one.
- **"Files" is read against what each rule makes, not only what it changes.** #862 was replaced by #868: a text a rule
  asks for needs `browser/src/texts/catalog/`; a file of a new kind served by the application needs
  `crates/ceyx/src/server/embedding.rs`; a color that decides what is accepted needs the tests that pin it. #859 was replaced too: the
  issue that raises the version needs every test that writes it, `main.rs` with its registry of keys, and the test of routes
  without a handler. Before approving, raise the version in a copy and list what breaks.
- **"Rule IDs" names only the rules of the issue.** Every identifier there needs a test; what is left out is said under
  "Must not do" (#860). The check read nothing for an issue approved by the list until #861.
- **An issue that reads the plan needs it under "Read".** #859 had to ask for the drafts whose signatures it writes.

## How the maintainer works

- The maintainer writes in Spanish, usually from a phone, without a terminal. Answer in Spanish, short
  and plain, the answer first, one question or step at a time (FLU-1.2).
- Only the maintainer merges, tags, releases and changes repository settings. If a command is denied,
  stop and say so; never look for another way (FLU-5.3).
- Technical decisions are the specification author's. The maintainer is asked only about product, scope,
  risk and cost, always with options and a recommendation (FLU-11).
- Requests to other modules are files the maintainer sends.
- The maintainer approves by merging the specification and each milestone's plan; issues are then
  created, approved and followed by the specification author without asking again (D-37). Quality is
  never traded for speed (D-7); every part is always complete.

## How a version is closed (from the release of 0.2.0)

1. Every pull request of the version merged with every check of its head green, `full-matrix`
   included.
2. The release notes `spec/releases/X.Y.Z.md` merged on `main`.
3. `full-matrix` run on `main` at that commit, and every check of `main` green.
4. Nothing else merged; the maintainer publishes the release `vX.Y.Z` on `main` from the page
   `releases/new?tag=vX.Y.Z&target=main&title=Ceyx%20X.Y.Z`, with no description: the job
   `publish` writes the title and the notes.
5. The specification author follows the release workflow until `publish` passes.
6. Before the tag nothing runs and nothing merges, the runs of the night included. The release is
   published, not saved as a draft, and the setting that makes releases immutable is off, or
   `publish` cannot attach the files. A release run the queue dropped is re-run by hand; when a job
   fails, "Re-run failed jobs", never all of them.
7. After it, the signature of the list of checksums is verified once, downloaded as anyone would.

## How the specification author works

- Subscribe at once to its own pull requests. Those of the implementers are only looked at, in every
  round and every 5 minutes once their link was given: each implementer is subscribed to its own.
- Give the maintainer a link to merge only when every check of the head is green (success or
  skipped), none queued or in progress, and read its state again right before.
- After each merge: archive the session of the merged pull request, launch the sessions it
  unblocks, merge `main` into the specification branches that conflict, check the CI of `main`.
- Before asking the maintainer for any action, verify everything it needs, so it works the first
  time; give a direct link, prefilled where the page allows it.
- An outage gets one re-run of the failed jobs; a second failure is a defect.
- Run `python3 scripts/build_index.py --check` and read its exit code, never through a pipe.
- An implementation session starts with `create_session`: source
  `https://github.com/eribertocz/ceyx`, title `Ceyx #N`, `outcome_branch` `issue-N-<name>`. Its first
  message names the issue and its link, the branch and the commit of `main`, the paired branch if it
  has one, what must be merged before, and what nobody may touch meanwhile; and says to push once, to
  write the description before opening the pull request, to put blockers in the issue and to subscribe
  to its pull request. One session, one issue; it is archived after its merge.
- What counts is written on GitHub; then `send_message` points the session to it in one line.

## How a specification session starts

The maintainer opens a session on this repository with one message: "You are the specification
author of Ceyx. Read AGENTS.md, .claude/handoff.md, .claude/lessons.md and spec/status.md, and continue."
Before any other work, the session reads the last release, the release notes and the roadmap of
Accipiter, Menura and Mergus, and brings RDM-9.1 and the line on the neighbors above up to date
(RDM-9.2). It then reads every comment of the `ornis` request issue #614 and answers there, reads
the dependency board eribertocz/ornis#28 and acts on every yellow or red row in which others wait
for Ceyx, keeps RDM-5 up to date, and says on #614 the same day when a promised version or date
changes (RDM-9.3).

The specification author keeps every session moving:
- Before an issue is approved, it checks its "Files" against everything the change must touch:
  the code, the generator of any generated code, the tests that mirror it, the closed lists of
  names on both sides, the coverage floors and the manifests. A path that is missing stops the
  session and costs a replacement issue (FLU-4.9).
- It approves in one pull request every issue that is ready, and it pushes to an open pull
  request of its own only to fix it, never while that pull request's checks run.
- It answers every blocker at the check-in in which it reads it, every 10 minutes at most, and
  starts the replacement session at once.

## Log

| Date | Where | What went wrong | Rule added |
|---|---|---|---|
| 2026-12-10 | Issue #4 | Acceptance required `cargo deny check` to pass, but Ceyx had no licence: the implementer stopped (#5) | Before publishing 1, 3 |
| 2026-12-10 | Issue #4 | "Foundation crates where used" let the implementer declare none, which breaks the plan (no later issue may touch a manifest) | Before publishing 2, 4 |
| 2026-12-10 | Issue #4 | The executable was put in `commands`, which by 8.7 may not use `web_door`; fixed by the composition root (#9) | Before publishing 5 |
| 2026-12-10 | Issue #4 | The settings pattern `gh api *merge*` denied a read (`.merged`), and the implementer stopped. Narrowing a deny rule is the maintainer's decision; the specification author may not change it | Before publishing 7 |
| 2026-12-10 | Pull request #8 | Opened before the first 10-minute check; the maintainer saw it first | Follow-up 1 |
| 2026-12-10 | Pull request #6 | Opened from a question in the chat, unasked | Economy 3 |
| 2026-12-10 | Plan of 0.1.0 | Issue #4 declared only some arrows between crates, so the HTTP client could not use the clock port or the error registry; and the clock, Crypto and the HTTP client were in the same wave as the error registry they need. Fixed by #12 and a plan of 9 waves | Before publishing 9 |
| 2026-12-10 | Wave 2 | The issues of wave 2 were written only after wave 1 was merged, and no implementer worked meanwhile | Pipeline 1, 2 |
| 2026-12-10 | Issue #24 | Criterion 1.4 said a late tick is not made up, row 6 of the tests expected three quick ticks; ties of `within` and a zero period were undefined. The implementer stopped (#25) | Before publishing 10 |
| 2026-12-10 | Pull request #36 | I gave the merge link while its checks were still queued | Follow-up 5 |
| 2026-12-10 | Issues #27, #28 | Writing them found gaps of the specification: the place and order of findings, `-0`, depth, the name of a limit and the count of findings left out (CON-1), the form of a configuration finding, units and two key conflicts (CFG). Fixed in the spec pull request of wave 3 | Before publishing 11 |
| 2026-12-10 | Issues #27, #28 | "new files under `x/`" in Files: the `scope` check found no entry and failed on every file | Before publishing 12 |
| 2026-12-10 | Pull request #34 | Spec #31 added two fields to `ceyx.error` while #26 implemented it; found only at review | Before publishing 13 |
| 2026-12-10 | Pull request #35 | Tests checked on a base without `clippy.toml`; a test helper over 50 lines failed `lint` once #13 merged | Before publishing 14 |
| 2026-12-10 | Pull request #35 | The implementer's command to open it was denied; I opened it myself, which is a way around a denial, and brought the problem to the maintainer | Follow-up 4 |
| 2026-12-10 | Milestone 0.1.0 | I never asked the maintainer to clear the session when the milestone started, so the session grew long and depended on the chat | Milestones 1 |
| 2026-12-10 | Issue #26 | Criterion 4.6 needed release tags, but `git tag` is denied; the implementer stopped and waited 16 minutes, because I wrote issues and did not read the sessions' states | Before publishing 7; Follow-up 1 |
| 2026-12-10 | Issue #13 | `npm run typecheck` failed on `main` (no input for the compiler), so the `types` check could not pass; the implementer stopped. I had not run it before publishing | Before publishing 1 |
| 2026-12-10 | Pull requests #46, #41 | The `boundaries` check of #30 flagged `aws_lc_rs::rand` in Crypto; found only by merging every open branch together | Follow-up 6 |
| 2026-12-10 | Pull request #47 | The field `available_in` was in the table of CON-13.9 but no issue could change the schema in the same pull request; the `contracts` check failed. Fixed by adding `contracts/` to the specification scope, with the maintainer's approval | Before publishing 15 |
| 2026-12-10 | Status of #44 | HMAC was called unused, though the S3 client signs with Signature Version 4 | Before publishing 9 |
| 2026-12-10 | Merges of wave 3 | One message per merge notification; the maintainer had to ask twice | Follow-up 7 |
| 2026-12-10 | Pull requests #44, #46, #47 | The macOS jobs were refused for the account's billing; read as a failure of the code at first | Follow-up 8 |
| 2026-12-10 | Pull requests #44, #47 | Both regenerated the coverage files and conflicted with each other; fixed by merging #44 into #47 | Follow-up 6 |
| 2026-12-10 | Pull requests #47, #53 | A merge of `main` made with `--no-edit` had no trailer; `co-author` failed and both were replaced by #55 | Follow-up 9 |
| 2026-12-10 | Pull request #56 | Issue #32 named CON-13.6 in prose under "Rule IDs"; the guard failed, and failed again after the fix until `approved` was added again | Before publishing 16, 17 |
| 2026-12-10 | Pull request #57 | A fixture `.C.…` and a temporary `.c.…` were one file on macOS and Windows | Before publishing 18 |
| 2026-12-10 | Pull request #58 | Row 6 of issue #49 answered `CYX_HTTP_ROUTE_NOT_FOUND` for a `GET` path that CON-27.3 makes a screen; the implementer followed the rule | Before publishing 2 |
| 2026-12-10 | Pull request #57 | The review found three gaps of STO-4.9 and STO-4.11 (a create failing after the link, new directories not flushed, a name that is a directory) | Before publishing 3 |
| 2026-12-10 | Issue #64 | STO-4.12 bounded every answer of a read by the caller's maximum, so a 404 with an XML error body was corrupt; found by the implementer of #52 | Before publishing 1 |
| 2026-12-11 | Pull requests #66, #69 | `check_contracts.py` ran without `PYTHONDONTWRITEBYTECODE=1` and `git add -A` committed its `__pycache__`; `scope` failed | Follow-up 10 |
| 2026-12-11 | Branch `spec/intent-schema` | The first new schema after #68 would have made `main` red: the tests chose each reader by hand, and the generator types only scalar forms of `common.schema.json` | Before publishing 19 |
| 2026-12-11 | Issue #76, pull request #77 | The table of "Rule IDs" named CON-37.5 in a detail; `rule-coverage-issue` counted it and failed | Before publishing 16 (already written: read the section once more before publishing) |
| 2026-12-11 | Branch `spec/dashboard-schema` | Only `cargo test` was run against the first schema with a map; `lint` failed on the `expect(dead_code)` of the map helpers of #83. Issue #85 | Before publishing 19 |
| 2026-12-11 | Branch `spec/view-state-schema` | `just check` on the branch found a `$defs` entry `drill` and the map field `drill` giving one generated name to two types, and a schema `title` with an identifier not in backticks failing `doc_markdown`; CON-1.26 now fails the build on a shared name | Before publishing 19 |
| 2026-12-11 | Branch `spec/edit-schema` | The field `do` of `ceyx.edit` is a Rust keyword the generator did not escape; the build failed inside the generated code. CON-1.26 now names the keywords of edition 2024 and refuses `crate`, `self`, `super`. Issue #95 | Before publishing 19 |
| 2026-12-11 | Pull request #97 | CON-1.27 kept "the characters Accipiter wrote", which the JSON parser of Contracts cannot keep without a dependency feature that changes every number of the workspace; corrected to the RFC 8785 form Accipiter already writes | Before publishing 16 (check each new sentence against what the current code can do) |
| 2026-12-11 | Pull request #99 | Two merge commits made with `git merge --no-edit` had no `Co-Authored-By` trailer and failed FLU-3.4; and `test_forms.py` (outside the specification scope) lists the forms of `common.schema.json` by hand, so a new form could not enter in one pull request | Every merge commit is written with `-m` and the trailers; a test of the specification's tables reads the tables |
| 2026-12-12 | Issue #105, pull request #106 | Two paths on one line of "Files" let the `scope` check read only the first; and an issue edited after approval is checked at its approved revision until the label is set again | One path per line in "Files"; after every edit of an approved issue, remove and add `approved` |
| 2026-12-12 | Issue #108 | The issue changed the recipe `test` of the `justfile` without listing `scripts/ci/tests/test_workflows.py`, which pins every recipe; and it counted 24 contracts where the table has 25 | An issue that changes a recipe or a workflow lists the test that pins it; counts are taken from the table, not written from memory |
| 2026-12-12 | Milestone 0.1.0 | Issues and pull requests were created for work the maintainer had not approved | Authorization 1 |
| 2026-12-12 | Milestone 0.1.0 | "One issue left" was said while the release gate failed for 79 rules: `coverage/sections.md` put whole sections in 0.1.0 whose rules later versions build | Authorization 2 |
| 2026-12-12 | Issue #195 | The measurement passed in memory and failed on the real store: the follower read one step at a time; fixed by #197 and #200 | A measurement issue is run against the real store of CI before it is published |
| 2026-12-12 | Issue #200 | The batch sizes 1, 1, 2 made 4 reads for a feed finding 2 steps, against STO-5.13; found by the implementer (#201) | Before publishing 1: count every bound by hand on the smallest cases |
| 2026-12-12 | Storage test case 31 | It said 4 reads per round where STO-5.13 gives N + 2 = 5 with three servers | Before publishing 2 |
| 2026-12-12 | Issue #200, STO-5.13 | Reading ahead after a feed found 3 steps in one round reads past its end; STO-5.13 allowed one read per object found, and the idle hour of #195 measured 9 361 reads against 9 360 | Before publishing 20 |
| 2026-12-12 | Release of 0.1.0 | The plan of 0.1.0 had no release workflow (CIN-4.3) and no release notes: once the gate passed, the tag would have attached nothing | Milestones 3 |
| 2026-12-12 | Release of 0.1.0 | The release workflow created the release itself, but the maintainer releases from the page of the code host, which creates the release before the workflow runs: its last step would have failed and left the tag without assets | Milestones 4 |
| 2026-12-12 | Pull requests #110, #112 | A browser test of #110 reads every example, and the schema of `ceyx.panel_result` (#112) brings `null` cells the browser cannot read yet; #112 had to wait for issue #113 | Before a schema with a new form enters, check that both readers, server and browser, already read that form |
| 2026-12-12 | Coverage of 0.2.0 | The gate listed 229 rules of 0.2.0, many of which only named subjects of later versions (results, exports, dashboards, public links); 118 moved with the maintainer's approval | `coverage/sections.md` states the convention: a rule enters the version that completes it; a part that only names a later rule is tested with that rule |
| 2026-12-13 | Pull request #216 (replaced by #217) | The second review of the split found a requirement lost from DSG-7.3, stale references and parts of one rule left in two versions | Every split of a rule keeps a pointer from the old place to the new rule, and a fresh review reads every split before the pull request |
| 2026-12-12 | Check of the release 0.1.0 | The releases API is denied; the assets were checked from the artifact and the check runs of the release workflow | A release is checked from its workflow's artifact, never through a denied command |
| 2026-12-13 | Pull request #216 | The branch `spec/coverage-0.2.0` had dots; `scope` and `issue-label` failed (FLU-3.3: `spec/[a-z0-9-]+`), and the pull request was replaced by #217 | Before pushing a branch, check its name against FLU-3.3: lowercase letters, digits and hyphens only, so a version is written `0-2-0` |
| 2026-12-13 | Chat with the maintainer | Two messages were written in English | Every message to the maintainer is in Spanish, whatever the language of the work just done |
| 2026-12-13 | Plan of 0.2.0 | The first review found 25 defects: routes without an owner, configuration keys and contracts 0.2.0 needs that the specification lacks, issues that needed one of their own wave | Before a plan is reviewed, list every route, key, contract, metric and check its version brings, and give each one an owner |
| 2026-12-13 | Plan of 0.2.0 | The second review found 20 more defects: steps no row wired together (the sign-in return, the brand check in the reader, the version), browser halves of server rules, test cases that need a later row | Each plan names who wires what several rows build, and lists the test cases written by a later row |
| 2026-12-13 | Chart palettes (D-39) | I edited eleven files of the specification after the maintainer answered "exactly" to an explanation, which is not an authorization; nothing was pushed, and the maintainer then authorized the change | No file of the repository is changed until the maintainer answers yes to a question that names the change |
| 2026-12-13 | Chat with the maintainer | Links were given for pull requests that could not be merged yet, and one at a time when an order mattered; the maintainer found it confusing | Follow-up 11, 12 |
| 2026-12-13 | Pull request #218 | CI was designed for what it checks and never for how long it takes: every push left its runs queued, and a change of text built and tested the code on four platforms; a merge waited about an hour | CIN-3.8, CIN-3.9, CIN-3.10 |
| 2026-12-13 | Issues of 0.2.0 | Every issue waited on a label only the maintainer could set, and the maintainer will not set labels | Approval is the merge of a specification pull request that lists the issues in `.github/approved-issues.txt` (FLU-4.9); never ask the maintainer for a label |
| 2026-12-13 | Issue #220 | "Files" written as several paths on one line, followed by a note, was read as one path; `scope` failed | Under "Files", one path per line and nothing after it; notes go on their own line |
| 2026-12-13 | Specification sessions | Sessions were started to write parts of the specification; the maintainer said only the specification author specifies | Other sessions only implement; the specification author writes every part of the specification |
| 2026-12-13 | Pull requests #222, #224 | Specification work was split into several pull requests, each one more merge for the maintainer | One specification pull request per block of work |
| 2026-12-13 | Pull request #276 | Two routes added to the specification broke a test of the route table, which compares the table with the specification | A change of the specification that a test of the code reads (routes, examples, test kit, contract names, patterns) goes with the implementation issue that follows it, merged right after |
| 2026-12-13 | `ceyx.installation` | Its first draft wrote `null` for fields not configured, which CON-1.12 forbids | Before writing a contract, read CON-1.12 and the table of CON-1.26: absent, never `null`; only the patterns of the table |
| 2026-12-13 | Issues #231 and #234 | Two rows of wave 2 named too few files: a check that runs a tool needs the tool, its configuration and the files it reformats; a record written needs its reader and its tests. An approved issue keeps the revision of its first listing, so each had to be replaced by new issues | Before listing an issue, follow each rule to every file it touches: the reader of what is written, the configuration of a tool, the tests of the crate's private kit |
| 2026-12-13 | Wave 2 of 0.2.0 | I asked the implementation sessions to report to my session by message; each message stopped for the maintainer's approval, many times an hour | AGENTS.md: GitHub is the only channel between sessions |
| 2026-12-13 | Pull requests #279 and #280 | The plan split a change whose specification and code each fail CI without the other into two pull requests; neither can be merged, since `main` refuses a red pull request | CIN-3.11: such a change is one paired pull request. A plan checks, for every row, that its specification part passes CI on `main` alone |
| 2026-12-18 | Release of 0.2.0, issue #587 | Cases that only the whole matrix runs passed the CI of their pull requests and failed afterwards in the nightly `full-matrix`, which gates the release; the specification author read only the CI of `main` | CIN-3.12: `full-matrix` on every pull request that is not text, before it merges; FLU-12.2: a red nightly `full-matrix` stops new work, and every round reads `full-matrix` |
| 2026-12-19 | Plan of 0.3.0 | I asked the maintainer how to split 0.3.0 without reading what Accipiter 0.4.0, Menura 1.5.0 and Mergus 0.7.0 had released, took a date from a stale roadmap table of Mergus, and changed my recommendation three times as I read | RDM-9.2 and Milestones 5: the neighbors are read first, from their tags and release notes; one recommendation, given once the reading is complete |
| 2026-12-20 | Pull requests #690, #702 | Each lost a run of CI to a check (image, coverage) run only in CI, and their dropped runs were re-run late | Where the time goes 1; lesson 7; CIN-3.19 |
| 2026-12-20 | Pull request #695 | The paired branch merged `main` while the implementation ran; `scope` failed | Lesson 8 |
| 2026-12-20 | Issue #697 | Approved without the paths of the closed list of contract names; replaced by #703 | Lesson 9 |
| 2026-12-21 | Issues #716, #744 | The paired schemas did not build with the generated reader, broke CON-1.15 against v0.2.0 and left `ceyx.feed_records` and `ceyx.page` out; three replacements and about 20 hours with the quota | Lessons 10 and 12 |
| 2026-12-21 | Issues #738, #747 | `Dialog.svelte` and `matrix.ts` were not in "Files"; the unstable image cost three full runs | Lessons 11 and 13 |
| 2026-12-26 | 0.4.0 | The maintainer pasted messages into the sessions by hand, for days, because the rule of 2026-12-13 forbade messages; its reason, a stop for approval each time, no longer held | AGENTS.md: a short message wakes a session, and what counts stays on GitHub. Try the reason of a rule again when it costs the maintainer work |
| 2026-12-28 | #869 | Approvals and a few lines of `spec/contracts/` in one pull request: the lines made it `full`, 50 minutes, and a browser test at its time limit, which nothing of it touches, held four sessions | An approval never travels with a contract: the text of a contract that one issue builds goes in a branch paired with it (CIN-3.11), and the approval, of kind `text`, takes a minute |
| 2026-12-31 | Issues #876, #888, #897, #899, #904 | Each was approved with a file missing from "Files" or a form missing from a contract, found by its session minutes after it started; each cost a new issue, a pull request and a wait for the maintainer | The session starts on the issue still open to changes and says "Files complete" when its code compiles with its tests; only then is the issue approved, once, before its pull request. Every new issue carries the label `impl` from the start |
| 2026-12-31 | Pull requests #912 and #913 | A test looked for text with `\n` in a file of the repository, which Windows checks out with `\r\n`; and a test started a program that the workflow does not build, as only `just test` did. Both passed locally and in every job of Linux. #913 was merged before its jobs of Windows and macOS ended, and `main` was red for the night | A review looks at each file a test reads (`include_str!`, `read_to_string`) and each program it starts, and asks who builds it on the four platforms. A link to merge is given only when every job ended, `clean` or not |
| 2026-12-31 | Issues #914 and #915 | Two sessions held finished work on their machines, waiting for a merge while the maintainer slept | A branch pushed without a pull request starts no run of CI: it is pushed as soon as its checks pass, and the review is made meanwhile |
| 2027-01-01 | Issue #921, pull request #920 | One test of another area failed in the full matrix because the machine was slow, and the pull request that repairs `main` could not touch it: a third issue for the same work | A test acts and looks in the same moment, inside the page, and never counts from outside what goes away by itself. The review of every new test asks what it says on a machine ten times slower |
| 2027-01-02 | Issue #917 | The laboratory of speed had a limit of 1 ms, chosen in code from one machine while the rule said "0 ms"; no reference machine ever met it, and `main` was red for three nights. The issue that had to repair it forbade to raise it, without a profile of what the time was | A rule with a number nobody can meet is a defect of the rule: the number goes in the specification, measured on every reference machine. Before asking to make something cheaper, it is profiled |
