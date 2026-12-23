# Records

The best value Ceyx ever had of each thing it measures of itself (PRF-8). No version is worse
than these: a count more than 1 % worse fails its pull request; a time, or the memory of the
browser, more than 15 % worse fails the night and stops a release. A better value enters by a pull request.

Every time is the median of 5 runs, and each run of requests its 95th percentile over 100
requests, asked over HTTPS of a running server that holds the index, with its store beside it.
A count is the same on every machine. The memory of the browser holds the code it compiled, which
is not the same in every run.

To repeat them all on this machine, which prints each value beside the one published here:

    just records

This page is written from `records.json` by `python3 scripts/ci/check_records.py write-page`.

| What | Record | Bound | Data | Machine | Commit | Day |
|---|---|---|---|---|---|---|

## Not reached yet

These measurements are over their bound. Each is an open defect, printed every night with its
value until it is repaired; no bound is raised for it, and it fails the night when it is more
than 15 % worse than the value here, the first one measured. No version is released while this
list has a line. The names that start with `browser.` are what a person feels, measured in the
browser by `npm --prefix browser run speed`.

- `browser.press.A folder.answered`: 1488.9, #822
- `browser.press.A folder.longest_task`: 1503.6, #822
- `browser.press.Administration, Activity.answered`: 108.6, #822
- `browser.press.Administration, Activity.longest_task`: 87.5, #822
- `browser.press.Administration, Folders.answered`: 155.9, #822
- `browser.press.Administration, Folders.longest_task`: 1083.5, #822
- `browser.press.Administration, Library.answered`: 128.7, #822
- `browser.press.Administration, Library.longest_task`: 145.5, #822
- `browser.press.Administration, People.answered`: 205.3, #822
- `browser.press.Administration, People.longest_task`: 191.3, #822
- `browser.press.Folders.answered`: 118.4, #822
- `browser.press.Folders.longest_task`: 208.4, #822
- `browser.press.Home, a search.longest_task`: 362.1, #822
- `browser.press.Move to the trash bin.longest_task`: 311.5, #822
- `browser.press.Move.longest_task`: 51.9, #822
- `browser.press.Rename.longest_task`: 310.1, #822
- `browser.press.Tags.longest_task`: 310.2, #822
- `browser.press.The Trash bin.answered`: 145.2, #822
- `browser.press.The Trash bin.longest_task`: 227, #822
- `browser.press.The menu More.answered`: 114.6, #822
- `browser.press.The menu More.longest_task`: 887.2, #822
- `browser.press.The menu of the person.answered`: 220.5, #822
- `browser.press.The menu of the person.longest_task`: 172.3, #822
- `browser.press.Your activity.longest_task`: 82.4, #822
- `browser.scroll.Activity.late_frames`: 95, #822
- `browser.scroll.Activity.longest_frame`: 204.6, #822
- `browser.scroll.Folders.late_frames`: 99.7, #822
- `browser.scroll.Folders.longest_frame`: 1309.6, #822
- `browser.scroll.People.late_frames`: 100, #822
- `browser.scroll.People.longest_frame`: 769.2, #822
- `browser.scroll.Personal folders.late_frames`: 99.7, #822
- `browser.scroll.Personal folders.longest_frame`: 882.9, #822
- `browser.scroll.Your activity.late_frames`: 45.3, #822
- `browser.scroll.Your activity.longest_frame`: 71, #822
