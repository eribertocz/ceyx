"""Tests of the check `palette` and its colors (DSG-3.5; design-system test cases 2, 9, 10, 38 to 40).

The documents are invented: the light themes on a white surface and the dark themes on a dark
one, each with a palette of eight slots that passes every check, and one change per test.
"""
import contextlib
import copy
import io
import json
import math
import pathlib
import tempfile
import unittest
import unittest.mock

from scripts.ci.tests import support  # noqa: F401  (puts scripts/ci on the import path)

import check_palette
import palette_colors

LIGHT_SLOTS = ("#613ad6", "#124114", "#aa48a9", "#0a0d09", "#3b093c", "#745b55", "#7a027d", "#1010af")
DARK_SLOTS = ("#f02ca7", "#718d05", "#d0b332", "#e4f58d", "#5ef4fc", "#82b4fe", "#af72fa", "#258cad")
LIGHT_COLORS = {
    "surface": "#ffffff",
    "text": "#0e1116",
    "text-muted": "#5b6470",
    "positive": "#0b7a3b",
    "negative": "#c62828",
    "highlight": "#f47230",
}
DARK_COLORS = {
    "surface": "#0e1116",
    "text": "#f6f7f9",
    "text-muted": "#9aa3af",
    "positive": "#3ecf7a",
    "negative": "#ff7b72",
    "highlight": "#e76624",
}
PAIRS = [
    {"foreground": "text", "background": "surface", "kind": "text"},
    {"foreground": "text-muted", "background": "surface", "kind": "mark"},
]
REPOSITORY = pathlib.Path(__file__).resolve().parents[3]


def color(hex_color):
    """Return a color token as the tokens document writes it."""
    value = {"colorSpace": "srgb", "components": [0, 0, 0], "hex": hex_color}
    return {"$type": "color", "$value": value}


def invented_document():
    """Return an invented tokens document that passes every check of `palette`."""
    document = {}
    for theme in check_palette.THEMES:
        dark = theme in check_palette.DARK_THEMES
        colors, slots = (DARK_COLORS, DARK_SLOTS) if dark else (LIGHT_COLORS, LIGHT_SLOTS)
        group = {name: color(value) for name, value in colors.items()}
        group["chart"] = {"invented": {str(slot): color(value) for slot, value in enumerate(slots, 1)}}
        pairs = copy.deepcopy(PAIRS)
        document[theme] = {"color": group, "$extensions": {"ceyx": {"pairs": pairs}}}
    return document


def set_color(document, theme, path, hex_color):
    """Set the color at `path` (names under `color`) of `theme` to `hex_color`."""
    node = document[theme]["color"]
    for name in path[:-1]:
        node = node.setdefault(name, {})
    node[path[-1]] = color(hex_color)


class PaletteCheckTest(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = pathlib.Path(folder.name)
        self.document = invented_document()

    def run_check(self, sheets=None):
        return check_palette.check(self.document, self.root, sheets)

    def problems(self, rule):
        return [problem for problem in self.run_check()[1] if problem.startswith(rule + ":")]

    def pair_problems(self, rule, first, second):
        return [problem for problem in self.problems(rule) if f"slots {first} and {second} " in problem]

    def test_dsg_3_5_invented_document_passes_every_check(self):
        self.assertEqual(self.run_check()[1], [])

    def test_dsg_2_4_every_declared_pair_four_themes_is_printed_with_its_contrast(self):
        lines = [line for line in self.run_check()[0] if line.startswith("DSG-2.4 ")]
        self.assertEqual(len(lines), 8)
        self.assertIn("DSG-2.4 light: text on surface (text): 18.91:1 (at least 4.5:1), Lc 105", lines)
        self.assertIn(
            "DSG-2.4 high-contrast-dark: text on surface (text): 17.64:1 (at least 7:1), Lc -102", lines
        )

    def test_dsg_2_4_text_under_4_5_fails_naming_the_pair(self):
        set_color(self.document, "light", ["text"], "#8a8a8a")
        self.assertEqual(
            self.problems("DSG-2.4"), ["DSG-2.4: light: text on surface (text): 3.45:1, under 4.5:1"]
        )

    def test_dsg_2_4_dsg_1_5_high_contrast_asks_7_for_text_and_4_5_for_marks(self):
        for theme in ("light", "high-contrast-light"):
            set_color(self.document, theme, ["text"], "#5b6470")
            set_color(self.document, theme, ["text-muted"], "#7a7a7a")
        self.assertEqual(
            self.problems("DSG-2.4"),
            [
                "DSG-2.4: high-contrast-light: text on surface (text): 6.00:1, under 7:1",
                "DSG-2.4: high-contrast-light: text-muted on surface (mark): 4.29:1, under 4.5:1",
            ],
        )

    def test_dsg_2_4_large_text_asks_3(self):
        self.document["light"]["$extensions"]["ceyx"]["pairs"][0]["kind"] = "large_text"
        set_color(self.document, "light", ["text"], "#8a8a8a")
        self.assertEqual(self.problems("DSG-2.4"), [])

    def test_dsg_2_4_unknown_kind_and_unknown_color_fail(self):
        pairs = self.document["dark"]["$extensions"]["ceyx"]["pairs"]
        pairs[0]["kind"] = "bold"
        pairs[1]["foreground"] = "ink"
        self.assertEqual(
            self.problems("DSG-2.4"),
            [
                "DSG-2.4: dark: text on surface (bold): the kind is not text, large_text or mark",
                "DSG-2.4: dark: ink on surface (mark): a color of the pair is not a color of the theme",
            ],
        )

    def test_dsg_2_4_an_alias_is_followed(self):
        alias = {"$type": "color", "$value": "{light.color.positive}"}
        self.document["light"]["color"]["text"] = alias
        lines = self.run_check()[0]
        self.assertIn("DSG-2.4 light: text on surface (text): 5.44:1 (at least 4.5:1), Lc 77", lines)

    def test_dsg_2_4_a_pair_names_a_nested_color_by_its_dotted_path(self):
        self.document["light"]["$extensions"]["ceyx"]["pairs"] = [
            {"foreground": "chart.invented.1", "background": "surface", "kind": "mark"}
        ]
        lines = self.run_check()[0]
        self.assertIn(
            "DSG-2.4 light: chart.invented.1 on surface (mark): 6.81:1 (at least 3:1), Lc 83", lines
        )
        self.assertEqual(self.problems("DSG-2.4"), [])

    def test_dsg_3_5_pair_at_4_6_whose_lc_is_52_passes_and_prints_lc_52(self):
        set_color(self.document, "light", ["text"], "#7f13aa")
        set_color(self.document, "light", ["surface-mint"], "#78d1d5")
        self.document["light"]["$extensions"]["ceyx"]["pairs"] = [
            {"foreground": "text", "background": "surface-mint", "kind": "text"}
        ]
        lines = self.run_check()[0]
        self.assertIn(
            "DSG-2.4 light: text on surface-mint (text): 4.61:1 (at least 4.5:1), Lc 52", lines
        )
        self.assertEqual(self.problems("DSG-2.4"), [])

    def test_dsg_3_2_dsg_3_5_seven_matrices_per_theme_are_printed(self):
        lines = self.run_check()[0]
        headers = [line for line in lines if line.startswith("DSG-3.2 ")]
        self.assertEqual(len(headers), 28)
        self.assertIn("DSG-3.2 dark invented, deutan at severity 0.6:", headers)
        first = lines.index("DSG-3.2 light invented, normal vision:")
        self.assertEqual(lines[first + 1].split(), [str(slot) for slot in range(1, 9)])
        self.assertEqual(lines[first + 2].split()[:2], ["1", "-"])
        self.assertEqual(lines[first + 9].split()[0], "8")
        self.assertEqual(lines[first + 9].split()[-1], "-")

    def test_dsg_3_2_slots_under_10_5_with_normal_vision_fail(self):
        set_color(self.document, "light", ["chart", "invented", "2"], "#613ad6")
        self.assertIn(
            "DSG-3.2: light: invented slots 1 and 2 are 0.0 apart under normal vision, under 10.5",
            self.pair_problems("DSG-3.2", 1, 2),
        )

    def test_dsg_3_2_slots_failing_only_partial_deutan_name_pair_simulation_and_severity(self):
        set_color(self.document, "dark", ["chart", "invented", "1"], "#07963e")
        set_color(self.document, "dark", ["chart", "invented", "2"], "#89621e")
        self.assertEqual(
            self.pair_problems("DSG-3.2", 1, 2),
            [
                "DSG-3.2: dark: invented slots 1 and 2 are 7.3 apart"
                " under deutan at severity 0.6, under 7.5"
            ],
        )

    def test_dsg_3_2_full_simulation_under_5_5_fails(self):
        set_color(self.document, "light", ["chart", "invented", "1"], "#34d22d")
        set_color(self.document, "light", ["chart", "invented", "2"], "#cac825")
        problems = " ".join(self.pair_problems("DSG-3.2", 1, 2))
        self.assertIn("under protan at severity 1.0, under 5.5", problems)

    def test_dsg_3_6_slot_4_of_light_with_its_derived_outline_step_passes(self):
        set_color(self.document, "light", ["chart", "invented", "4"], "#f2a600")
        set_color(self.document, "light", ["chart", "invented", "outline", "4"], "#ce8500")
        self.assertEqual(self.problems("DSG-3.6"), [])

    def test_dsg_3_6_fill_under_3_without_outline_step_fails(self):
        set_color(self.document, "light", ["chart", "invented", "4"], "#f2a600")
        self.assertEqual(
            self.problems("DSG-3.6"),
            [
                "DSG-3.6: light: invented slot 4: its fill is 2.05:1, under 3:1,"
                " and it has no outline step (derived: #ce8500)"
            ],
        )

    def test_dsg_3_6_outline_step_other_than_the_derived_fails(self):
        set_color(self.document, "light", ["chart", "invented", "4"], "#f2a600")
        set_color(self.document, "light", ["chart", "invented", "outline", "4"], "#c78805")
        self.assertEqual(
            self.problems("DSG-3.6"),
            ["DSG-3.6: light: invented slot 4: its outline step is #c78805, not the derived #ce8500"],
        )

    def test_dsg_3_6_slot_that_passes_by_its_fill_has_no_outline_step(self):
        set_color(self.document, "light", ["chart", "invented", "outline", "5"], "#000000")
        self.assertEqual(
            self.problems("DSG-3.6"),
            ["DSG-3.6: light: invented slot 5 passes by its fill (16.28:1) and has an outline step"],
        )

    def test_dsg_3_6_dark_theme_derives_a_lighter_step_and_high_contrast_asks_4_5(self):
        for theme in ("dark", "high-contrast-dark"):
            set_color(self.document, theme, ["chart", "invented", "8"], "#2a5db0")
        set_color(self.document, "dark", ["chart", "invented", "outline", "8"], "#2b5eb2")
        set_color(self.document, "high-contrast-dark", ["chart", "invented", "outline", "8"], "#2b5eb2")
        self.assertEqual(
            self.problems("DSG-3.6"),
            [
                "DSG-3.6: high-contrast-dark: invented slot 8: its outline step is #2b5eb2,"
                " not the derived #477bd1"
            ],
        )

    def test_dsg_3_8_slot_near_highlight_fails(self):
        set_color(self.document, "light", ["highlight"], "#aa48a9")
        self.assertEqual(
            self.problems("DSG-3.8"),
            ["DSG-3.8: light: invented slot 3 is 0.0 from highlight, under 10.5"],
        )

    def test_dsg_3_2_pair_at_10_4_fails_and_at_10_5_passes_under_normal_vision(self):
        self.assert_pair_limit(palette_colors.NORMAL, 10.5, "normal vision")

    def test_dsg_3_2_pair_at_5_4_fails_and_at_5_5_passes_at_severity_1_0(self):
        for kind in ("protan", "deutan", "tritan"):
            with self.subTest(kind=kind):
                self.assert_pair_limit((kind, 1.0), 5.5, f"{kind} at severity 1.0")

    def test_dsg_3_2_pair_at_7_4_fails_and_at_7_5_passes_at_severity_0_6(self):
        for kind in ("protan", "deutan", "tritan"):
            with self.subTest(kind=kind):
                self.assert_pair_limit((kind, 0.6), 7.5, f"{kind} at severity 0.6")

    def assert_pair_limit(self, vision, limit, written):
        pair = (LIGHT_SLOTS[0], LIGHT_SLOTS[1], vision)
        with stubbed_distance(pair, round(limit - 0.1, 1)):
            self.assertEqual(
                self.pair_problems("DSG-3.2", 1, 2),
                [
                    f"DSG-3.2: {theme}: invented slots 1 and 2 are {limit - 0.1:.1f} apart"
                    f" under {written}, under {limit:g}"
                    for theme in ("light", "high-contrast-light")
                ],
            )
        with stubbed_distance(pair, limit):
            self.assertEqual(self.pair_problems("DSG-3.2", 1, 2), [])

    def test_dsg_3_8_slot_at_10_4_from_a_reserved_color_fails_and_at_10_5_passes(self):
        pair = (LIGHT_SLOTS[2], LIGHT_COLORS["positive"], palette_colors.NORMAL)
        with stubbed_distance(pair, 10.4):
            self.assertEqual(
                self.problems("DSG-3.8"),
                [
                    f"DSG-3.8: {theme}: invented slot 3 is 10.4 from positive, under 10.5"
                    for theme in ("light", "high-contrast-light")
                ],
            )
        with stubbed_distance(pair, 10.5):
            self.assertEqual(self.problems("DSG-3.8"), [])

    def test_dsg_3_12_sheet_has_the_eight_slots_in_the_four_themes(self):
        set_color(self.document, "light", ["chart", "invented", "4"], "#f2a600")
        set_color(self.document, "light", ["chart", "invented", "outline", "4"], "#ce8500")
        sheet = check_palette.sheet_of(self.document, "invented")
        self.assertTrue(
            sheet.startswith(
                '<svg xmlns="http://www.w3.org/2000/svg" width="448" height="288"'
                ' viewBox="0 0 448 288">\n'
            )
        )
        self.assertIn('<rect x="0" y="0" width="448" height="72" fill="#ffffff"/>', sheet)
        self.assertIn('<rect x="0" y="216" width="448" height="72" fill="#0e1116"/>', sheet)
        self.assertEqual(sheet.count("<line "), 32)
        self.assertEqual(sheet.count("<circle "), 32)
        self.assertEqual(sheet.count('width="40" height="24"'), 31)
        self.assertIn(
            '<rect x="176.5" y="8.5" width="39" height="23" fill="#f2a600"'
            ' stroke="#ce8500" stroke-width="1"/>',
            sheet,
        )
        self.assertIn(
            '<line x1="176" y1="44" x2="216" y2="44" stroke="#ce8500" stroke-width="2"/>', sheet
        )
        self.assertIn('<circle cx="196" cy="60" r="4" fill="#ce8500"/>', sheet)
        self.assertIn('<circle cx="420" cy="276" r="4" fill="#258cad"/>', sheet)
        self.assertTrue(sheet.endswith("</svg>\n"))
        self.assertEqual(sheet, check_palette.sheet_of(copy.deepcopy(self.document), "invented"))

    def test_dsg_3_12_sheet_is_written_and_passes_while_none_is_approved(self):
        sheets = self.root / "sheets"
        self.assertEqual(self.run_check(sheets)[1], [])
        written = (sheets / "palette-invented.svg").read_text(encoding="utf-8")
        self.assertEqual(written, check_palette.sheet_of(self.document, "invented"))

    def test_dsg_3_12_sheet_equal_to_the_approved_passes_and_a_different_one_fails(self):
        approved = self.root / "spec/interface/reference/palette-invented.svg"
        approved.parent.mkdir(parents=True)
        approved.write_text(check_palette.sheet_of(self.document, "invented"), encoding="utf-8")
        self.assertEqual(self.problems("DSG-3.12"), [])
        set_color(self.document, "dark", ["chart", "invented", "3"], "#d0b333")
        self.assertEqual(
            self.problems("DSG-3.12"),
            [
                "DSG-3.12: the sheet of invented differs from"
                " spec/interface/reference/palette-invented.svg"
            ],
        )

    def test_dsg_3_12_a_palette_not_whole_in_the_four_themes_has_no_sheet(self):
        del self.document["dark"]["color"]["chart"]["invented"]
        self.assertEqual(
            self.problems("DSG-3.12"),
            ["DSG-3.12: the palette invented is not whole in the four themes"],
        )

    def test_dsg_3_5_main_prints_and_returns_the_status(self):
        path = self.root / "tokens.json"
        path.write_text(json.dumps(self.document), encoding="utf-8")
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            status = check_palette.main(["--tokens", str(path), "--sheets", str(self.root / "out")])
        self.assertEqual(status, 0)
        self.assertIn("DSG-3.9: the tokens document holds no scale; nothing checked", output.getvalue())
        self.assertTrue((self.root / "out/palette-invented.svg").is_file())
        set_color(self.document, "light", ["text"], "#8a8a8a")
        path.write_text(json.dumps(self.document), encoding="utf-8")
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            self.assertEqual(check_palette.main(["--tokens", str(path)]), 1)
        self.assertTrue(output.getvalue().endswith("text on surface (text): 3.45:1, under 4.5:1\n"))

    def test_dsg_2_4_the_pairs_of_the_tokens_document_pass_in_the_four_themes(self):
        tokens = REPOSITORY / check_palette.TOKENS
        document = json.loads(tokens.read_text(encoding="utf-8"))
        lines, problems = check_palette.check(document, self.root)
        self.assertEqual(len([line for line in lines if line.startswith("DSG-2.4 ")]), 296)
        self.assertEqual([problem for problem in problems if problem.startswith("DSG-2.4:")], [])

    def test_dsg_3_2_dsg_3_12_the_tokens_document_passes_and_its_sheet_is_the_approved(self):
        tokens = REPOSITORY / check_palette.TOKENS
        document = json.loads(tokens.read_text(encoding="utf-8"))
        approved = REPOSITORY / check_palette.APPROVED_SHEETS / "palette-ceyx.svg"
        self.assertEqual(check_palette.check(document, REPOSITORY)[1], [])
        self.assertEqual(check_palette.sheet_of(document, "ceyx").encode("utf-8"), approved.read_bytes())


class PaletteColorsTest(unittest.TestCase):
    def test_dsg_2_4_contrast_of_wcag_2_2(self):
        self.assertAlmostEqual(palette_colors.contrast("#000000", "#ffffff"), 21.0)
        self.assertAlmostEqual(palette_colors.contrast("#ffffff", "#000000"), 21.0)
        self.assertEqual(round(palette_colors.contrast("#757575", "#ffffff"), 2), 4.61)

    def test_dsg_3_5_apca_lightness_contrast(self):
        self.assertEqual(round(palette_colors.apca("#000000", "#ffffff"), 2), 106.04)
        self.assertEqual(round(palette_colors.apca("#ffffff", "#000000"), 2), -107.88)
        self.assertEqual(palette_colors.apca("#777777", "#777777"), 0.0)

    def test_dsg_3_2_simulations_keep_grays_and_white(self):
        for vision in palette_colors.SIMULATIONS:
            with self.subTest(vision=vision):
                self.assertLess(palette_colors.distance("#808080", "#808080", vision), 1e-9)
                white = palette_colors.seen("#ffffff", vision)
                self.assertAlmostEqual(white[0], 1.0, places=4)

    def test_dsg_3_2_distances_of_the_light_slots_of_ceyx(self):
        self.assertEqual(round(palette_colors.distance("#257de0", "#6a4ce2"), 1), 12.4)
        self.assertEqual(round(palette_colors.distance("#f47230", "#ec4647"), 1), 9.4)
        protan = ("protan", 1.0)
        self.assertEqual(round(palette_colors.distance("#f47230", "#008a17", protan), 1), 3.6)

    def test_dsg_3_6_derived_outline_steps_of_the_light_theme(self):
        for fill, step in (
            ("#f47230", "#ef6d2a"),
            ("#00b894", "#00a885"),
            ("#f2a600", "#ce8500"),
            ("#ee7fac", "#de719e"),
        ):
            with self.subTest(fill=fill):
                self.assertEqual(palette_colors.derived_step(fill, "#ffffff", 3.0, False), step)

    def test_dsg_3_6_gamut_mapping_keeps_colors_inside_srgb(self):
        self.assertEqual(palette_colors.gamut_mapped(1.0, 0.2, 1.0), [1.0, 1.0, 1.0])
        self.assertEqual(palette_colors.gamut_mapped(0.0, 0.2, 1.0), [0.0, 0.0, 0.0])
        mapped = palette_colors.gamut_mapped(0.7, 0.4, 2.0)
        self.assertTrue(all(0.0 <= channel <= 1.0 for channel in mapped))
        inside = palette_colors.gamut_mapped(*palette_colors_oklch("#1463c9"))
        self.assertEqual([round(channel * 255) for channel in inside], [0x14, 0x63, 0xC9])


@contextlib.contextmanager
def stubbed_distance(pair, value):
    """Make the check see `value` as the distance of `pair` (two colors and a vision)."""
    real = check_palette.distance

    def distance(first, second, vision=palette_colors.NORMAL):
        return value if (first, second, vision) == pair else real(first, second, vision)

    with unittest.mock.patch.object(check_palette, "distance", distance):
        yield


def palette_colors_oklch(hex_color):
    """Return the OKLCH lightness, chroma and hue (radians) of `hex_color`."""
    lightness, a_axis, b_axis = palette_colors.seen(hex_color, palette_colors.NORMAL)
    return lightness, math.hypot(a_axis, b_axis), math.atan2(b_axis, a_axis)


if __name__ == "__main__":
    unittest.main()
