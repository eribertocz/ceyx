# Lessons of the work

How the specification author works, and what each milestone taught. Read with `status.md` when a
session resumes (FLU-14.3). Every defect of an issue or of a follow-up that cost a stop, a question
or a second round is written here the day it is found, as a rule for the next issues. A rule
here never weakens the specification; it says how to apply it.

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

## Follow-up

1. Subscribe to every pull request the moment it is known, and read every session's state at
   least every 10 minutes while it runs (FLU-12.3). A blocked session is answered in its issue
   and with a message to the session, in the same turn.
2. Review a pull request in one pass, all findings in one comment, each with the exact change
   expected.
3. When the maintainer merges what an implementer waits for, tell the session at once.

## Economy

1. Answer the maintainer in a few lines, in Spanish: what happened, what is needed from them,
   the link. No repetition of what they already know.
2. Read only the lines needed (grep, ranges); never a whole file read twice.
3. Do not open a pull request the maintainer did not expect: a question in the chat is answered
   in the chat; a defect found in follow-up is fixed and said in one line.

## Log

| Date | Where | What went wrong | Rule added |
|---|---|---|---|
| 2026-12-10 | Issue #4 | Acceptance required `cargo deny check` to pass, but Ceyx had no licence: the implementer stopped (#5) | Before publishing 1, 3 |
| 2026-12-10 | Issue #4 | "Foundation crates where used" let the implementer declare none, which breaks the plan (no later issue may touch a manifest) | Before publishing 2, 4 |
| 2026-12-10 | Issue #4 | The executable was put in `commands`, which by 8.7 may not use `web_door`; fixed by the composition root (#9) | Before publishing 5 |
| 2026-12-10 | Issue #4 | The settings pattern `gh api *merge*` denied a read (`.merged`), and the implementer stopped. Narrowing a deny rule is the maintainer's decision; the specification author may not change it | Before publishing 7 |
| 2026-12-10 | Pull request #8 | Opened before the first 10-minute check; the maintainer saw it first | Follow-up 1 |
| 2026-12-10 | Pull request #6 | Opened from a question in the chat, unasked | Economy 3 |
