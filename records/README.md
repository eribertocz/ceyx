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
| Opening a folder of 1 000 items, first page | 48.8 ms | 100.0 ms | 100 000 items in 10 000 folders | GitHub ubuntu-24.04, 4 cores, Intel(R) Xeon(R) 6975P-C | `9ce8a79` | 2026-12-24 |
| The heaviest search, first page | 69.5 ms | 100.0 ms | 100 000 items in 10 000 folders | GitHub ubuntu-24.04, 4 cores, Intel(R) Xeon(R) 6975P-C | `9ce8a79` | 2026-12-24 |
| Opening a page of the activity log | 45.1 ms | 100.0 ms | 100 000 items in 10 000 folders | GitHub ubuntu-24.04, 4 cores, Intel(R) Xeon(R) 6975P-C | `9ce8a79` | 2026-12-24 |
| Closing the day of the activity log on which the data was made | 53.3 s | — | 100 000 items in 10 000 folders | GitHub ubuntu-24.04, 4 cores, Intel(R) Xeon(R) 6975P-C | `9ce8a79` | 2026-12-24 |
| Renaming one item, until it is stored | 76.8 ms | 300.0 ms | 100 000 items in 10 000 folders | GitHub ubuntu-24.04, 4 cores, Intel(R) Xeon(R) 6975P-C | `9ce8a79` | 2026-12-24 |
| Moving one item, until it is stored | 88.6 ms | 300.0 ms | 100 000 items in 10 000 folders | GitHub ubuntu-24.04, 4 cores, Intel(R) Xeon(R) 6975P-C | `9ce8a79` | 2026-12-24 |
| Sharing one folder, until it is stored | 98.8 ms | 300.0 ms | 100 000 items in 10 000 folders | GitHub ubuntu-24.04, 4 cores, Intel(R) Xeon(R) 6975P-C | `9ce8a79` | 2026-12-24 |
| Loading the index at start, from a snapshot | 11.0 s | 30.0 s | 100 000 items in 10 000 folders | GitHub ubuntu-24.04, 4 cores, Intel(R) Xeon(R) 6975P-C | `9ce8a79` | 2026-12-24 |
| Loading the index at start, without a snapshot | 52.7 s | 600.0 s | 100 000 items in 10 000 folders | GitHub ubuntu-24.04, 4 cores, Intel(R) Xeon(R) 6975P-C | `9ce8a79` | 2026-12-24 |
| The program ready after its start, on an empty folder | 219.4 ms | 1.0 s | None | GitHub ubuntu-24.04, 4 cores, Intel(R) Xeon(R) 6975P-C | `9ce8a79` | 2026-12-24 |
| Memory of the index per item | 3172.4 bytes | 5368.7 bytes | 100 000 items in 10 000 folders | GitHub ubuntu-24.04, 4 cores, AMD EPYC 7763 64-Core Processor | `50b0617` | 2026-12-23 |
| Memory of the index per item, a tenth of the data | 3172.3 bytes | 5368.7 bytes | 10 000 items in 1 000 folders | Cloud container, 4 cores, Intel(R) Xeon(R) Processor @ 2.60GHz | `6943afe` | 2026-12-23 |
| Requests to the store: importing a dashboard | 31 | — | 10 000 items in 1 000 folders | Cloud container, 4 cores, Intel(R) Xeon(R) Processor @ 2.60GHz | `decf08e` | 2026-12-23 |
| Requests to the store: renaming an item | 38 | — | 10 000 items in 1 000 folders | Cloud container, 4 cores, Intel(R) Xeon(R) Processor @ 2.60GHz | `6943afe` | 2026-12-23 |
| Requests to the store: tagging an item | 31 | — | 10 000 items in 1 000 folders | Cloud container, 4 cores, Intel(R) Xeon(R) Processor @ 2.60GHz | `6943afe` | 2026-12-23 |
| Requests to the store: moving an item | 45 | — | 10 000 items in 1 000 folders | Cloud container, 4 cores, Intel(R) Xeon(R) Processor @ 2.60GHz | `6943afe` | 2026-12-23 |
| Requests to the store: endorsing an item | 31 | — | 10 000 items in 1 000 folders | Cloud container, 4 cores, Intel(R) Xeon(R) Processor @ 2.60GHz | `6943afe` | 2026-12-23 |
| Requests to the store: removing an endorsement | 31 | — | 10 000 items in 1 000 folders | Cloud container, 4 cores, Intel(R) Xeon(R) Processor @ 2.60GHz | `6943afe` | 2026-12-23 |
| Requests to the store: deleting an item | 31 | — | 10 000 items in 1 000 folders | Cloud container, 4 cores, Intel(R) Xeon(R) Processor @ 2.60GHz | `6943afe` | 2026-12-23 |
| Requests to the store: recovering an item | 35 | — | 10 000 items in 1 000 folders | Cloud container, 4 cores, Intel(R) Xeon(R) Processor @ 2.60GHz | `6943afe` | 2026-12-23 |
| Requests to the store: creating a folder | 22 | — | 10 000 items in 1 000 folders | Cloud container, 4 cores, Intel(R) Xeon(R) Processor @ 2.60GHz | `6943afe` | 2026-12-23 |
| Requests to the store: renaming a folder | 42 | — | 10 000 items in 1 000 folders | Cloud container, 4 cores, Intel(R) Xeon(R) Processor @ 2.60GHz | `6943afe` | 2026-12-23 |
| Requests to the store: moving a folder | 54 | — | 10 000 items in 1 000 folders | Cloud container, 4 cores, Intel(R) Xeon(R) Processor @ 2.60GHz | `6943afe` | 2026-12-23 |
| Requests to the store: deleting a folder | 42 | — | 10 000 items in 1 000 folders | Cloud container, 4 cores, Intel(R) Xeon(R) Processor @ 2.60GHz | `6943afe` | 2026-12-23 |
| Requests to the store: recovering a folder | 42 | — | 10 000 items in 1 000 folders | Cloud container, 4 cores, Intel(R) Xeon(R) Processor @ 2.60GHz | `6943afe` | 2026-12-23 |
| Requests to the store: sharing a folder | 27 | — | 10 000 items in 1 000 folders | Cloud container, 4 cores, Intel(R) Xeon(R) Processor @ 2.60GHz | `6943afe` | 2026-12-23 |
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
