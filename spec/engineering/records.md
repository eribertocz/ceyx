# 26. Performance and capacity (continued): records and chaos

What Ceyx measures of itself in public, so that no version is ever worse than the best one, and
how it is broken on purpose every night. The budgets are those of
[`performance.md`](performance.md) and of STO-12; nothing here loosens one.

## PRF-8 Records

- **PRF-8.1.** **A record** is the best value a published measurement ever had. The file
  `records/records.json` holds one entry for each: its name, the rule it measures, the unit, what
  is better (`lower` or `higher`), the size and the seed of its data, the program and its
  arguments, the machine, the value, the commit and the day. `records/README.md` is written from
  it. Both are committed and in the release notes of every version.
- **PRF-8.2.** **Anybody can repeat it.** `just records` makes the data from its seed, measures
  every record on the machine it runs on and prints each value beside the published one. It needs
  nothing outside the repository and its dependencies.
- **PRF-8.3.** **A record never gets worse.** What does not depend on the load of the machine
  (requests to the store, bytes, instructions, bytes of memory held) is compared on every pull
  request by `speed-budgets` (PRF-7.2): more than 1 % worse fails. Times are compared every night
  on the runner of `storage-load`, the median of 5 runs: more than 15 % worse than the record is a
  red `main` (CIN-3.7) and stops a release (CIN-4.2). The runners are not equally fast, so
  no time is compared with one of another machine alone:
  - **The server.** The same run also measures the reference, which is the program of the commit the
    records name, on the same runner, store and data, in turns with the new one. A time fails when it
    is more than 15 % worse than that of the reference in this run.
  - **The browser.** Each run times a fixed piece of work that is not Ceyx, before and after what it
    measures, and each time is kept with the time of that work. A night allows 15 % over the record,
    multiplied by how much slower that work ran than with the record: never less than 1, and never
    more than 1.5, above which the night fails as not measured.

  The bounds of PRF-8.4 and PRF-8.5 are never multiplied. A better value, compared the same way,
  enters the file only by a pull request, and moves the reference to its commit with every time of
  the server measured again.
- **PRF-8.4.** **The records of 0.4.0**, with 100 000 items and 10 000 folders of the data of
  STO-12, of a server that holds the index:

| Record | Bound, never above |
|---|---|
| Opening a folder of 1 000 items, first page | 100 ms |
| The heaviest search of STO-12.10 | 100 ms |
| Opening a page of the activity log | 100 ms |
| Moving, renaming or sharing one item, until it is stored | 300 ms |
| Loading the index at start | STO-12 |
| Memory of the index per item | STO-12 |
| Requests to the store for each act of the library | The committed counts |
| The program ready after its start, on an empty folder | 1 s |

  A bound is the 95th percentile on the runner of `storage-load`, the store beside it.
- **PRF-8.5.** **What a person feels.** In the browser, with the same data and the processor
  slowed 4 times, as an ordinary phone, every press on every screen (UXQ-1.3) shows its first
  visible answer in at most 100 ms, and none makes a task on the main thread longer than PRF-3.26.
  Measured every night in Chromium from the trace, never in a pull request. Each control is pressed
  three times, each time on the screen opened anew. Its answer and its longest task are the middle
  ones of the three, and the screen has those of its worst control; a single press answered after
  more than 200 ms, or with a task longer than 100 ms, fails the screen by itself. Every press
  answered after more than 100 ms, and every task over 50 ms, is printed with what ran in it.
- **PRF-8.6.** A value of PRF-8.4 or PRF-8.5 the first measurement does not reach is an open
  defect of 0.4.0, never a higher bound. [to measure before 0.4.0]

## PRF-9 Chaos

- **PRF-9.1.** Every night, for 60 minutes, in the job "chaos" of `storage-load` (CIN-2.1), three servers over one store serve the acts of the
  library, of sessions and of the activity log, while a program breaks them: it kills a server
  without warning, cuts the store, makes it slow, makes it answer 5xx or lose the answer of a
  "create" that took effect, moves the clock of one server up to 10 seconds, and starts servers
  again.
- **PRF-9.2.** Every random choice comes from one seed, printed first; the same seed gives the
  same order of breakages. A night that fails names its seed.
- **PRF-9.3.** At the end, and after each breakage once the store answers: no act answered "done"
  is lost; no act is half done (STO-1.7); no one saw what they may not (PRI-8); two servers give
  the same lists; `ceyx storage check` and `ceyx activity verify` pass; every server alive is
  ready within 60 seconds.
- **PRF-9.4.** A failure is a red `main` (CIN-3.7) and stops a release (CIN-4.2). A defect found
  this way gets a test of its own, with the smallest order of breakages that shows it.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A count 2 % above its record; one 0.5 % above | `speed-budgets` fails and names the record; passes | PRF-8.3 |
| 2 | A night with a time of the server 20 % above that of the reference; the two 40 % above the record | Red `main`; passes, if within the bound | PRF-8.3 |
| 2a | A night of the browser with a time 20 % above its record; the fixed work 20 % slower too; the fixed work alone 60 % slower | Red `main`; passes; fails as not measured | PRF-8.3 |
| 2b | The program of one commit measured as the new one and as the reference, on three runners | Every time within 15 % | PRF-8.3 |
| 3 | `records.json` changed without `README.md` | The check fails | PRF-8.1 |
| 4 | A server that answers "done" before its step is stored, planted in the test | The night fails with its seed, and the same seed fails again | PRF-9.2, PRF-9.3 |
