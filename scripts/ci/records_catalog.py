"""What each record of `records/records.json` measures (PRF-8.1, PRF-8.4): the facts that are
the same whatever the value, one line for each record. `check_records.py` compares by it and
writes the page of the records from it.

A record is a *count*, which does not depend on the load of the machine and is compared on every
pull request, or varies from one run to another and is compared every night (PRF-8.3): a *time* of
the server, the median of 5 runs, compared with that of the reference in the same run, or the whole memory of a window of the browser, in which the engine compiles
more or less code each time (UXQ-6.2). `arguments` are those of the program that measures it.
"""
import dataclasses

PROGRAM = "crates/ceyx/examples/records"
BROWSER_PROGRAM = "browser/tests/speed"
COUNTS = "counts"
# What the name of a time of the reference starts with, before the name of its record (PRF-8.3).
REFERENCE = "reference."
# The member of an open defect of the browser that keeps the time of the fixed work (PRF-8.3).
FIXED_WORK = "fixed_work"
SEED = 20_261_222
WHOLE = {"items": 100_000, "folders": 10_000, "seed": SEED}
TENTH = {"items": 10_000, "folders": 1_000, "seed": SEED}
# The library of the browser is made from the numbers of its items, with no randomness.
IN_BROWSER = {"items": 100_000, "folders": 10_000, "seed": None}
EMPTY = {"items": 0, "folders": 0, "seed": None}
# STO-12.6: 512 MiB for 100 000 items.
MEMORY_BOUND = 512 * 1_024 * 1_024 / 100_000
# What the page of the records says before its table, and before the list of the open defects.
PAGE_HEAD = """# Records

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

"""
DEFECTS_HEAD = """
## Not reached yet

These measurements are over their bound. Each is an open defect, printed every night with its
value until it is repaired; no bound is raised for it, and it fails the night when it is more
than 15 % worse than the value here, the first one measured, or, for a time of the server, than
that of the reference. No version is released while this list has a line. The names that start with
`browser.` are what a person feels, measured in the browser by `npm --prefix browser run speed`.

"""


@dataclasses.dataclass(frozen=True)
class Entry:
    """One record: its name, what it is to a reader, its rule, its unit, its data and its bound."""

    name: str
    title: str
    rule: str
    unit: str
    data: dict
    bound: float | None = None

    @property
    def program(self):
        """Return the program that measures it."""
        return BROWSER_PROGRAM if self.data is IN_BROWSER else PROGRAM

    @property
    def is_time(self):
        """Tell whether it is a time of the server, compared with that of the reference."""
        return self.unit == "ms" and self.program == PROGRAM

    @property
    def varies(self):
        """Tell whether the value changes from one run to another."""
        return self.is_time or self.program == BROWSER_PROGRAM

    @property
    def arguments(self):
        """Return the arguments the program measures it with."""
        if self.program == BROWSER_PROGRAM:
            return ["growth"]
        return [COUNTS] if self.data is TENTH else []


def _requests(act, title):
    """Return the record of the requests to the store of `act`."""
    return Entry(f"requests.{act}", f"Requests to the store: {title}", "PRF-8.4", "requests", TENTH)


def _memory(name, screen):
    """Return the record of the whole memory of a window that used `screen` 50 times."""
    return Entry(f"memory.{name}", f"Memory of the browser, a screen used 50 times: {screen}",
                 "UXQ-6.2", "bytes", IN_BROWSER)


CATALOG = (
    Entry("folder.first_page", "Opening a folder of 1 000 items, first page", "PRF-8.4", "ms",
          WHOLE, 100),
    Entry("search.heaviest", "The heaviest search, first page", "PRF-8.4", "ms", WHOLE, 100),
    Entry("activity.page", "Opening a page of the activity log", "PRF-8.4", "ms", WHOLE, 100),
    # It has no bound of its own: a time in the square of the acts of the day shows here (PRF-1.15).
    Entry("activity.day_close", "Closing the day of the activity log on which the data was made",
          "PRF-1.15", "ms", WHOLE),
    Entry("act.rename", "Renaming one item, until it is stored", "PRF-8.4", "ms", WHOLE, 300),
    Entry("act.move", "Moving one item, until it is stored", "PRF-8.4", "ms", WHOLE, 300),
    Entry("act.share", "Sharing one folder, until it is stored", "PRF-8.4", "ms", WHOLE, 300),
    Entry("start.index_with_snapshot", "Loading the index at start, from a snapshot", "STO-12.7",
          "ms", WHOLE, 30_000),
    Entry("start.index_without_snapshot", "Loading the index at start, without a snapshot",
          "STO-12.7", "ms", WHOLE, 600_000),
    Entry("start.empty", "The program ready after its start, on an empty folder", "PRF-8.4", "ms",
          EMPTY, 1_000),
    Entry("index.memory_per_item", "Memory of the index per item", "STO-12.6", "bytes", WHOLE,
          MEMORY_BOUND),
    Entry("tenth.index.memory_per_item", "Memory of the index per item, a tenth of the data",
          "STO-12.6", "bytes", TENTH, MEMORY_BOUND),
    _requests("import", "importing a dashboard"),
    _requests("rename", "renaming an item"),
    _requests("set_tags", "tagging an item"),
    _requests("move", "moving an item"),
    _requests("endorse", "endorsing an item"),
    _requests("remove_endorsement", "removing an endorsement"),
    _requests("delete", "deleting an item"),
    _requests("recover", "recovering an item"),
    _requests("create_folder", "creating a folder"),
    _requests("rename_folder", "renaming a folder"),
    _requests("move_folder", "moving a folder"),
    _requests("delete_folder", "deleting a folder"),
    _requests("recover_folder", "recovering a folder"),
    _requests("set_grants", "sharing a folder"),
    _memory("home", "Home"),
    _memory("home_a_search", "Home, a search"),
    _memory("folders", "Folders"),
    _memory("a_folder", "A folder"),
    _memory("the_trash_bin", "The Trash bin"),
    _memory("your_activity", "Your activity"),
    _memory("preferences", "Preferences"),
    _memory("administration_folders", "Administration, Folders"),
    _memory("administration_library", "Administration, Library"),
    _memory("administration_people", "Administration, People"),
    _memory("administration_activity", "Administration, Activity"),
    _memory("administration_health", "Administration, Health"),
    _memory("not_found", "Not found"),
)
