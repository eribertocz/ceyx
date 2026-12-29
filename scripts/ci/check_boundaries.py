#!/usr/bin/env python3
"""The check `boundaries` (ENG-4.2, ENG-3.12, UXQ-3.1, UXQ-3.5, PRI-4): time and randomness only
through Clock and randomness, no markup from strings, each type of panel in one place with its sheet,
and verified figures only from Receipt.

Fails when a `.rs` file under `crates/`, outside the folder of the port Clock and randomness,
reads the time or makes randomness in code (outside comments and string literals; test code
counts); when a crate manifest outside the port sets a feature of `uuid` other than `serde`, or
the feature `time` of `tokio`; and when a `.ts`, `.js` or `.svelte` file under `browser/src/`,
outside the folders of the Shell and the Server client (`browser/src/<name>/` of the browser
module of `architecture/order.toml` with its title), reads the time or makes randomness outside
comments.

It also fails when a `.ts`, `.js` or `.svelte` file anywhere under `browser/src/` uses, outside
comments, an API that reads a string as markup or code: `{@html}`, `innerHTML`, `outerHTML`,
`insertAdjacentHTML`, `document.write`, `eval` or a call of `Function`, qualified or not
(ENG-3.12).

It fails when a type of panel, a folder of `browser/src/engines/types/`, has no sheet, `sheet.ts`, or
when a `.ts` or `.svelte` file of the application outside that folder and the catalog of types,
`browser/src/engines/catalog.ts`, names it: its name alone as a string or as a key, or a path into its
folder (UXQ-3.1, UXQ-3.5). And when a module other than Receipt, or than Chart format, which defines
them, makes a figure that counts as verified, or says that something else is one (PRI-4).

The folder of the port is the module of `architecture/order.toml` with its title. The real
randomness source, `aws_lc_rs::rand`, is also allowed in the folder of the door Crypto, and
`rand::` counts only as the crate `rand`, where no path (`::`) or longer name leads to it.

Usage: python3 scripts/ci/check_boundaries.py
"""
import re
import sys
import tomllib

from check_doors import DEPENDENCY_TABLES, without_comments
from repository_files import files_under, read_text, report, repository_root
from rust_source import code_only

RULE = "ENG-4.2"
MARKUP_RULE = "ENG-3.12"
PORT_TITLE = "Clock and randomness"
# The browser logic takes time and randomness as arguments; only these modules read them (ENG-4.2).
BROWSER_READER_TITLES = ["Shell", "Server client"]
SERVER_TOKENS = [
    "SystemTime",
    "Instant::now",
    "std::time::Instant",
    "tokio::time",
    "Uuid::now_v7",
    "Uuid::new_v7",
    "Uuid::new_v4",
    "uuid::Builder",
    "Builder::from_unix_timestamp_millis",
    "uuid::Timestamp",
    "getrandom",
    "rand::",
    "thread_rng",
    "aws_lc_rs::rand",
]
# A token that names a whole crate, so it counts only where no path leads to it.
CRATE_TOKENS = {"rand::"}
# The real randomness source is allowed in one more module, by its title (ENG-4.2, ENG-7.2).
TOKEN_ALSO_ALLOWED_IN = {"aws_lc_rs::rand": "Crypto"}
BROWSER_TOKENS = [
    "Date.now",
    "new Date(",
    "performance.now",
    "Math.random",
    "crypto.getRandomValues",
    "crypto.randomUUID",
]
# The APIs that read a string as markup or code (ENG-3.12, CIN-1.4), qualified or not
# (`window.eval`, `globalThis.Function`); `Function` counts as a call.
MARKUP_PATTERNS = [
    ("{@html", re.compile(r"\{\s*@html(?![A-Za-z0-9_])")),
    ("innerHTML", re.compile(r"(?<![A-Za-z0-9_$])innerHTML(?![A-Za-z0-9_$])")),
    ("outerHTML", re.compile(r"(?<![A-Za-z0-9_$])outerHTML(?![A-Za-z0-9_$])")),
    ("insertAdjacentHTML",
     re.compile(r"(?<![A-Za-z0-9_$])insertAdjacentHTML(?![A-Za-z0-9_$])")),
    ("document.write",
     re.compile(r"(?<![A-Za-z0-9_$])document\s*\.\s*write(?:ln)?(?![A-Za-z0-9_$])")),
    ("eval", re.compile(r"(?<![A-Za-z0-9_$])eval(?![A-Za-z0-9_$])")),
    ("Function", re.compile(r"(?<![A-Za-z0-9_$])Function\s*\(")),
]
MARKUP_PLACE = "reads a string as markup or code"
BROWSER_SOURCE_SUFFIXES = [".ts", ".js", ".svelte"]
ALLOWED_FEATURES = {"uuid": lambda feature: feature == "serde", "tokio": lambda feature: feature != "time"}
SERVER_PLACE = "outside Clock and randomness"
BROWSER_PLACE = "outside the Shell and the Server client"


# The types of panel, each a folder; the only file outside it that names one; and its sheet.
TYPES_FOLDER = "browser/src/engines/types/"
TYPES_CATALOG = "browser/src/engines/catalog.ts"
SHEET = "sheet.ts"
SHEET_RULE = "UXQ-3.1"
TYPE_RULE = "UXQ-3.5"
# A figure whose receipt was verified: made only by Receipt, with what Chart format defines (PRI-4).
FIGURE_RULE = "PRI-4"
FIGURE_MAKER_TITLES = ["Receipt", "Chart format"]
FIGURE_PATTERNS = [
    ("verifiedFigure", re.compile(r"(?<![A-Za-z0-9_$])verifiedFigure(?![A-Za-z0-9_$])")),
    ("VerifiedFigure.ofReceipt", re.compile(r"(?<![A-Za-z0-9_$])ofReceipt(?![A-Za-z0-9_$])")),
    ("as VerifiedFigure",
     re.compile(r"\bas\s+(?:unknown\s+as\s+)?VerifiedFigure(?![A-Za-z0-9_$])")),
]
FIGURE_PLACE = "makes a verified figure outside Receipt"


def token_pattern(token):
    """Return a pattern that finds `token` only where it starts and ends a whole name."""
    start = r"(?<![A-Za-z0-9_])" if token[0].isalnum() else ""
    if token in CRATE_TOKENS:
        start += r"(?<!::)"
    end = r"(?![A-Za-z0-9_])" if token[-1].isalnum() or token[-1] == "_" else ""
    return re.compile(start + re.escape(token) + end)


SERVER_PATTERNS = [(token, token_pattern(token)) for token in SERVER_TOKENS]
BROWSER_PATTERNS = [(token, token_pattern(token)) for token in BROWSER_TOKENS]


def find_problems(root):
    """Return one line per problem found in the repository at `root`."""
    folders = module_folders(root)
    port_folder = folders.get(PORT_TITLE)
    problems = []
    for relative in files_under(root, "crates", [".rs"]):
        if not in_folder(relative, port_folder):
            patterns = [
                (token, pattern)
                for token, pattern in SERVER_PATTERNS
                if not in_folder(relative, folders.get(TOKEN_ALSO_ALLOWED_IN.get(token)))
            ]
            code = code_only(read_text(root, relative))
            problems += token_problems(relative, code, patterns, SERVER_PLACE)
    for relative in files_under(root, "crates", ["Cargo.toml"]):
        if len(relative.split("/")) == 3 and not in_folder(relative, port_folder):
            problems += manifest_problems(relative, tomllib.loads(read_text(root, relative)))
    readers = browser_folders(root, BROWSER_READER_TITLES)
    for relative in files_under(root, "browser/src", BROWSER_SOURCE_SUFFIXES):
        code = without_comments(read_text(root, relative))
        if not any(in_folder(relative, folder) for folder in readers):
            problems += token_problems(relative, code, BROWSER_PATTERNS, BROWSER_PLACE)
        problems += token_problems(relative, code, MARKUP_PATTERNS, MARKUP_PLACE, MARKUP_RULE)
    return problems + type_problems(root) + figure_problems(root)


def type_problems(root):
    """Return the types of panel without a sheet and the files that name one from outside."""
    files = files_under(root, "browser/src", BROWSER_SOURCE_SUFFIXES)
    of_types = [relative for relative in files if relative.startswith(TYPES_FOLDER)]
    names = sorted({relative[len(TYPES_FOLDER):].split("/")[0] for relative in of_types
                    if "/" in relative[len(TYPES_FOLDER):]})
    problems = [f"{SHEET_RULE}: {TYPES_FOLDER}{name}: the type has no sheet, {SHEET}"
                for name in names if f"{TYPES_FOLDER}{name}/{SHEET}" not in of_types]
    codes = [(relative, without_comments(read_text(root, relative))) for relative in files
             if relative != TYPES_CATALOG]
    for name in names:
        named = re.compile(rf"""(["'`]){name}\1|^\s*{name}\s*:|/types/{name}(?![A-Za-z0-9_])""")
        for relative, code in codes:
            if not relative.startswith(f"{TYPES_FOLDER}{name}/"):
                problems += token_problems(relative, code, [(name, named)],
                                           "is a type named outside its folder and the catalog",
                                           TYPE_RULE)
    return problems


def figure_problems(root):
    """Return the places of the application that make a verified figure outside Receipt."""
    makers = browser_folders(root, FIGURE_MAKER_TITLES)
    problems = []
    for relative in files_under(root, "browser/src", BROWSER_SOURCE_SUFFIXES):
        if not any(in_folder(relative, folder) for folder in makers):
            code = without_comments(read_text(root, relative))
            problems += token_problems(relative, code, FIGURE_PATTERNS, FIGURE_PLACE, FIGURE_RULE)
    return problems


def in_folder(relative, folder):
    """Tell whether the file at `relative` is under `folder`; never when there is no folder."""
    return folder is not None and relative.startswith(folder)


def module_folders(root):
    """Return the folder `crates/<name>/` of every server module of the order, by its title."""
    order = tomllib.loads(read_text(root, "architecture/order.toml"))
    return {
        module["title"]: f"crates/{module['name']}/"
        for module in order.get("server", {}).get("modules", [])
    }


def browser_folders(root, titles):
    """Return the folders `browser/src/<name>/` of the browser modules with a title of `titles`."""
    order = tomllib.loads(read_text(root, "architecture/order.toml"))
    return [
        f"browser/src/{module['name']}/"
        for module in order.get("browser", {}).get("modules", [])
        if module["title"] in titles
    ]


def token_problems(relative, code, patterns, place, rule=RULE):
    """Return one problem of `rule` per token found on each line of `code`."""
    problems = []
    for line_number, line in enumerate(code.split("\n"), start=1):
        for token, pattern in patterns:
            if pattern.search(line):
                problems.append(f"{rule}: {relative}:{line_number}: {token} {place}")
    return problems


def manifest_problems(relative, manifest):
    """Return the features of `uuid` and `tokio` a crate manifest sets that the port alone may."""
    problems = []
    for kind in DEPENDENCY_TABLES:
        for library, entry in manifest.get(kind, {}).items():
            allowed = ALLOWED_FEATURES.get(library)
            if allowed is None or not isinstance(entry, dict):
                continue
            for feature in entry.get("features", []):
                if not allowed(feature):
                    problems.append(f"{RULE}: {relative}: {library} feature {feature} {SERVER_PLACE}")
    return problems


if __name__ == "__main__":
    sys.exit(report(find_problems(repository_root())))
