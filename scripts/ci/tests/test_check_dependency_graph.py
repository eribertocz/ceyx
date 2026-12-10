"""Tests of the check `dependency-graph` (ENG-2.1, ENG-2.2), one for each test of the Rust file
it replaces, with the same sample order and arrows."""
import unittest

from scripts.ci.tests.support import SCRIPTS

import check_dependency_graph
from check_dependency_graph import Module, Order, graph_violations, order_differences

ROOT = SCRIPTS.parent.parent


def sample_order():
    """The invented order of the tests: four server modules and one browser module."""

    def module(number, name):
        return Module(number=number, name=name, title=name)

    return Order(
        server=[
            module(1, "contracts"),
            module(13, "storage"),
            module(33, "web_door"),
            module(35, "commands"),
        ],
        browser=[module(5, "server_client")],
        server_doors_independent=["web_door", "commands"],
        server_only=["storage"],
        browser_only=["server_client"],
        composition_root="ceyx",
    )


def sample_graph(arrows):
    """The crates of the sample order and the composition root, with the given arrows."""
    graph = {name: set() for name in ["contracts", "storage", "web_door", "commands", "ceyx"]}
    for source, target in arrows:
        graph.setdefault(source, set()).add(target)
    return graph


def architecture():
    return (ROOT / "spec" / "architecture" / "architecture.md").read_text(encoding="utf-8")


class DependencyGraphTest(unittest.TestCase):
    def test_eng_2_1_every_arrow_of_the_workspace_points_to_a_lower_number(self):
        order = check_dependency_graph.read_order(ROOT)
        self.assertEqual(graph_violations(order, check_dependency_graph.read_graph(ROOT)), [])

    def test_eng_2_1_a_lower_arrow_passes(self):
        graph = sample_graph([("storage", "contracts"), ("commands", "storage")])
        self.assertEqual(graph_violations(sample_order(), graph), [])

    def test_eng_2_1_an_arrow_to_an_equal_or_higher_number_fails(self):
        graph = sample_graph([("contracts", "storage"), ("storage", "storage")])
        violations = graph_violations(sample_order(), graph)
        self.assertTrue(any(v.startswith("ENG-2.1: `contracts` (1) uses `storage`")
                            for v in violations))
        self.assertTrue(any(v.startswith("ENG-2.1: `storage` (13) uses `storage`")
                            for v in violations))

    def test_eng_2_1_a_cycle_fails(self):
        graph = sample_graph([("contracts", "storage"), ("storage", "contracts")])
        violations = graph_violations(sample_order(), graph)
        self.assertIn("ENG-2.1: cycle through `contracts`", violations)

    def test_eng_2_1_a_crate_with_no_number_fails(self):
        graph = sample_graph([("unnumbered", "contracts"), ("commands", "other")])
        violations = graph_violations(sample_order(), graph)
        self.assertIn("ENG-2.1: crate `unnumbered` has no number", violations)
        self.assertIn("ENG-2.1: crate `other` has no number", violations)

    def test_eng_2_1_a_door_that_uses_another_door_fails(self):
        graph = sample_graph([("commands", "web_door")])
        violations = graph_violations(sample_order(), graph)
        self.assertEqual(violations, ["ENG-2.1: door `commands` uses door `web_door`"])

    def test_eng_2_1_the_composition_root_may_use_every_module(self):
        graph = sample_graph([
            ("ceyx", "contracts"),
            ("ceyx", "storage"),
            ("ceyx", "web_door"),
            ("ceyx", "commands"),
        ])
        self.assertEqual(graph_violations(sample_order(), graph), [])

    def test_eng_2_1_a_crate_that_uses_the_composition_root_fails(self):
        graph = sample_graph([("commands", "ceyx"), ("ceyx", "unnumbered")])
        violations = graph_violations(sample_order(), graph)
        self.assertEqual(violations, [
            "ENG-2.1: crate `unnumbered` has no number",
            "ENG-2.1: `commands` uses the composition root `ceyx`",
        ])

    def test_eng_2_1_a_limit_that_names_an_unknown_module_fails(self):
        order = sample_order()
        order.server_only.append("unknown")
        order.browser_only.append("storage")
        violations = graph_violations(order, sample_graph([]))
        self.assertEqual(violations, [
            "ENG-2.1: limit names unknown module `unknown`",
            "ENG-2.1: limit names unknown module `storage`",
        ])

    def test_eng_2_2_the_order_equals_the_tables_of_the_architecture(self):
        order = check_dependency_graph.read_order(ROOT)
        self.assertEqual(order_differences(order, architecture()), [])

    def test_eng_2_2_a_row_that_differs_fails(self):
        order = check_dependency_graph.read_order(ROOT)
        order.server[4].title = "Texts"
        order.browser[0].number = 0
        differences = order_differences(order, architecture())
        self.assertEqual(len(differences), 2)
        self.assertTrue(all(d.startswith("ENG-2.2: ") for d in differences))


if __name__ == "__main__":
    unittest.main()
