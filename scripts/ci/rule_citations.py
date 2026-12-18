"""The rules of the specification and the tests and cases that cite them (TST-1.1, CFS-1.3).

- The rules are the identifiers of the column `Rules` of the table under `## Rules` of
  `spec/INDEX.md`, in the order of the table; each row is one section.
- A test cites the rules its name starts with: without a leading `test_`, one or more
  `<prefix>_<n>_<m>_` in lower case (`err_1_8_err_1_4_x` cites ERR-1.8 and ERR-1.4).
- The tests are the Rust functions under `crates/` with `#[test]` or `#[tokio::test…]` and
  without `#[ignore…]`, and the Python functions `test_*` of the files `test_*.py` under
  `scripts/` and `conformance/` not decorated with a skip of `unittest`, and the calls
  `test("…")` and `it("…")` of the files `*.test.ts` and `*.end-to-end.ts` under
  `browser/tests/` whose first argument is a string literal, outside a `describe.skip`,
  `describe.skipIf`, `describe.runIf`, `describe.todo`, `describe.fixme` or `xdescribe`, with or
  without a leading `test.`; `test.skip`, `it.skip`, `test.todo`, `it.todo`, `test.fixme`,
  `xtest` and `xit` are not such calls. A conformance case of `conformance/cases/` cites the rules of its
  field `rules`.
- The rules of the prefixes of TST-1.7 never need a test.
"""
import ast
import json
import re
from dataclasses import dataclass

from git_history import git
from repository_files import files_under, read_text
from rust_source import attributes, code_only

INDEX = "spec/INDEX.md"
RULES_HEADING = "## Rules"
RULES_COLUMN = "Rules"
EXEMPT_PREFIXES = ("PRI", "CNV", "ENG", "TST", "CFS", "CIN", "FLU", "RDM")
RULE = re.compile(r"\b[A-Z]{2,4}-[0-9]+\.[0-9]+\b")
RANGE = re.compile(r"\b([A-Z]{2,4}-[0-9]+\.[0-9]+)\s+to\s+([A-Z]{2,4}-[0-9]+\.[0-9]+)\b")
CITATION = re.compile(r"([a-z]{2,4})_([0-9]+)_([0-9]+)_")
ISSUE_RULES_HEADING = re.compile(r"^##\s+Rule IDs\s*$")
HEADING_OF_LEVEL_TWO_OR_LESS = re.compile(r"^#{1,2}\s")
RUST_FUNCTION = re.compile(r"\bfn\s+([A-Za-z_][A-Za-z0-9_]*)")
RUST_QUALIFIER = re.compile(r"(?:\bpub\s*(?:\([^()]*\))?|\basync|\bconst|\bunsafe|\bextern)\s*$")
TEST_ATTRIBUTE = re.compile(r"^#\[\s*(?:test\s*\]|tokio\s*::\s*test\b)")
IGNORE_ATTRIBUTE = re.compile(r"^#\[\s*ignore\b")
SKIPS = {"skip", "skipIf", "skipUnless"}
FUNCTIONS = (ast.FunctionDef, ast.AsyncFunctionDef)
BROWSER_TESTS = "browser/tests"
BROWSER_TEST_SUFFIXES = [".test.ts", ".end-to-end.ts"]
BROWSER_TEST_CALLS = {"test", "it"}
BROWSER_SKIPPED_GROUPS = {"xdescribe"}
BROWSER_SKIPPED_GROUP_MODIFIERS = {"skip", "skipIf", "runIf", "todo", "fixme"}
SCRIPT_TOKEN = re.compile(
    r"(?P<space>\s+)|(?P<line_comment>//[^\n]*)|(?P<block_comment>/\*.*?(?:\*/|\Z))"
    r"|(?P<string>'(?:\\.|[^'\\\n])*'|\"(?:\\.|[^\"\\\n])*\")"
    r"|(?P<name>[A-Za-z_$][A-Za-z0-9_$]*)|(?P<number>[0-9][0-9A-Za-z_.]*)|(?P<other>.)",
    re.DOTALL,
)
REGEX_BODY = re.compile(r"/(?:\\.|\[(?:\\.|[^\]\\\n])*\]|[^/\\\n\[])+/[A-Za-z]*")
TEMPLATE_TEXT = re.compile(r"(?:\\.|\$(?!\{)|[^`\\$])*", re.DOTALL)
VALUE_ENDS = {")", "]", "}"}
PARENTHESIS_DEPTH = {("other", "("): 1, ("other", ")"): -1}


def is_exempt(rule):
    """Whether `rule` is of a prefix of TST-1.7, whose rules never need a test."""
    return rule.split("-", 1)[0] in EXEMPT_PREFIXES


def table_column(text, column, heading=None):
    """Return the cells of `column` of the first table of `text`, after `heading` when given."""
    lines = text.split("\n")
    if heading is not None:
        lines = lines[lines.index(heading) + 1 :] if heading in lines else []
    cells = []
    position = None
    for line in lines:
        if not line.startswith("|"):
            if position is not None:
                break
            continue
        row = [cell.strip() for cell in line.strip().strip("|").split("|")]
        if position is None:
            position = row.index(column) if column in row else -1
        elif position >= 0 and len(row) > position and not set(row[0]) <= set("-: "):
            cells.append(row[position])
    return cells


def index_sections(index_text):
    """Return the rules of each section of the index, in the order of the table."""
    return [RULE.findall(cell) for cell in table_column(index_text, RULES_COLUMN, RULES_HEADING)]


def cited_rules(name):
    """Return the rules a test name cites, in order: the identifiers it starts with."""
    rest = name.removeprefix("test_")
    rules = []
    while match := CITATION.match(rest):
        rules.append(f"{match.group(1).upper()}-{match.group(2)}.{match.group(3)}")
        rest = rest[match.end() :]
    return rules


def issue_rules(body, sections):
    """Return (rules, unknown identifiers) of the `## Rule IDs` section of an issue body.

    `<A> to <B>` with both in one section of the index counts as every rule from A to B.
    """
    text = rule_ids_section(body)
    known = {rule for section in sections for rule in section}
    named = []
    for match in RULE.finditer(text):
        named.append(match.group(0))
    for match in RANGE.finditer(text):
        named.extend(rules_between(match.group(1), match.group(2), sections))
    ordered = [rule for section in sections for rule in section if rule in named]
    unknown = [rule for rule in dict.fromkeys(named) if rule not in known]
    return list(dict.fromkeys(ordered)), unknown


def rule_ids_section(body):
    """Return the text of the `## Rule IDs` section, up to the next heading of level 2 or less."""
    found = []
    inside = False
    for line in body.replace("\r\n", "\n").split("\n"):
        if ISSUE_RULES_HEADING.match(line):
            inside = True
        elif inside and HEADING_OF_LEVEL_TWO_OR_LESS.match(line):
            break
        elif inside:
            found.append(line)
    return "\n".join(found)


def rules_between(first, last, sections):
    """Return the rules from `first` to `last` when both are in one section, else none."""
    for section in sections:
        if first in section and last in section:
            return section[section.index(first) : section.index(last) + 1]
    return []


@dataclass(frozen=True)
class Citation:
    """A test or a case, the file that holds it and the rules it cites."""

    file: str
    kind: str
    name: str
    rules: list


class WorkingTree:
    """The files of a folder on disk."""

    def __init__(self, root):
        self.root = root

    def paths(self, folder, suffixes):
        """Return the sorted paths under `folder` whose names end with one of `suffixes`."""
        return files_under(self.root, folder, suffixes)

    def read(self, path):
        """Return the text of the file at `path`, or None when there is none."""
        try:
            return read_text(self.root, path)
        except FileNotFoundError:
            return None


class CommitTree:
    """The files of a commit, read with `git` from a checkout with its whole history."""

    def __init__(self, commit):
        self.commit = commit
        listing = git("ls-tree", "-r", "--full-tree", "--name-only", "-z", commit)
        self.all_paths = sorted(path for path in listing.split("\0") if path)

    def paths(self, folder, suffixes):
        """Return the sorted paths under `folder` whose names end with one of `suffixes`."""
        prefix = folder.rstrip("/") + "/"
        return [
            path
            for path in self.all_paths
            if path.startswith(prefix) and path.endswith(tuple(suffixes))
        ]

    def read(self, path):
        """Return the text of the file at `path`, or None when there is none."""
        if path not in self.all_paths:
            return None
        return git("show", f"{self.commit}:{path}")


def citations(tree):
    """Return every test and case of `tree` with the rules it cites."""
    found = []
    for path in tree.paths("crates", [".rs"]):
        found += [
            Citation(path, "test", name, cited_rules(name)) for name in rust_tests(tree.read(path))
        ]
    for folder in ("scripts", "conformance"):
        for path in tree.paths(folder, [".py"]):
            if path.rsplit("/", 1)[-1].startswith("test_"):
                found += [
                    Citation(path, "test", name, cited_rules(name))
                    for name in python_tests(tree.read(path))
                ]
    for path in tree.paths(BROWSER_TESTS, BROWSER_TEST_SUFFIXES):
        found += [
            Citation(path, "test", name, cited_rules(name))
            for name in browser_tests(tree.read(path))
        ]
    for path in tree.paths("conformance/cases", [".json"]):
        name, rules = case_rules(tree.read(path))
        found.append(Citation(path, "case", name, rules))
    return found


def rust_tests(source):
    """Return the names of the test functions of a Rust file, outside comments and strings."""
    code = code_only(source)
    ends = {offset + len(text): text for _, offset, text in attributes(code)}
    names = []
    for match in RUST_FUNCTION.finditer(code):
        found = attributes_before(code, match.start(), ends)
        is_test = any(TEST_ATTRIBUTE.match(text) for text in found)
        if is_test and not any(IGNORE_ATTRIBUTE.match(text) for text in found):
            names.append(match.group(1))
    return names


def attributes_before(code, position, ends):
    """Return the outer attributes and qualifiers that lead to the function at `position`."""
    found = []
    while True:
        before = code[:position].rstrip()
        qualifier = RUST_QUALIFIER.search(before)
        if qualifier:
            position = qualifier.start()
        elif len(before) in ends and ends[len(before)].startswith("#["):
            text = ends[len(before)]
            found.append(text)
            position = len(before) - len(text)
        else:
            return found


def python_tests(source):
    """Return the names `test_*` of the functions of a Python file that no skip decorates.

    A skip on a class skips every method of it.
    """
    tree = ast.parse(source)
    skipped = set()
    for node in ast.walk(tree):
        if isinstance(node, (ast.ClassDef, *FUNCTIONS)) and is_skipped(node):
            skipped.update(id(inner) for inner in ast.walk(node))
    return [
        node.name
        for node in ast.walk(tree)
        if isinstance(node, FUNCTIONS) and node.name.startswith("test_") and id(node) not in skipped
    ]


def is_skipped(node):
    """Whether a decorator of `node` is a skip of `unittest`, in any form."""
    for decorator in node.decorator_list:
        target = decorator.func if isinstance(decorator, ast.Call) else decorator
        name = target.attr if isinstance(target, ast.Attribute) else getattr(target, "id", "")
        if name in SKIPS:
            return True
    return False


def script_tokens(source):
    """Return the tokens of a TypeScript file as (kind, text), without spaces and comments.

    A string literal is one token of kind `string`; a template literal is one token of kind
    `template` and the tokens of its substitutions follow it; a regular expression is one token
    of kind `regex`. Brace depths tell where a substitution ends.
    """
    tokens = []
    templates = []
    position = 0
    while position < len(source):
        if source[position] == "`" or (templates and templates[-1] == 0 and source[position] == "}"):
            if source[position] == "}":
                templates.pop()
            position = template_part_end(source, position + 1, templates)
            tokens.append(("template", "`"))
            continue
        match = SCRIPT_TOKEN.match(source, position)
        kind, text = match.lastgroup, match.group(0)
        if kind == "other" and text == "/" and starts_value(tokens):
            regex = REGEX_BODY.match(source, position)
            kind, text = ("regex", regex.group(0)) if regex else (kind, text)
        if kind == "other" and templates and text in "{}":
            templates[-1] += 1 if text == "{" else -1
        if kind not in ("space", "line_comment", "block_comment"):
            tokens.append((kind, text))
        position += len(text)
    return tokens


def template_part_end(source, position, templates):
    """Return where the text of a template literal from `position` ends.

    At a substitution, it opens one level in `templates` and ends after `${`.
    """
    position = TEMPLATE_TEXT.match(source, position).end()
    if source.startswith("${", position):
        templates.append(0)
        return position + 2
    return position + 1


def starts_value(tokens):
    """Whether a `/` after `tokens` starts a regular expression rather than a division."""
    if not tokens:
        return True
    kind, text = tokens[-1]
    if kind in ("name", "number", "string", "template", "regex"):
        return kind == "name" and text in ("return", "typeof", "case", "in", "of", "void")
    return text not in VALUE_ENDS


def browser_tests(source):
    """Return the names of the browser tests of a file: `test("…")` and `it("…")` that run."""
    tokens = script_tokens(source)
    skipped = skipped_spans(tokens)
    names = []
    for index, (kind, text) in enumerate(tokens[:-2]):
        if kind != "name" or text not in BROWSER_TEST_CALLS or follows_dot(tokens, index):
            continue
        if tokens[index + 1][1] != "(" or tokens[index + 2][0] != "string":
            continue
        if not any(start <= index < end for start, end in skipped):
            names.append(ast.literal_eval(tokens[index + 2][1]))
    return names


def follows_dot(tokens, index):
    """Whether the token at `index` is a member: it comes after a `.`."""
    return index > 0 and tokens[index - 1] == ("other", ".")


def skipped_spans(tokens):
    """Return (start, end) of the token spans of the arguments of every skipped group."""
    spans = []
    for index, (kind, text) in enumerate(tokens):
        if kind != "name" or (follows_dot(tokens, index) and not is_test_member(tokens, index)):
            continue
        after = index + 1
        if text == "describe" and tokens[after : after + 1] == [("other", ".")]:
            modifier = tokens[after + 1 : after + 2]
            if modifier and modifier[0][1] in BROWSER_SKIPPED_GROUP_MODIFIERS:
                spans.append((index, calls_end(tokens, after + 2)))
        elif text in BROWSER_SKIPPED_GROUPS:
            spans.append((index, calls_end(tokens, after)))
    return spans


def is_test_member(tokens, index):
    """Whether the token at `index` is a member of a bare `test`: `test.describe` of Playwright."""
    return index > 1 and tokens[index - 2] == ("name", "test") and not follows_dot(tokens, index - 2)


def calls_end(tokens, index):
    """Return the index after the chain of argument lists `(…)(…)` that starts at `index`."""
    while index < len(tokens) and tokens[index][1] == "(":
        depth = 0
        for position in range(index, len(tokens)):
            depth += PARENTHESIS_DEPTH.get(tokens[position], 0)
            if depth == 0:
                index = position + 1
                break
        else:
            return len(tokens)
    return index


def case_rules(text):
    """Return (id, rules) of a conformance case; a case that cannot be read cites nothing."""
    try:
        case = json.loads(text)
    except json.JSONDecodeError:
        return "", []
    if not isinstance(case, dict):
        return "", []
    rules = case.get("rules")
    name = case.get("id") if isinstance(case.get("id"), str) else ""
    if not isinstance(rules, list):
        return name, []
    return name, [rule for rule in rules if isinstance(rule, str)]
