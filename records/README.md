# Records

The best value Ceyx ever had of each thing it measures of itself (PRF-8). No version is worse
than these: a count more than 1 % worse fails its pull request; a time, or the memory of the
browser, more than 15 % worse fails the night and stops a release. A better value enters by a pull request.

Every time is the median of 5 runs, and each run of requests its 95th percentile over 100
requests, asked over HTTPS of a running server that holds the index, with its store beside it.
A count is the same on every machine. A time is not, so each is kept with that of a fixed piece of
work that is not Ceyx, and a night on a slower machine allows as much more as that work took more:
at most 1.5 times, above which the night fails as not measured. The bounds are never raised by it.
The memory of the browser holds the code it compiled, which
is not the same in every run.

To repeat them all on this machine, which prints each value beside the one published here:

    just records

This page is written from `records.json` by `python3 scripts/ci/check_records.py write-page`.

| What | Record | Bound | Data | Machine | Commit | Day |
|---|---|---|---|---|---|---|
| Opening a folder of 1 000 items, first page | 274.4 ms | 100.0 ms, not reached: #806 | 100 000 items in 10 000 folders | GitHub ubuntu-24.04, 4 cores, AMD EPYC 9V45 96-Core Processor | `061bb93` | 2026-12-23 |
| The heaviest search, first page | 123.0 ms | 100.0 ms, not reached: #806 | 100 000 items in 10 000 folders | GitHub ubuntu-24.04, 4 cores, AMD EPYC 9V45 96-Core Processor | `061bb93` | 2026-12-23 |
| Opening a page of the activity log | 228.3 ms | 100.0 ms, not reached: #806 | 100 000 items in 10 000 folders | GitHub ubuntu-24.04, 4 cores, AMD EPYC 9V45 96-Core Processor | `061bb93` | 2026-12-23 |
| Closing the day of the activity log on which the data was made | 47.8 s | — | 100 000 items in 10 000 folders | GitHub ubuntu-24.04, 4 cores, AMD EPYC 9V45 96-Core Processor | `061bb93` | 2026-12-23 |
| Renaming one item, until it is stored | 276.6 ms | 300.0 ms | 100 000 items in 10 000 folders | GitHub ubuntu-24.04, 4 cores, AMD EPYC 9V45 96-Core Processor | `061bb93` | 2026-12-23 |
| Moving one item, until it is stored | 301.7 ms | 300.0 ms, not reached: #806 | 100 000 items in 10 000 folders | GitHub ubuntu-24.04, 4 cores, AMD EPYC 9V45 96-Core Processor | `061bb93` | 2026-12-23 |
| Sharing one folder, until it is stored | 515.4 ms | 300.0 ms, not reached: #806 | 100 000 items in 10 000 folders | GitHub ubuntu-24.04, 4 cores, AMD EPYC 9V45 96-Core Processor | `061bb93` | 2026-12-23 |
| Loading the index at start, from a snapshot | 9.4 s | 30.0 s | 100 000 items in 10 000 folders | GitHub ubuntu-24.04, 4 cores, AMD EPYC 9V45 96-Core Processor | `061bb93` | 2026-12-23 |
| Loading the index at start, without a snapshot | 47.2 s | 600.0 s | 100 000 items in 10 000 folders | GitHub ubuntu-24.04, 4 cores, AMD EPYC 9V45 96-Core Processor | `061bb93` | 2026-12-23 |
| The program ready after its start, on an empty folder | 262.0 ms | 1.0 s | None | GitHub ubuntu-24.04, 4 cores, AMD EPYC 9V45 96-Core Processor | `061bb93` | 2026-12-23 |
| Memory of the index per item | 3172.4 bytes | 5368.7 bytes | 100 000 items in 10 000 folders | GitHub ubuntu-24.04, 4 cores, AMD EPYC 7763 64-Core Processor | `50b0617` | 2026-12-23 |
| Memory of the index per item, a tenth of the data | 3195.5 bytes | 5368.7 bytes | 10 000 items in 1 000 folders | GitHub ubuntu-24.04, 4 cores, AMD EPYC 7763 64-Core Processor | `50b0617` | 2026-12-23 |
| Requests to the store: importing a dashboard | 283 | — | 10 000 items in 1 000 folders | GitHub ubuntu-24.04, 4 cores, AMD EPYC 7763 64-Core Processor | `50b0617` | 2026-12-23 |
| Requests to the store: renaming an item | 290 | — | 10 000 items in 1 000 folders | GitHub ubuntu-24.04, 4 cores, AMD EPYC 7763 64-Core Processor | `50b0617` | 2026-12-23 |
| Requests to the store: tagging an item | 283 | — | 10 000 items in 1 000 folders | GitHub ubuntu-24.04, 4 cores, AMD EPYC 7763 64-Core Processor | `50b0617` | 2026-12-23 |
| Requests to the store: moving an item | 297 | — | 10 000 items in 1 000 folders | GitHub ubuntu-24.04, 4 cores, AMD EPYC 7763 64-Core Processor | `50b0617` | 2026-12-23 |
| Requests to the store: endorsing an item | 283 | — | 10 000 items in 1 000 folders | GitHub ubuntu-24.04, 4 cores, AMD EPYC 7763 64-Core Processor | `50b0617` | 2026-12-23 |
| Requests to the store: removing an endorsement | 283 | — | 10 000 items in 1 000 folders | GitHub ubuntu-24.04, 4 cores, AMD EPYC 7763 64-Core Processor | `50b0617` | 2026-12-23 |
| Requests to the store: deleting an item | 283 | — | 10 000 items in 1 000 folders | GitHub ubuntu-24.04, 4 cores, AMD EPYC 7763 64-Core Processor | `50b0617` | 2026-12-23 |
| Requests to the store: recovering an item | 287 | — | 10 000 items in 1 000 folders | GitHub ubuntu-24.04, 4 cores, AMD EPYC 7763 64-Core Processor | `50b0617` | 2026-12-23 |
| Requests to the store: creating a folder | 274 | — | 10 000 items in 1 000 folders | GitHub ubuntu-24.04, 4 cores, AMD EPYC 7763 64-Core Processor | `50b0617` | 2026-12-23 |
| Requests to the store: renaming a folder | 294 | — | 10 000 items in 1 000 folders | GitHub ubuntu-24.04, 4 cores, AMD EPYC 7763 64-Core Processor | `50b0617` | 2026-12-23 |
| Requests to the store: moving a folder | 306 | — | 10 000 items in 1 000 folders | GitHub ubuntu-24.04, 4 cores, AMD EPYC 7763 64-Core Processor | `50b0617` | 2026-12-23 |
| Requests to the store: deleting a folder | 294 | — | 10 000 items in 1 000 folders | GitHub ubuntu-24.04, 4 cores, AMD EPYC 7763 64-Core Processor | `50b0617` | 2026-12-23 |
| Requests to the store: recovering a folder | 294 | — | 10 000 items in 1 000 folders | GitHub ubuntu-24.04, 4 cores, AMD EPYC 7763 64-Core Processor | `50b0617` | 2026-12-23 |
| Requests to the store: sharing a folder | 279 | — | 10 000 items in 1 000 folders | GitHub ubuntu-24.04, 4 cores, AMD EPYC 7763 64-Core Processor | `50b0617` | 2026-12-23 |

## Not reached yet

These measurements are over their bound. Each is an open defect, printed every night with its
value until it is repaired; no bound is raised for it, and it fails the night when it is more
than 15 % worse than the value here, the first one measured. No version is released while this
list has a line. The names that start with `browser.` are what a person feels, measured in the
browser by `npm --prefix browser run speed`.

- `act.move`: 301.671, #806
- `act.share`: 515.448, #806
- `activity.page`: 228.289, #806
- `folder.first_page`: 274.448, #806
- `search.heaviest`: 122.977, #806
