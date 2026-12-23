#!/usr/bin/env python3
"""The check `texts` (ENG-3.17, CIN-1.4): the text catalog against itself, the code, the registry.

The catalog of each language is the `.ts` files of `browser/src/texts/catalog/<folder>/`, each
text an entry `"<key>": "<text>"` (pieces joined by `+` are one text); English is the reference.
The check fails on:

- a key missing in a language;
- a text that is not a message of the subset of ENG-3.17 (the parser of `browser/src/texts`);
- placeholders that differ between languages, by name and kind. This is how a count without
  `plural` is found: when one language writes it as a plain argument and another as a
  `plural`. A count that is a plain argument in every language passes, since the catalog alone
  does not tell a count from another argument;
- a `plural` without every category of its language (Unicode CLDR: English `one`, `other`;
  Spanish `one`, `many`, `other`);
- a key no code uses: no `.ts` or `.svelte` file of `browser/src` outside the catalog names it
  as a string, and it is not a key `error.<code>.title` or `error.<code>.action` of a code of the
  registry, which `errorTextKeys` reaches from the code;
- a key made from a part (`` `locale.${code}` ``) that the file that makes it does not also name
  as a string: a key is declared where it is used, so that this check finds it. The keys of the
  codes of the registry, which `errorTextKeys` makes, need no declaration;
- a code of the registry (`spec/reference/error-codes.md`), other than a finding of the check,
  that has not both its keys (ERR-5.10);
- a text equal to the English one in another language, without the line `<language> <key>` in
  `texts-same.txt`.

Usage: python3 scripts/ci/check_texts.py
"""
import json
import re
import sys

from repository_files import files_under, read_text, report, repository_root

RULE = "ENG-3.17"
CATALOG = "browser/src/texts/catalog"
CODE = "browser/src"
REGISTRY = "spec/reference/error-codes.md"
SAME_TEXTS = "texts-same.txt"
REFERENCE = "en"
LANGUAGES = {"en": "english", "es": "spanish"}
PLURAL_CATEGORIES = {"en": ("one", "other"), "es": ("one", "many", "other")}
ALL_CATEGORIES = ("zero", "one", "two", "few", "many", "other")

STRING = r'"(?:[^"\\\n]|\\.)*"'
ENTRY = re.compile(rf'"([^"\\\n]+)"\s*:\s*({STRING}(?:\s*\+\s*{STRING})*)')
PIECE = re.compile(STRING)
NAME = re.compile(r"[A-Za-z_][A-Za-z0-9_]*")
REGISTRY_ROW = re.compile(r"^\| `(CYX_[A-Z0-9_]+)` \| `([^`]+)`", re.MULTILINE)
QUOTED = re.compile(r"""["'`]([a-z0-9_]+(?:\.[a-z0-9_]+)+)["'`]""")
MADE = re.compile(r"`((?:[a-z0-9_]+\.)+[a-z0-9_]*)\$\{")


class NotOfTheSubset(Exception):
    """A text that is not a message of the subset of ENG-3.17."""


def catalog_of(root, folder):
    """Return the texts of the catalog in `folder`, by key, in the order of the files."""
    texts = {}
    for relative in files_under(root, f"{CATALOG}/{folder}", [".ts"]):
        for key, pieces in ENTRY.findall(read_text(root, relative)):
            texts[key] = "".join(json.loads(piece) for piece in PIECE.findall(pieces))
    return texts


def skip_spaces(text, offset):
    """Return the offset of the first character at or after `offset` that is not a space."""
    while offset < len(text) and text[offset].isspace():
        offset += 1
    return offset


def read_name(text, offset):
    """Return the name at `offset` and the offset after it."""
    match = NAME.match(text, offset)
    if match is None:
        raise NotOfTheSubset(offset)
    return match.group(0), match.end()


def parse_parts(text, offset, in_plural, found):
    """Read parts up to the end or a closing brace, adding each placeholder to `found`.

    `found` gathers `(name, kind, categories)`: the categories of a `plural`, else None.
    Returns the offset of the closing brace, or of the end.
    """
    while offset < len(text) and text[offset] != "}":
        if text[offset] == "{":
            offset = parse_argument(text, offset, in_plural, found)
        else:
            offset += 1
    return offset


def parse_argument(text, start, in_plural, found):
    """Read one argument from its opening brace; return the offset after its closing brace."""
    name, offset = read_name(text, skip_spaces(text, start + 1))
    offset = skip_spaces(text, offset)
    if text.startswith("}", offset):
        found.append((name, "argument", None))
        return offset + 1
    if not text.startswith(",", offset):
        raise NotOfTheSubset(offset)
    kind, offset = read_name(text, skip_spaces(text, offset + 1))
    offset = skip_spaces(text, offset)
    if kind not in ("plural", "select") or not text.startswith(",", offset):
        raise NotOfTheSubset(offset)
    cases, offset = parse_cases(text, offset + 1, in_plural or kind == "plural", found)
    if "other" not in cases or (kind == "plural" and not cases <= set(ALL_CATEGORIES)):
        raise NotOfTheSubset(start)
    found.append((name, kind, frozenset(cases) if kind == "plural" else None))
    return offset


def parse_cases(text, offset, in_plural, found):
    """Read the cases of a `plural` or `select` and its closing brace."""
    cases = set()
    while True:
        offset = skip_spaces(text, offset)
        if text.startswith("}", offset):
            return cases, offset + 1
        case, offset = read_name(text, offset)
        offset = skip_spaces(text, offset)
        if case in cases or not text.startswith("{", offset):
            raise NotOfTheSubset(offset)
        cases.add(case)
        offset = parse_parts(text, offset + 1, in_plural, found)
        if not text.startswith("}", offset):
            raise NotOfTheSubset(offset)
        offset += 1


def placeholders_of(text):
    """Return the placeholders of a message, or raise `NotOfTheSubset`."""
    found = []
    offset = parse_parts(text, 0, False, found)
    if offset < len(text):
        raise NotOfTheSubset(offset)
    return found


def message_problems(language, key, text, reference_text):
    """Return the problems of one text of a language, against the reference's text."""
    where = f"{RULE}: {language}: {key}"
    try:
        found = placeholders_of(text)
    except NotOfTheSubset:
        return [f"{where}: the text is not a message of the subset"]
    problems = []
    for name, kind, categories in found:
        missing = [case for case in PLURAL_CATEGORIES[language] if case not in (categories or ())]
        if kind == "plural" and missing:
            problems.append(f"{where}: the plural {name} lacks {', '.join(missing)}")
    try:
        expected = {(name, kind) for name, kind, _ in placeholders_of(reference_text)}
    except NotOfTheSubset:
        return problems
    if {(name, kind) for name, kind, _ in found} != expected:
        problems.append(f"{where}: the placeholders differ from those of {REFERENCE}")
    return problems


def catalog_problems(catalogs, same):
    """Return the problems of the catalogs against each other and `texts-same.txt`."""
    reference = catalogs[REFERENCE]
    keys = dict.fromkeys(list(reference) + [key for texts in catalogs.values() for key in texts])
    problems = []
    for language, texts in catalogs.items():
        for key in keys:
            if key not in texts:
                problems.append(f"{RULE}: {language}: {key}: the key is missing")
                continue
            reference_text = reference.get(key, texts[key])
            problems += message_problems(language, key, texts[key], reference_text)
            if language != REFERENCE and texts[key] == reference_text and key in reference:
                if (language, key) not in same:
                    problems.append(
                        f"{RULE}: {language}: {key}: the text equals the English one and"
                        f" {SAME_TEXTS} has no entry for it"
                    )
    return problems


def registry_codes(root):
    """Return the codes of the registry that have texts: every code but the findings."""
    rows = REGISTRY_ROW.findall(read_text(root, REGISTRY))
    return [code for code, kind in rows if not kind.startswith("finding")]


def error_keys(code):
    """Return the two keys of a code of the registry (ERR-5.10)."""
    name = code.removeprefix("CYX_").lower()
    return (f"error.{name}.title", f"error.{name}.action")


def code_files(root):
    """Yield the path and the source of each file outside the catalog."""
    for relative in files_under(root, CODE, [".ts", ".svelte"]):
        if not relative.startswith(CATALOG + "/"):
            yield relative, read_text(root, relative)


def made_key_problems(relative, code, named, keys):
    """Return the keys of `keys` that the file makes from a part without naming them."""
    problems = []
    for start in dict.fromkeys(MADE.findall(code)):
        missing = [key for key in keys if key.startswith(start) and key not in named]
        if missing:
            problems.append(f"{RULE}: {relative}: `{start}${{…}}` makes keys the file does not"
                            f" declare: {', '.join(missing)}")
    return problems


def usage_problems(root, reference, codes):
    """Return the keys no code uses or declares and the codes that use no key."""
    named = set()
    reached = {key for code in codes for key in error_keys(code)}
    declared = [key for key in reference if key not in reached]
    problems = []
    for relative, code in code_files(root):
        named_here = set(QUOTED.findall(code))
        problems += made_key_problems(relative, code, named_here, declared)
        named |= named_here
    problems += [
        f"{RULE}: {REFERENCE}: {key}: no code uses the key"
        for key in reference
        if key not in named and key not in reached
    ]
    for code in codes:
        if not all(key in reference for key in error_keys(code)):
            keys = ", ".join(error_keys(code))
            problems.append(f"{RULE}: {code}: the code has not both its keys {keys}")
    return problems


def same_texts(root):
    """Return the entries `(language, key)` of `texts-same.txt`."""
    entries = set()
    for line in read_text(root, SAME_TEXTS).splitlines():
        if line.strip() and not line.startswith("#"):
            language, _, key = line.strip().partition(" ")
            entries.add((language, key.strip()))
    return entries


def find_problems(root):
    """Return one line per problem found in the repository at `root`."""
    catalogs = {language: catalog_of(root, folder) for language, folder in LANGUAGES.items()}
    problems = catalog_problems(catalogs, same_texts(root))
    return problems + usage_problems(root, catalogs[REFERENCE], registry_codes(root))


if __name__ == "__main__":
    sys.exit(report(find_problems(repository_root())))
