# Records

The best value Ceyx ever had of each thing it measures of itself (PRF-8). No version is worse
than these: a count more than 1 % worse fails its pull request; a time, or the memory of the
browser, more than 15 % worse fails the night and stops a release. A better value enters by a pull request.

Every time is the median of 5 runs, and each run of requests its 95th percentile over 100
requests, asked over HTTPS of a running server that holds the index, with its store beside it. A
run of the start on an empty folder is the 95th percentile of 20 starts.
A count is the same on every machine. A time is not, so no time of the server is compared with the
one of another machine: a night also measures the reference, which is the program of the commit the
times below name, on the same machine, store and data, in turns with the new program, and compares
the two. The bounds are the same on every machine. The memory of the browser holds the code it
compiled, which is not the same in every run.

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
| Memory of the browser, a screen used 50 times: Home | 17.27 MB | — | 100 000 items in 10 000 folders | GitHub ubuntu-24.04, 4 cores, INTEL(R) XEON(R) PLATINUM 8573C | `061bb93` | 2026-12-23 |
| Memory of the browser, a screen used 50 times: Home, a search | 16.96 MB | — | 100 000 items in 10 000 folders | GitHub ubuntu-24.04, 4 cores, INTEL(R) XEON(R) PLATINUM 8573C | `061bb93` | 2026-12-23 |
| Memory of the browser, a screen used 50 times: Folders | 26.25 MB | — | 100 000 items in 10 000 folders | GitHub ubuntu-24.04, 4 cores, INTEL(R) XEON(R) PLATINUM 8573C | `061bb93` | 2026-12-23 |
| Memory of the browser, a screen used 50 times: A folder | 27.71 MB | — | 100 000 items in 10 000 folders | GitHub ubuntu-24.04, 4 cores, INTEL(R) XEON(R) PLATINUM 8573C | `061bb93` | 2026-12-23 |
| Memory of the browser, a screen used 50 times: The Trash bin | 17.72 MB | — | 100 000 items in 10 000 folders | GitHub ubuntu-24.04, 4 cores, INTEL(R) XEON(R) PLATINUM 8573C | `061bb93` | 2026-12-23 |
| Memory of the browser, a screen used 50 times: Your activity | 18.33 MB | — | 100 000 items in 10 000 folders | GitHub ubuntu-24.04, 4 cores, INTEL(R) XEON(R) PLATINUM 8573C | `061bb93` | 2026-12-23 |
| Memory of the browser, a screen used 50 times: Preferences | 16.60 MB | — | 100 000 items in 10 000 folders | GitHub ubuntu-24.04, 4 cores, INTEL(R) XEON(R) PLATINUM 8573C | `061bb93` | 2026-12-23 |
| Memory of the browser, a screen used 50 times: Administration, Folders | 39.77 MB | — | 100 000 items in 10 000 folders | GitHub ubuntu-24.04, 4 cores, INTEL(R) XEON(R) PLATINUM 8573C | `061bb93` | 2026-12-23 |
| Memory of the browser, a screen used 50 times: Administration, Library | 18.47 MB | — | 100 000 items in 10 000 folders | GitHub ubuntu-24.04, 4 cores, INTEL(R) XEON(R) PLATINUM 8573C | `061bb93` | 2026-12-23 |
| Memory of the browser, a screen used 50 times: Administration, People | 18.73 MB | — | 100 000 items in 10 000 folders | GitHub ubuntu-24.04, 4 cores, INTEL(R) XEON(R) PLATINUM 8573C | `061bb93` | 2026-12-23 |
| Memory of the browser, a screen used 50 times: Administration, Activity | 18.97 MB | — | 100 000 items in 10 000 folders | GitHub ubuntu-24.04, 4 cores, INTEL(R) XEON(R) PLATINUM 8573C | `061bb93` | 2026-12-23 |
| Memory of the browser, a screen used 50 times: Administration, Health | 17.45 MB | — | 100 000 items in 10 000 folders | GitHub ubuntu-24.04, 4 cores, INTEL(R) XEON(R) PLATINUM 8573C | `061bb93` | 2026-12-23 |
| Memory of the browser, a screen used 50 times: Not found | 13.38 MB | — | 100 000 items in 10 000 folders | GitHub ubuntu-24.04, 4 cores, INTEL(R) XEON(R) PLATINUM 8573C | `061bb93` | 2026-12-23 |

## Not reached yet

These measurements are over their bound. Each is an open defect, printed every night with its
value until it is repaired; no bound is raised for it, and it fails the night when it is more
than 15 % worse than the value here, the first one measured, or, for a time of the server, than
that of the reference. No version is released while this list has a line. The names that start with
`browser.` are what a person feels, measured in the browser by `npm --prefix browser run speed`.

- `act.move`: 301.671, #806
- `act.share`: 515.448, #806
- `activity.page`: 228.289, #806
- `browser.growth.A folder.detached`: 1, #822
- `browser.growth.Administration, Activity.detached`: 1, #822
- `browser.growth.Administration, Folders.detached`: 1, #822
- `browser.growth.Administration, Health.detached`: 1, #822
- `browser.growth.Administration, Library.detached`: 1, #822
- `browser.growth.Administration, People.detached`: 1, #822
- `browser.growth.Folders.detached`: 1, #822
- `browser.growth.Home, a search.detached`: 1, #822
- `browser.growth.Home.detached`: 1, #822
- `browser.growth.Preferences.detached`: 1, #822
- `browser.growth.The Trash bin.detached`: 1, #822
- `browser.growth.Your activity.detached`: 1, #822
- `browser.movement.A menu closes.late_frames`: 8.1, #822
- `browser.movement.The mark of the tabs slides.late_frames`: 11.9, #822
- `browser.movement.What was awaited arrives.late_frames`: 14.6, #822
- `browser.movement.What was awaited arrives.longest_frame`: 91.1, #822
- `browser.press.A folder.longest_task`: 104.4, #822
- `browser.press.Administration, Activity.answered`: 104.9, #822
- `browser.press.Administration, Activity.longest_task`: 106.6, #822
- `browser.press.Administration, Folders.longest_task`: 104.7, #822
- `browser.press.Administration, Health.longest_task`: 50.2, #822
- `browser.press.Administration, Library.longest_task`: 113.2, #822
- `browser.press.Administration, People.longest_task`: 79.1, #822
- `browser.press.Folders.longest_task`: 114.9, #822
- `browser.press.Home, a search.longest_task`: 124.4, #822
- `browser.press.Move to the trash bin.longest_task`: 81.7, #822
- `browser.press.Not found.longest_task`: 51.7, #822
- `browser.press.Preferences.longest_task`: 62.4, #822
- `browser.press.Rename.longest_task`: 79.9, #822
- `browser.press.Tags.longest_task`: 82.1, #822
- `browser.press.The Trash bin.longest_task`: 124.3, #822
- `browser.press.The menu More.longest_task`: 193, #822
- `browser.press.The menu of an item.longest_task`: 79.6, #822
- `browser.press.The menu of the person.longest_task`: 161.3, #822
- `browser.press.Who can view.answered`: 101.6, #822
- `browser.press.Your activity.answered`: 102.9, #822
- `browser.press.Your activity.longest_task`: 97.4, #822
- `folder.first_page`: 274.448, #806
- `search.heaviest`: 122.977, #806
