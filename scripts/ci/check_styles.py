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

- when a style moves something (`transition`, `animation`, `view-transition-name`, `@keyframes`,
  `@view-transition`, `@starting-style`) or a script or a component does (`.animate(`,
  `startViewTransition`, `svelte/animate`, `svelte/motion`, `svelte/transition`) outside the one
  grammar of movement, the folder `movement/` of the base components (UXQ-5.1). A `transition`
  or an `animation` of `none` moves nothing. The scripts of the door `design_layer/` and of
  `router/`, which only name what they stop, are not read for it;
- when a style of a screen, a `.svelte` or `.css` file of `shell/` or `administration/`, sets a
  property that is not one of layout: the look lives in the design layer and in the base
  components (UXQ-6.1).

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
RULE_MOVEMENT = "UXQ-5.1"
RULE_LAYOUT = "UXQ-6.1"
TOKENS = "contracts/design-tokens/ceyx.design_tokens.json"
THEMES = ("light", "dark", "high-contrast-light", "high-contrast-dark")
TYPOGRAPHY_PARTS = ("font-family", "font-size", "font-weight", "letter-spacing", "line-height")
PER_DENSITY = ("row", "panel-header")
FOREGROUND_PROPERTIES = ("color", "fill", "stroke", "border-color", "outline-color")
BACKGROUND_PROPERTIES = ("background", "background-color")

SOURCES = "browser/src"
MOVEMENT_FOLDER = SOURCES + "/base_components/movement/"
SCREEN_FOLDERS = (SOURCES + "/shell/", SOURCES + "/administration/")
# The scripts that name a movement only to stop it, or to say what the browser may do.
NOT_READ_FOR_MOVEMENT = (SOURCES + "/design_layer/", SOURCES + "/router/")
MOVING_PROPERTY = re.compile(r"(?:-webkit-)?(?:transition|animation|view-transition)(?:-[a-z-]+)?")
MOVING_RULE = re.compile(r"@(?:-webkit-)?(?:keyframes|view-transition|starting-style)\b")
MOVING_SCRIPT = re.compile(
    r"\.animate\s*\(|\bstartViewTransition\b|[\"']svelte/(?:animate|motion|transition)[\"']"
    r"|\bstyle:(?:transition|animation)[\w-]*"
)
# The properties of layout, the only ones a screen sets: where a thing is, how much room it has
# and what it does with what does not fit (UXQ-6.1).
LAYOUT_PROPERTIES = re.compile(
    r"display|position|float|clear|box-sizing|z-index|order|contain|isolation|visibility"
    r"|(?:min-|max-)?(?:inline-size|block-size|width|height)|aspect-ratio"
    r"|(?:margin|padding|inset|scroll-margin|scroll-padding)(?:-(?:block|inline)(?:-(?:start|end))?)?"
    r"|flex(?:-[a-z]+)?|grid(?:-[a-z-]+)?|gap|row-gap|column-gap"
    r"|(?:align|justify|place)-(?:content|items|self)"
    r"|overflow(?:-[a-z]+)?|overscroll-behavior(?:-[a-z]+)?|scrollbar-(?:width|gutter)|scroll-snap-[a-z]+"
    r"|text-align|text-overflow|white-space|overflow-wrap|list-style|object-(?:fit|position)"
    r"|pointer-events|--[\w-]+"
)

COMMENT = re.compile(r"/\*.*?\*/|<!--.*?-->", re.DOTALL)
STYLE_BLOCK = re.compile(r"<style[^>]*>(.*?)</style>", re.DOTALL)
LINE_COMMENT = re.compile(r"(?<![:\w])//[^\n]*")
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


def blank(comment):
    """Return spaces in the place of `comment`, a match, so that every line keeps its number."""
    return re.sub(r"[^\n]", " ", comment.group(0))


def styles_of(relative, text):
    """Return the parts of a file that hold rules, each as its offset and its text."""
    readable = COMMENT.sub(blank, text)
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


def movement_problems(relative, text, rules):
    """Return the movements of one file outside the one grammar of movement (UXQ-5.1)."""
    if relative.startswith(MOVEMENT_FOLDER):
        return []
    readable = LINE_COMMENT.sub(blank, COMMENT.sub(blank, text))
    found = [
        (line, name)
        for line, declarations in rules
        for name, value in declarations
        if MOVING_PROPERTY.fullmatch(name) and value != "none"
    ]
    patterns = [] if relative.endswith(".ts") else [MOVING_RULE]
    if not relative.startswith(NOT_READ_FOR_MOVEMENT) and not relative.endswith(".css"):
        patterns.append(MOVING_SCRIPT)
    for pattern in patterns:
        for match in pattern.finditer(readable):
            found.append((readable.count("\n", 0, match.start()) + 1, match.group(0)))
    return [
        f"{RULE_MOVEMENT}: {relative}:{line}: {name} moves something outside {MOVEMENT_FOLDER}"
        for line, name in sorted(found)
    ]


def layout_problems(relative, rules):
    """Return the properties a screen sets that are not of layout (UXQ-6.1)."""
    if not relative.startswith(SCREEN_FOLDERS):
        return []
    return [
        f"{RULE_LAYOUT}: {relative}:{line}: a screen sets {name}, which is not layout"
        for line, declarations in rules
        for name, _ in declarations
        if not LAYOUT_PROPERTIES.fullmatch(name)
    ]


def find_problems(root):
    """Return one line per problem found in the repository at `root`."""
    document = json.loads(read_text(root, TOKENS))
    properties, colors = generated_properties(document)
    pairs = declared_pairs(document)
    problems = []
    for relative in files_under(root, SOURCES, [".svelte", ".css", ".ts"]):
        text = read_text(root, relative)
        rules = [] if relative.endswith(".ts") else rules_of(relative, text)
        problems += movement_problems(relative, text, rules)
        if not relative.endswith(".ts"):
            problems += file_problems(relative, text, properties, colors, pairs)
            problems += layout_problems(relative, rules)
    return problems


if __name__ == "__main__":
    sys.exit(report(find_problems(repository_root())))
