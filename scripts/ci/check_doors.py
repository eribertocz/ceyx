#!/usr/bin/env python3
"""The check `doors` (ENG-1.2): every library only behind its door, in Rust and in the browser.

The doors are read from the repository, never written here: the approved direct dependencies
of `deny.toml` and their doors (technology 9.2), the packages of `browser-dependencies.toml`,
the modules of `architecture/order.toml`, and the test libraries of the row "Tests of the
server" of technology 9.3.

Fails when a line of the approved list of `deny.toml` is not `# - <library>: <door>: <reason>`
or its door names no module; when a library whose door is `tests only` is not a test library
of 9.3, or a crate declares a test library under `[dependencies]` or `[build-dependencies]`
(technology 9.2, "Test libraries"); when a crate under `crates/` declares a library that is not in
that list, or that is neither a foundation library nor behind the crate's own module (the
composition root declares foundation libraries only); when a library behind two doors is used
in one crate with a feature of the other door's role; when a `door` of
`browser-dependencies.toml` is neither `tool` nor a browser module; and when a file under
`browser/src/` imports a package that is not in `browser-dependencies.toml`, that is a tool, or
whose door is another folder than `browser/src/<door>/`. Svelte is also imported by component
files (`.svelte`), wherever they are (technology 9.2, ENG-1.4).

Usage: python3 scripts/ci/check_doors.py
"""
import re
import sys
import tomllib

from repository_files import files_under, read_text, report, repository_root
from rust_source import blank

RULE = "ENG-1.2"
FOUNDATION = "foundation (9.2)"
TESTS_ONLY = "tests only"
TEST_TABLE = "dev-dependencies"
TECHNOLOGY = "spec/engineering/technology.md"
TEST_LIBRARIES_ROW = "Tests of the server"
LIBRARY_SPAN = re.compile(r"`([A-Za-z0-9_-]+)`")
APPROVED_BEGIN = "# approved-direct-dependencies-begin"
APPROVED_END = "# approved-direct-dependencies-end"
APPROVED_LINE = re.compile(r"^# - ([A-Za-z0-9_-]+): (.+?): (.+)$")
DEPENDENCY_TABLES = ("dependencies", "dev-dependencies", "build-dependencies")
WORKSPACE_CRATE_PREFIX = "ceyx-"
BROWSER_TOOL_DOOR = "tool"
BROWSER_SOURCE_SUFFIXES = [".ts", ".js", ".svelte"]
RELATIVE_IMPORT_PREFIXES = ("./", "../")
IMPORT_PATTERNS = [
    re.compile(r"\bimport\s+(?:[^'\"`;()]*?\s+from\s*)?([\"'])([^\"'\n]+)\1"),
    re.compile(r"\bexport\s+[^'\"`;()]*?\s+from\s*([\"'])([^\"'\n]+)\1"),
    re.compile(r"\bimport\s*\(\s*([\"'])([^\"'\n]+)\1"),
]
MARKUP_COMMENT = re.compile(r"<!--.*?-->", re.DOTALL)
BROWSER_SOURCE_FOLDER = "browser/src"
SCOPE_PREFIX = "@"
FRAMEWORK = "svelte"
COMPONENT_SUFFIX = ".svelte"


def find_problems(root):
    """Return one line per problem found in the repository at `root`."""
    order = tomllib.loads(read_text(root, "architecture/order.toml"))
    server_modules = order.get("server", {}).get("modules", [])
    doors, problems = rust_doors(root, server_modules)
    problems += crate_problems(root, doors, server_modules, order)
    problems += browser_door_problems(root, order)
    problems += browser_import_problems(root, browser_doors(root))
    return problems


def rust_doors(root, server_modules):
    """Return the door of every approved library, by name, and the problems of `deny.toml`.

    A door is `None` for a foundation library, `TESTS_ONLY` for a test library, and otherwise a
    pair: its text as written and the names of its modules.
    """
    names_by_title = {module["title"]: module["name"] for module in server_modules}
    test_libraries = server_test_libraries(read_text(root, TECHNOLOGY))
    doors = {}
    problems = []
    for line in approved_lines(read_text(root, "deny.toml")):
        match = APPROVED_LINE.match(line)
        if not match:
            problems.append(f'{RULE}: deny.toml: the line "{line}" is not a library and its door')
            continue
        library, door = match.group(1), match.group(2)
        if door == FOUNDATION:
            doors[library] = None
            continue
        if door == TESTS_ONLY:
            if library in test_libraries:
                doors[library] = TESTS_ONLY
            else:
                problems.append(f"{RULE}: deny.toml: {library} has the door {TESTS_ONLY}, but is"
                                f' not a library of the row "{TEST_LIBRARIES_ROW}" of 9.3')
            continue
        modules = door_modules(door, names_by_title)
        if modules is None:
            problems.append(f"{RULE}: deny.toml: {library} has the door {door}, which names no module")
            continue
        doors[library] = (door, modules)
    return doors, problems


def server_test_libraries(technology):
    """Return the libraries the row "Tests of the server" of 9.3 names, in code, in its choice."""
    for line in technology.split("\n"):
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        if len(cells) > 1 and cells[0].startswith(TEST_LIBRARIES_ROW):
            return set(LIBRARY_SPAN.findall(cells[1]))
    return set()


def approved_lines(text):
    """Return the lines between the markers of the approved direct dependencies."""
    lines = []
    inside = False
    for line in text.split("\n"):
        stripped = line.strip()
        if stripped == APPROVED_BEGIN:
            inside = True
        elif stripped == APPROVED_END:
            inside = False
        elif inside and stripped:
            lines.append(stripped)
    return lines


def door_modules(door, names_by_title):
    """Return the module names of a door: one title, or two titles joined by ` and `."""
    if door in names_by_title:
        return [names_by_title[door]]
    parts = door.split(" and ")
    for split in range(1, len(parts)):
        first, second = " and ".join(parts[:split]), " and ".join(parts[split:])
        if first in names_by_title and second in names_by_title:
            return [names_by_title[first], names_by_title[second]]
    return None


def crate_problems(root, doors, server_modules, order):
    """Check the libraries each crate under `crates/` declares against their doors."""
    module_names = {module["name"] for module in server_modules}
    roles = role_words(server_modules)
    composition_root = order.get("limits", {}).get("composition_root")
    workspace = tomllib.loads(read_text(root, "Cargo.toml")).get("workspace", {})
    workspace_dependencies = workspace.get("dependencies", {})
    problems = []
    for relative in crate_manifests(root):
        folder = relative.split("/")[1]
        module = folder if folder in module_names else None
        manifest = tomllib.loads(read_text(root, relative))
        for kind, library, entry in declared_libraries(manifest):
            if is_workspace_crate(library, entry):
                continue
            problem = library_problem(library, kind, doors, module, folder == composition_root)
            if problem:
                problems.append(f"{RULE}: {relative}: {problem}")
                continue
            features = declared_features(entry, workspace_dependencies.get(library))
            for feature in role_problems(library, doors, module, roles, features):
                problems.append(f"{RULE}: {relative}: {feature}")
    return problems


def crate_manifests(root):
    """Return the manifests `crates/<folder>/Cargo.toml`, sorted."""
    return [
        relative
        for relative in files_under(root, "crates", ["Cargo.toml"])
        if len(relative.split("/")) == 3 and relative.endswith("/Cargo.toml")
    ]


def declared_libraries(manifest):
    """Yield (table, name, entry) of every dependency declared, target tables included."""
    tables = [manifest]
    tables += [target for target in manifest.get("target", {}).values() if isinstance(target, dict)]
    for table in tables:
        for kind in DEPENDENCY_TABLES:
            for library, entry in table.get(kind, {}).items():
                yield kind, library, entry


def is_workspace_crate(library, entry):
    """Tell whether a dependency is a crate of the workspace."""
    if not library.startswith(WORKSPACE_CRATE_PREFIX) or not isinstance(entry, dict):
        return False
    return entry.get("workspace") is True or "path" in entry


def library_problem(library, kind, doors, module, is_composition_root):
    """Return the problem of a library declared under `[kind]`, or None when the crate may use it.

    A test library may be declared by any crate, only under `[dev-dependencies]`.
    """
    if library not in doors:
        return f"{library} is not in the approved list"
    door = doors[library]
    if door is None:
        return None
    if door == TESTS_ONLY:
        if kind == TEST_TABLE:
            return None
        return f"{library} is a test library, declared under [{kind}] instead of [{TEST_TABLE}]"
    text, modules = door
    if is_composition_root or module not in modules:
        return f"{library} is behind the door {text}"
    return None


def role_words(server_modules):
    """Return the role of each module: the last word of its title, as a feature starts with it."""
    return {module["name"]: module["title"].split()[-1].lower() for module in server_modules}


def declared_features(entry, workspace_entry):
    """Return the features a crate gets: its own and those of `[workspace.dependencies]`."""
    features = []
    if isinstance(entry, dict):
        features += entry.get("features", [])
        if entry.get("workspace") is True and isinstance(workspace_entry, dict):
            features += workspace_entry.get("features", [])
    return features


def role_problems(library, doors, module, roles, features):
    """Return the features of a library behind two doors that belong to the other door's role."""
    door = doors.get(library)
    if not isinstance(door, tuple) or len(door[1]) < 2:
        return []
    other_roles = [roles[other] for other in door[1] if other != module]
    return [
        f"{library} has the feature {feature}, of the role {role}"
        for feature in features
        for role in other_roles
        if feature.startswith(role)
    ]


def browser_door_problems(root, order):
    """Check that every `door` of `browser-dependencies.toml` is `tool` or a browser module."""
    names = {module["name"] for module in order.get("browser", {}).get("modules", [])}
    packages = tomllib.loads(read_text(root, "browser-dependencies.toml")).get("package", [])
    return [
        f"{RULE}: browser-dependencies.toml: {package.get('name')} has the door"
        f" {package.get('door')}, which names no module"
        for package in packages
        if package.get("door") != BROWSER_TOOL_DOOR and package.get("door") not in names
    ]


def browser_doors(root):
    """Return the door of every package of `browser-dependencies.toml`, by name."""
    packages = tomllib.loads(read_text(root, "browser-dependencies.toml")).get("package", [])
    return {package.get("name"): package.get("door") for package in packages}


def browser_import_problems(root, doors):
    """Check that every file under `browser/src/` imports each package only inside its door."""
    problems = []
    for relative in files_under(root, BROWSER_SOURCE_FOLDER, BROWSER_SOURCE_SUFFIXES):
        for specifier in imports(read_text(root, relative)):
            if specifier.startswith(RELATIVE_IMPORT_PREFIXES):
                continue
            problem = browser_package_problem(relative, package_name(specifier), doors)
            if problem:
                problems.append(f"{RULE}: {relative}: {problem}")
    return problems


def package_name(specifier):
    """Return the package a bare specifier names: `@scope/name` or `name`, without its path."""
    parts = specifier.split("/")
    if specifier.startswith(SCOPE_PREFIX) and len(parts) > 1:
        return "/".join(parts[:2])
    return parts[0]


def browser_package_problem(relative, package, doors):
    """Return the problem of one imported package, or None when the file may import it."""
    if package not in doors:
        return f"imports {package}, which is not in the approved list"
    door = doors[package]
    if door == BROWSER_TOOL_DOOR:
        return f"imports {package}, a tool that no module imports"
    if relative.startswith(f"{BROWSER_SOURCE_FOLDER}/{door}/"):
        return None
    if package == FRAMEWORK and relative.endswith(COMPONENT_SUFFIX):
        return None
    return f"imports {package}, behind the door {door}"


def imports(source):
    """Return the specifiers a TypeScript, JavaScript or Svelte source imports, in order."""
    code = without_comments(MARKUP_COMMENT.sub(lambda found: blank(found.group(0)), source))
    found = []
    for pattern in IMPORT_PATTERNS:
        found += [(match.start(), match.group(2)) for match in pattern.finditer(code)]
    return [specifier for _, specifier in sorted(found)]


def without_comments(source):
    """Return TypeScript or JavaScript `source` with its comments blanked and its strings kept.

    Line breaks are kept, so a line number in the result is a line number in the source.
    """
    pieces = []
    position = 0
    while position < len(source):
        if source.startswith("//", position):
            end = source.find("\n", position)
            end = len(source) if end == -1 else end
            pieces.append(blank(source[position:end]))
        elif source.startswith("/*", position):
            end = source.find("*/", position + 2)
            end = len(source) if end == -1 else end + 2
            pieces.append(blank(source[position:end]))
        elif source[position] in "\"'`":
            end = quoted_end(source, position)
            pieces.append(source[position:end])
        else:
            end = position + 1
            pieces.append(source[position])
        position = end
    return "".join(pieces)


def quoted_end(source, position):
    """Return the end of the string or template literal whose quote is at `position`."""
    quote = source[position]
    index = position + 1
    while index < len(source):
        if source[index] == "\\":
            index += 2
        elif source[index] == quote or (quote != "`" and source[index] == "\n"):
            return index + 1
        else:
            index += 1
    return len(source)


if __name__ == "__main__":
    sys.exit(report(find_problems(repository_root())))
