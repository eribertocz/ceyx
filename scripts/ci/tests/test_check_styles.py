"""Tests of the styles part of `boundaries` (DSG-1.4, DSG-2.4; design-system test case 1).

The tokens document of each test is invented; one test reads the document of the repository.
"""
import json
import unittest

from scripts.ci.tests.support import TemporaryRepository

import check_styles

THEMES = ("light", "dark", "high-contrast-light", "high-contrast-dark")


def color(hex_color):
    """Return a color token as the tokens document writes it."""
    value = {"colorSpace": "srgb", "components": [0, 0, 0], "hex": hex_color}
    return {"$type": "color", "$value": value}


def invented_document():
    """Return an invented tokens document: three colors, a palette, a size and a typography."""
    document = {}
    for theme in THEMES:
        colors = {name: color("#000000") for name in ("text", "surface", "chip-filter-text")}
        colors["chart"] = {"ceyx": {"1": color("#123456")}}
        pairs = [{"foreground": "text", "background": "surface", "kind": "text"}]
        document[theme] = {
            "color": colors,
            "map": {"land": {"$type": "color", "$value": f"{{{theme}.color.surface}}"}},
            "$extensions": {"ceyx": {"pairs": pairs}},
        }
    document["space"] = {"4": {"$type": "dimension", "$value": {"value": 0.25, "unit": "rem"}}}
    typography = {
        "fontFamily": ["Inter"],
        "fontSize": {"value": 1, "unit": "rem"},
        "fontWeight": 400,
        "letterSpacing": {"value": 0, "unit": "px"},
        "lineHeight": 1.45,
    }
    document["font"] = {"size": {"body": {"$type": "typography", "$value": typography}}}
    document["row"] = {"compact": {"$type": "dimension", "$value": {"value": 2, "unit": "rem"}}}
    return document


class StylesCheckTest(unittest.TestCase):
    def setUp(self):
        self.repository = TemporaryRepository(self)
        self.document = invented_document()

    def problems(self):
        self.repository.write(check_styles.TOKENS, json.dumps(self.document))
        return check_styles.find_problems(self.repository.root)

    def write_component(self, style, name="Panel.svelte"):
        self.repository.write(f"browser/src/base_components/{name}", style)

    def test_dsg_1_4_generated_custom_properties_follow_the_door(self):
        properties, colors = check_styles.generated_properties(self.document)
        for name in (
            "--color-text",
            "--color-chart-ceyx-1",
            "--map-land",
            "--space-4",
            "--font-size-body-font-size",
            "--font-size-body-line-height",
            "--row-compact",
            "--row",
            "--panel-header",
        ):
            self.assertIn(name, properties)
        self.assertNotIn("--light-color-text", properties)
        self.assertNotIn("--font-size-body", properties)
        self.assertEqual(colors["--color-chart-ceyx-1"], "chart.ceyx.1")
        self.assertEqual(colors["--color-chip-filter-text"], "chip-filter-text")

    def test_dsg_1_4_component_using_tokens_only_passes(self):
        self.write_component(
            "<div></div>\n<style>\n  div {\n    padding: var(--space-4);\n"
            "    font-size: var(--font-size-body-font-size);\n    min-height: var(--row);\n  }\n"
            "</style>\n"
        )
        self.assertEqual(self.problems(), [])

    def test_dsg_1_4_custom_property_that_is_not_a_token_fails(self):
        self.write_component("<style>\n  div { padding: var(--space-5); }\n</style>\n")
        self.assertEqual(
            self.problems(),
            ["DSG-1.4: browser/src/base_components/Panel.svelte:2: --space-5 is not a design token"],
        )

    def test_dsg_1_4_declaring_a_token_custom_property_fails_and_a_local_one_passes(self):
        self.repository.write(
            "browser/src/shell/frame.css",
            "/* var(--nothing) */\n.frame {\n  --color-text: var(--color-surface);\n}\n"
            ".frame .inner {\n  --gap: var(--space-4);\n  margin: var(--gap);\n}\n",
        )
        self.assertEqual(
            self.problems(),
            ["DSG-1.4: browser/src/shell/frame.css:2: declares --color-text, a design token"],
        )

    def test_dsg_1_4_markup_outside_style_blocks_is_not_read(self):
        self.write_component("<p>var(--not-a-style)</p>\n<style>\n  p { margin: 0; }\n</style>\n")
        self.assertEqual(self.problems(), [])

    def test_dsg_2_4_declared_pair_passes(self):
        self.write_component(
            "<style>\n  p {\n    color: var(--color-text);\n"
            "    background-color: var(--color-surface);\n  }\n</style>\n"
        )
        self.assertEqual(self.problems(), [])

    def test_dsg_2_4_pair_not_declared_fails_and_names_it(self):
        self.write_component(
            "<style>\n  p { color: var(--color-text); }\n"
            "  @media (min-width: 40rem) {\n    .chip {\n"
            "      border-color: var(--color-chip-filter-text);\n"
            "      background: var(--color-surface);\n    }\n  }\n</style>\n"
        )
        self.assertEqual(
            self.problems(),
            [
                "DSG-2.4: browser/src/base_components/Panel.svelte:4: chip-filter-text on surface"
                " is not a declared pair"
            ],
        )

    def test_dsg_2_4_pair_declared_in_only_some_themes_fails(self):
        self.document["dark"]["$extensions"]["ceyx"]["pairs"] = []
        self.write_component(
            "<style>\n  p { fill: var(--color-text); background: var(--color-surface); }\n</style>\n"
        )
        self.assertEqual(len(self.problems()), 1)

    def test_dsg_2_4_one_side_or_a_value_that_is_not_a_token_alone_uses_no_pair(self):
        self.write_component(
            "<style>\n  p { color: var(--color-chip-filter-text); }\n"
            "  q { stroke: var(--color-text); background: var(--color-surface) none; }\n</style>\n"
        )
        self.assertEqual(self.problems(), [])

    def test_dsg_1_4_dsg_2_4_the_repository_passes(self):
        self.assertEqual(check_styles.find_problems(check_styles.repository_root()), [])

    def test_uxq_5_1_the_test_case_16_a_component_with_a_transition_of_its_own_fails(self):
        self.write_component(
            "<script>\n  element.animate([], 1);\n</script>\n"
            "<style>\n  div { transition: opacity 1s; }\n  p { transition: none; }\n"
            "  @keyframes turn { to { opacity: 0; } }\n</style>\n"
        )
        where = "browser/src/base_components/Panel.svelte"
        outside = "moves something outside browser/src/base_components/movement/"
        self.assertEqual(
            self.problems(),
            [
                f"UXQ-5.1: {where}:2: .animate( {outside}",
                f"UXQ-5.1: {where}:5: transition {outside}",
                f"UXQ-5.1: {where}:7: @keyframes {outside}",
            ],
        )

    def test_uxq_5_1_a_script_that_moves_or_takes_a_movement_of_the_library_fails(self):
        self.repository.write(
            "browser/src/shell/move.ts",
            'import { fade } from "svelte/transition";\n// element.animate(\nx.animate(y);\n',
        )
        found = [problem.split(": ")[1] for problem in self.problems()]
        self.assertEqual(found, ["browser/src/shell/move.ts:1", "browser/src/shell/move.ts:3"])

    def test_uxq_5_1_the_grammar_of_movement_moves(self):
        self.repository.write(
            "browser/src/base_components/movement/movement.css", ".a { transition: scale 1s; }\n"
        )
        self.repository.write("browser/src/base_components/movement/play.ts", "x.animate(y);\n")
        self.repository.write("browser/src/router/transition.ts", "document.startViewTransition;\n")
        self.assertEqual(self.problems(), [])

    def test_uxq_6_1_the_test_case_16_a_screen_that_sets_a_shadow_fails(self):
        style = "<style>\n  div {\n    padding: 0;\n    box-shadow: none;\n  }\n</style>\n"
        for part in ("shell/Home", "administration/folders/Row"):
            self.repository.write(f"browser/src/{part}.svelte", style)
        self.assertEqual(
            self.problems(),
            [
                "UXQ-6.1: browser/src/administration/folders/Row.svelte:2: "
                "a screen sets box-shadow, which is not layout",
                "UXQ-6.1: browser/src/shell/Home.svelte:2: "
                "a screen sets box-shadow, which is not layout",
            ],
        )

    def test_uxq_6_1_a_screen_sets_layout_and_a_base_component_the_look(self):
        self.repository.write(
            "browser/src/shell/Home.svelte",
            "<style>\n  div { display: grid; grid-template-areas: none; margin-inline: auto;"
            " inset-block-start: 0; min-inline-size: 0; }\n</style>\n",
        )
        self.write_component("<style>\n  div { box-shadow: none; }\n</style>\n")
        self.assertEqual(self.problems(), [])


if __name__ == "__main__":
    unittest.main()
