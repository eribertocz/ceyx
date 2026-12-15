#!/usr/bin/env python3
"""The check `palette` (DSG-3.5, CIN-1.4): the colors of the tokens document, in the four themes.

For each theme it checks the contrast of every pair `$extensions.ceyx.pairs` declares, against
DSG-2.1 and, in high contrast, DSG-1.5 (DSG-2.4), and prints beside each pair its APCA lightness
contrast (Lc, APCA-W3 0.0.98G-4g of the working draft of WCAG 3) as information that fails
nothing. For each categorical palette under `color.chart` it checks the separations of DSG-3.2
and prints their seven matrices, the outline steps of DSG-3.6 and the distances of DSG-3.8.
It draws the sheet of each palette (DSG-3.12), writes it as `palette-<name>.svg` in the folder
given by `--sheets`, and compares it byte for byte with `spec/interface/reference/` when the
approved one is there.

A slot `N` of a palette is the token `color.chart.<palette>.<N>`, its fill; its outline step,
when it has one, is the token `color.chart.<palette>.outline.<N>`, and it must be the step
DSG-3.6 derives (issue #374). The document holds no scale of DSG-3.4, so the text colors of
DSG-3.9 are not checked (issue #374). The color science is `palette_colors.py`.

Usage: python3 scripts/ci/check_palette.py [--tokens PATH] [--sheets FOLDER]
"""
import argparse
import itertools
import json
import pathlib
import sys

from palette_colors import NORMAL, apca, contrast, derived_step, distance

RULE_PAIRS, RULE_SEPARATION, RULE_OUTLINE = "DSG-2.4", "DSG-3.2", "DSG-3.6"
RULE_RESERVED, RULE_SHEET = "DSG-3.8", "DSG-3.12"
THEMES = ("light", "dark", "high-contrast-light", "high-contrast-dark")
DARK_THEMES = ("dark", "high-contrast-dark")
TOKENS = "contracts/design-tokens/ceyx.design_tokens.json"
APPROVED_SHEETS = "spec/interface/reference"
SLOTS = tuple(str(slot) for slot in range(1, 9))
RESERVED = ("positive", "negative", "highlight")

# The least contrast of each kind of pair: in the themes of DSG-2.1, and in high contrast.
LEAST_CONTRAST = {"text": (4.5, 7.0), "large_text": (3.0, 7.0), "mark": (3.0, 4.5)}

# The least separation (OKLab distance x 100) of two slots under each vision (DSG-3.2), and
# of a slot from a reserved color (DSG-3.8), as the maintainer chose them (#418). A problem
# writes a limit as given, without rounding.
VISIONS = (NORMAL,) + tuple((kind, severity) for severity in (1.0, 0.6)
                            for kind in ("protan", "deutan", "tritan"))
LEAST_SEPARATION = {None: 10.5, 1.0: 5.5, 0.6: 7.5}
LEAST_RESERVED_DISTANCE = 10.5

# The geometry of a cell of the sheet (DSG-3.12), in px.
CELL_WIDTH, CELL_HEIGHT, PADDING = 56, 72, 8
BAR_WIDTH, BAR_HEIGHT, LINE_Y, LINE_WIDTH, POINT_Y, POINT_RADIUS = 40, 24, 44, 2, 60, 4


def vision_name(vision):
    """Return the name of `vision` as the output writes it."""
    return "normal vision" if vision == NORMAL else f"{vision[0]} at severity {vision[1]}"


def resolve(document, value):
    """Return the hex of a color value, following aliases `{<path>}` through `document`."""
    followed = set()
    while isinstance(value, str) and value not in followed:
        followed.add(value)
        node = document
        for name in value.strip("{}").split("."):
            node = node.get(name, {}) if isinstance(node, dict) else {}
        value = node.get("$value")
    return value.get("hex") if isinstance(value, dict) else None


def colors_of(document, theme):
    """Return the hex of every color token of the color group of `theme`, at any depth.

    A color is named by its path under `color` joined by `.` (`text`, `chart.ceyx.1`), as the
    pairs name it and as `check_styles.py` reads it.
    """
    colors = {}
    pending = [((), document.get(theme, {}).get("color", {}))]
    while pending:
        path, group = pending.pop(0)
        for name, node in group.items():
            if not isinstance(node, dict) or name.startswith("$"):
                continue
            if "$value" in node:
                colors[".".join(path + (name,))] = resolve(document, node["$value"])
            else:
                pending.append((path + (name,), node))
    return colors


def palettes_of(document, theme):
    """Return each palette of `theme` as its name, its fills and its outline steps."""
    palettes = []
    for name, group in document.get(theme, {}).get("color", {}).get("chart", {}).items():
        fills = {slot: resolve(document, group.get(slot, {}).get("$value")) for slot in SLOTS}
        outlines = {
            slot: resolve(document, token.get("$value"))
            for slot, token in group.get("outline", {}).items()
        }
        palettes.append((name, fills, outlines))
    return palettes


def least_contrast(kind, theme):
    """Return the least contrast of a pair of `kind` in `theme` (DSG-2.1, DSG-1.5)."""
    return LEAST_CONTRAST[kind][1 if theme.startswith("high-contrast") else 0]


def pair_lines(document, theme):
    """Check the pairs of `theme` (DSG-2.4): return its information lines and its problems."""
    colors = colors_of(document, theme)
    pairs = document.get(theme, {}).get("$extensions", {}).get("ceyx", {}).get("pairs", [])
    lines, problems = [], []
    for pair in pairs:
        foreground, background = pair.get("foreground"), pair.get("background")
        kind = pair.get("kind")
        name = f"{theme}: {foreground} on {background} ({kind})"
        if kind not in LEAST_CONTRAST:
            problems.append(f"{RULE_PAIRS}: {name}: the kind is not text, large_text or mark")
            continue
        if colors.get(foreground) is None or colors.get(background) is None:
            problems.append(
                f"{RULE_PAIRS}: {name}: a color of the pair is not a color of the theme"
            )
            continue
        ratio = contrast(colors[foreground], colors[background])
        least = least_contrast(kind, theme)
        lightness_contrast = apca(colors[foreground], colors[background])
        lines.append(
            f"{RULE_PAIRS} {name}: {ratio:.2f}:1 (at least {least:g}:1),"
            f" Lc {lightness_contrast:.0f}"
        )
        if ratio < least:
            problems.append(f"{RULE_PAIRS}: {name}: {ratio:.2f}:1, under {least:g}:1")
    return lines, problems


def matrix_lines(fills, vision):
    """Return the lines of the matrix of the separations of the slots under `vision`."""
    lines = ["    " + "".join(f"{slot:>7}" for slot in SLOTS)]
    for first in SLOTS:
        apart = [distance(fills[first], fills[second], vision) for second in SLOTS]
        cells = [
            "      -" if slot == first else f"{value:7.1f}" for slot, value in zip(SLOTS, apart)
        ]
        lines.append(f"{first:>4}" + "".join(cells))
    return lines


def separation_lines(theme, name, fills):
    """Check the separations of one palette (DSG-3.2): return its matrices and its problems."""
    lines, problems = [], []
    for vision in VISIONS:
        least = LEAST_SEPARATION[vision[1]]
        lines.append(f"{RULE_SEPARATION} {theme} {name}, {vision_name(vision)}:")
        lines += matrix_lines(fills, vision)
        for first, second in itertools.combinations(SLOTS, 2):
            apart = distance(fills[first], fills[second], vision)
            if apart < least:
                problems.append(
                    f"{RULE_SEPARATION}: {theme}: {name} slots {first} and {second} are"
                    f" {apart:.1f} apart under {vision_name(vision)}, under {least:g}"
                )
    return lines, problems


def slot_outline_problems(where, theme, fill, step, surface):
    """Check the outline step `step` (None without one) of the slot whose fill is `fill`."""
    least = least_contrast("mark", theme)
    ratio = contrast(fill, surface)
    if ratio >= least:
        if step is None:
            return []
        return [f"{where} passes by its fill ({ratio:.2f}:1) and has an outline step"]
    derived = derived_step(fill, surface, least, theme in DARK_THEMES)
    if step is None:
        return [
            f"{where}: its fill is {ratio:.2f}:1, under {least:g}:1, and it has no outline step"
            f" (derived: {derived})"
        ]
    if step.lower() != derived:
        return [f"{where}: its outline step is {step}, not the derived {derived}"]
    return []


def reserved_problems(theme, name, fills, colors):
    """Check that no slot is near a reserved color of `theme` (DSG-3.8)."""
    problems = []
    for slot, reserved in itertools.product(SLOTS, RESERVED):
        apart = distance(fills[slot], colors[reserved])
        if apart < LEAST_RESERVED_DISTANCE:
            problems.append(
                f"{RULE_RESERVED}: {theme}: {name} slot {slot} is {apart:.1f} from {reserved},"
                f" under {LEAST_RESERVED_DISTANCE:g}"
            )
    return problems


def palette_lines(document, theme):
    """Check every palette of `theme`: return the information lines and the problems."""
    colors = colors_of(document, theme)
    missing = [name for name in ("surface",) + RESERVED if colors.get(name) is None]
    if missing:
        return [], [f"{RULE_SEPARATION}: {theme}: the theme has no color {', '.join(missing)}"]
    lines, problems = [], []
    for name, fills, outlines in palettes_of(document, theme):
        absent = [slot for slot in SLOTS if fills[slot] is None]
        if absent:
            problems.append(f"{RULE_SEPARATION}: {theme}: {name} has no slot {', '.join(absent)}")
            continue
        matrices, separation = separation_lines(theme, name, fills)
        lines += matrices
        problems += separation
        for slot in SLOTS:
            where = f"{RULE_OUTLINE}: {theme}: {name} slot {slot}"
            step = outlines.get(slot)
            problems += slot_outline_problems(where, theme, fills[slot], step, colors["surface"])
        problems += reserved_problems(theme, name, fills, colors)
    return lines, problems


def sheet_cell(column, top, fill, step):
    """Return the SVG elements of the cell of one slot: a bar, a line and a point."""
    left = column * CELL_WIDTH + PADDING
    mark = step or fill
    inset = 0 if step is None else 0.5
    outline = "" if step is None else f' stroke="{step}" stroke-width="1"'
    bar = (
        f'<rect x="{left + inset:g}" y="{top + PADDING + inset:g}"'
        f' width="{BAR_WIDTH - 2 * inset:g}" height="{BAR_HEIGHT - 2 * inset:g}"'
        f' fill="{fill}"{outline}/>'
    )
    line = (
        f'<line x1="{left}" y1="{top + LINE_Y}" x2="{left + BAR_WIDTH}" y2="{top + LINE_Y}"'
        f' stroke="{mark}" stroke-width="{LINE_WIDTH}"/>'
    )
    point = (
        f'<circle cx="{left + BAR_WIDTH // 2}" cy="{top + POINT_Y}" r="{POINT_RADIUS}"'
        f' fill="{mark}"/>'
    )
    return [bar, line, point]


def sheet_of(document, name):
    """Return the SVG text of the sheet of the palette `name` (DSG-3.12), or None without it."""
    width, height = CELL_WIDTH * len(SLOTS), CELL_HEIGHT * len(THEMES)
    elements = []
    for row, theme in enumerate(THEMES):
        palette = {entry[0]: entry for entry in palettes_of(document, theme)}.get(name)
        surface = colors_of(document, theme).get("surface")
        if palette is None or surface is None or None in palette[1].values():
            return None
        top = row * CELL_HEIGHT
        elements.append(
            f'<rect x="0" y="{top}" width="{width}" height="{CELL_HEIGHT}" fill="{surface}"/>'
        )
        for column, slot in enumerate(SLOTS):
            elements += sheet_cell(column, top, palette[1][slot], palette[2].get(slot))
    head = (
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}"'
        f' viewBox="0 0 {width} {height}">'
    )
    return "\n".join([head] + elements + ["</svg>"]) + "\n"


def sheet_problems(document, root, sheets):
    """Draw the sheet of every palette, write it under `sheets`, compare it with the approved."""
    names = sorted({entry[0] for theme in THEMES for entry in palettes_of(document, theme)})
    problems = []
    for name in names:
        sheet = sheet_of(document, name)
        if sheet is None:
            problems.append(f"{RULE_SHEET}: the palette {name} is not whole in the four themes")
            continue
        file_name = f"palette-{name}.svg"
        if sheets is not None:
            pathlib.Path(sheets).mkdir(parents=True, exist_ok=True)
            (pathlib.Path(sheets) / file_name).write_bytes(sheet.encode("utf-8"))
        approved = pathlib.Path(root) / APPROVED_SHEETS / file_name
        if approved.is_file() and approved.read_bytes() != sheet.encode("utf-8"):
            problems.append(
                f"{RULE_SHEET}: the sheet of {name} differs from {APPROVED_SHEETS}/{file_name}"
            )
    return problems


def check(document, root, sheets=None):
    """Return the information lines and the problems of the check on `document`."""
    lines, problems = [], []
    for theme in THEMES:
        if theme not in document:
            problems.append(f"{RULE_PAIRS}: the tokens document has no theme {theme}")
            continue
        for part in (pair_lines, palette_lines):
            part_lines, part_problems = part(document, theme)
            lines += part_lines
            problems += part_problems
    lines.append("DSG-3.9: the tokens document holds no scale; nothing checked")
    problems += sheet_problems(document, root, sheets)
    return lines, problems


def main(arguments):
    """Run the check: print the information, then each problem; return the exit status."""
    root = pathlib.Path(__file__).resolve().parent.parent.parent
    parser = argparse.ArgumentParser(description="The check palette (DSG-3.5).")
    parser.add_argument("--tokens", default=str(root / TOKENS))
    parser.add_argument("--sheets", default=None)
    options = parser.parse_args(arguments)
    document = json.loads(pathlib.Path(options.tokens).read_text(encoding="utf-8"))
    lines, problems = check(document, root, options.sheets)
    for line in lines + problems:
        print(line)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
