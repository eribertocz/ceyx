#!/usr/bin/env python3
"""The styles part of the check `boundaries` (CIN-1.4): styles only from the design tokens.

It reads the rules of the `<style>` blocks of every `.svelte` file and of every `.css` file under
`browser/src`, comments left out, against the tokens document. It fails:

- when a style uses a custom property (`var(--…)`) that is neither one the door `design/`
  generates from the tokens document nor one declared in the same file, or when a style
  declares a custom property the door generates: either way the custom properties in use would
  differ from the document (DSG-1.4). The names are those of `stylesheetOf` of the door: the path
  of the token joined by `-`, without the theme; one per part of a typography value; and
  `--row` and `--panel-header`, the value of the density;
- when a rule sets `color`, `fill`, `stroke`, `border-color` or `outline-color`, and
  `background` or `background-color`, each to a color token alone (`var(--color-…)`), and that
  pair (foreground, background) is not declared in `$extensions.ceyx.pairs` of every theme
  (DSG-2.4). A rule that sets one side only uses no pair.

Literal values in a style are the work of `browser/scripts/check-design-literals.mjs`
(DSG-1.3, ENG-3.15), which `boundaries` also runs.

Usage: python3 scripts/ci/check_styles.py
"""
import json
import re
import sys

from repository_files import files_under, read_text, report, repository_root

RULE_PROPERTIES = "DSG-1.4"
RULE_PAIRS = "DSG-2.4"
TOKENS = "contracts/design-tokens/ceyx.design_tokens.json"
THEMES = ("light", "dark", "high-contrast-light", "high-contrast-dark")
TYPOGRAPHY_PARTS = ("font-family", "font-size", "font-weight", "letter-spacing", "line-height")
PER_DENSITY = ("row", "panel-header")
FOREGROUND_PROPERTIES = ("color", "fill", "stroke", "border-color", "outline-color")
BACKGROUND_PROPERTIES = ("background", "background-color")

COMMENT = re.compile(r"/\*.*?\*/|<!--.*?-->", re.DOTALL)
STYLE_BLOCK = re.compile(r"<style[^>]*>(.*?)</style>", re.DOTALL)
RULE_BODY = re.compile(r"\{([^{}]*)\}")
DECLARATION = re.compile(r"(--[\w-]+|[a-z-]+)\s*:\s*([^;]*)")
VARIABLE = re.compile(r"var\(\s*(--[\w-]+)")
# A value that is one color token and nothing else; `var(--color-text) !important` is not one,
# so a rule that sets it uses no pair.
TOKEN_ALONE = re.compile(r"var\(\s*(--[\w-]+)\s*\)")


def token_paths(tree, path):
    """Yield the path and the type of every token of `tree`, at any depth, in order."""
    for name, node in tree.items():
        if name.startswith("$") or not isinstance(node, dict):
            continue
        if "$value" in node:
            yield path + [name], node.get("$type")
        else:
            yield from token_paths(node, path + [name])


def generated_properties(document):
    """Return the custom properties the door `design/` generates, and for each color, its name.

    The name of a color is its path under `color`, joined by `.`, as the pairs name it.
    """
    properties, colors = {"--" + group for group in PER_DENSITY}, {}
    for path, token_type in token_paths(document, []):
        within = path[1:] if path[0] in THEMES else path
        name = "--" + "-".join(within)
        if token_type == "typography":
            properties.update(f"{name}-{part}" for part in TYPOGRAPHY_PARTS)
            continue
        properties.add(name)
        if path[0] in THEMES and within[0] == "color":
            colors[name] = ".".join(within[1:])
    return properties, colors


def declared_pairs(document):
    """Return the pairs (foreground, background) declared in every theme."""
    sets = []
    for theme in THEMES:
        pairs = document.get(theme, {}).get("$extensions", {}).get("ceyx", {}).get("pairs", [])
        sets.append({(pair.get("foreground"), pair.get("background")) for pair in pairs})
    return set.intersection(*sets)


def styles_of(relative, text):
    """Return the parts of a file that hold rules, each as its offset and its text."""
    readable = COMMENT.sub(lambda comment: re.sub(r"[^\n]", " ", comment.group(0)), text)
    if relative.endswith(".css"):
        return readable, [(0, readable)]
    return readable, [(match.start(1), match.group(1)) for match in STYLE_BLOCK.finditer(readable)]


def rules_of(relative, text):
    """Return each rule of the file as its line and its declarations (property, value)."""
    readable, styles = styles_of(relative, text)
    rules = []
    for offset, style in styles:
        for body in RULE_BODY.finditer(style):
            start = offset + body.start()
            declarations = [
                (match.group(1), match.group(2).strip())
                for match in DECLARATION.finditer(body.group(1))
            ]
            rules.append((readable.count("\n", 0, start) + 1, declarations))
    return rules


def color_side(declarations, names, colors):
    """Return the color names that the properties `names` of a rule are set to, alone."""
    found = []
    for name, value in declarations:
        alone = TOKEN_ALONE.fullmatch(value)
        if name in names and alone and alone.group(1) in colors:
            found.append(colors[alone.group(1)])
    return found


def file_problems(relative, text, properties, colors, pairs):
    """Return the problems of one `.svelte` or `.css` file."""
    rules = rules_of(relative, text)
    local = {name for _, declarations in rules for name, _ in declarations if name.startswith("--")}
    problems = []
    for line, declarations in rules:
        where = f"{relative}:{line}"
        for name, value in declarations:
            if name in properties:
                problems.append(f"{RULE_PROPERTIES}: {where}: declares {name}, a design token")
            for used in VARIABLE.findall(value):
                if used not in properties and used not in local:
                    problems.append(f"{RULE_PROPERTIES}: {where}: {used} is not a design token")
        foregrounds = color_side(declarations, FOREGROUND_PROPERTIES, colors)
        backgrounds = color_side(declarations, BACKGROUND_PROPERTIES, colors)
        for foreground in foregrounds:
            for background in backgrounds:
                if (foreground, background) not in pairs:
                    problems.append(
                        f"{RULE_PAIRS}: {where}: {foreground} on {background} is not a declared pair"
                    )
    return problems


def find_problems(root):
    """Return one line per problem found in the repository at `root`."""
    document = json.loads(read_text(root, TOKENS))
    properties, colors = generated_properties(document)
    pairs = declared_pairs(document)
    problems = []
    for relative in files_under(root, "browser/src", [".svelte", ".css"]):
        problems += file_problems(relative, read_text(root, relative), properties, colors, pairs)
    return problems


if __name__ == "__main__":
    sys.exit(report(find_problems(repository_root())))
