#!/usr/bin/env python3
"""The check `boundaries` (ENG-4.2): time and randomness only through Clock and randomness.

Fails when a `.rs` file under `crates/`, outside the folder of the port Clock and randomness,
reads the time or makes randomness in code (outside comments and string literals; test code
counts); when a crate manifest outside the port sets a feature of `uuid` other than `serde`, or
the feature `time` of `tokio`; and when a `.ts`, `.js` or `.svelte` file under `browser/src/`
reads the time or makes randomness outside comments, while the Shell and the Server client
have no folders.

The folder of the port is the module of `architecture/order.toml` with its title.

Usage: python3 scripts/ci/check_boundaries.py
"""
import re
import sys
import tomllib

from check_doors import DEPENDENCY_TABLES, without_comments
from repository_files import files_under, read_text, report, repository_root
from rust_source import code_only

RULE = "ENG-4.2"
PORT_TITLE = "Clock and randomness"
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
]
BROWSER_TOKENS = [
    "Date.now",
    "new Date(",
    "performance.now",
    "Math.random",
    "crypto.getRandomValues",
    "crypto.randomUUID",
]
BROWSER_SOURCE_SUFFIXES = [".ts", ".js", ".svelte"]
ALLOWED_FEATURES = {"uuid": lambda feature: feature == "serde", "tokio": lambda feature: feature != "time"}
SERVER_PLACE = "outside Clock and randomness"
BROWSER_PLACE = "outside the Shell and the Server client"


def token_pattern(token):
    """Return a pattern that finds `token` only where it starts and ends a whole name."""
    start = r"(?<![A-Za-z0-9_])" if token[0].isalnum() else ""
    end = r"(?![A-Za-z0-9_])" if token[-1].isalnum() or token[-1] == "_" else ""
    return re.compile(start + re.escape(token) + end)


SERVER_PATTERNS = [(token, token_pattern(token)) for token in SERVER_TOKENS]
BROWSER_PATTERNS = [(token, token_pattern(token)) for token in BROWSER_TOKENS]


def find_problems(root):
    """Return one line per problem found in the repository at `root`."""
    port_folder = f"crates/{port_module(root)}/"
    problems = []
    for relative in files_under(root, "crates", [".rs"]):
        if not relative.startswith(port_folder):
            code = code_only(read_text(root, relative))
            problems += token_problems(relative, code, SERVER_PATTERNS, SERVER_PLACE)
    for relative in files_under(root, "crates", ["Cargo.toml"]):
        if len(relative.split("/")) == 3 and not relative.startswith(port_folder):
            problems += manifest_problems(relative, tomllib.loads(read_text(root, relative)))
    for relative in files_under(root, "browser/src", BROWSER_SOURCE_SUFFIXES):
        code = without_comments(read_text(root, relative))
        problems += token_problems(relative, code, BROWSER_PATTERNS, BROWSER_PLACE)
    return problems


def port_module(root):
    """Return the name of the server module titled Clock and randomness in the module order."""
    order = tomllib.loads(read_text(root, "architecture/order.toml"))
    for module in order.get("server", {}).get("modules", []):
        if module.get("title") == PORT_TITLE:
            return module["name"]
    return None


def token_problems(relative, code, patterns, place):
    """Return one problem per token found on each line of `code`."""
    problems = []
    for line_number, line in enumerate(code.split("\n"), start=1):
        for token, pattern in patterns:
            if pattern.search(line):
                problems.append(f"{RULE}: {relative}:{line_number}: {token} {place}")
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
