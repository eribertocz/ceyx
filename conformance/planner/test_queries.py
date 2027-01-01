"""Every query the planner writes for the published models of Menura is accepted by the released
Menura (CON-3.7, CON-3.23, CON-9.3, KPI-1.25), and no value changes the query it is in.
"""
import json
import subprocess
import tempfile
import unittest
from pathlib import Path

from conformance.planner import dashboards
from conformance.planner.menura import ROOT, Model, obtained, outside_literals

# Each model, with the fields of a cascade over two of its datasets, when it has two.
MODELS = {"contracts": ("INVOICES.STATUS", "CUSTOMERS.REGION"), "ctx-prior": None,
          "slice": ("SALES.CHANNEL", "TARGETS.REGION")}
PLANNER = ("cargo", "run", "--quiet", "--locked", "-p", "ceyx-planner", "--example", "plan")
# Test case 4 of CON-3.
HOSTILE = ("O'Brien", "50%_off", "--", "'; DROP", "a\tb", "/* */", "\"", "\\", "''", "x\ny",
           "'" * 2_000)


def planned(calls):
    """What the planner plans for each of `calls`."""
    lines = "".join(json.dumps(call) + "\n" for call in calls)
    result = subprocess.run(PLANNER, input=lines, capture_output=True, text=True, check=False,
                            cwd=ROOT)
    if result.returncode != 0:
        raise AssertionError(result.stderr)
    return [json.loads(line) for line in result.stdout.splitlines()]


def wide_table(body):
    """The query of Menura that Accipiter compiles for `body`, a request of a query or of the values
    of a field (Accipiter DIS-5.3a, DIS-5.3b)."""
    if "query" in body:
        return body["query"]
    dataset, name = body["field"].split(".")
    filters = [body["filter"]] if "filter" in body else []
    if "contains" in body:
        text = body["contains"].replace("'", "''")
        filters.append(f"CONTAINS(LOWER(\"{dataset}\".\"{name}\"), LOWER('{text}'))")
    data = {"namespace": "menura", "version": 1, "filters": filters, "limit": 1_000,
            "order_by": [{"output": name, "direction": "asc", "nulls": "last"}]}
    return {"dimensions": [body["field"]],
            "nonportable_extensions": [{"vendor_name": "MENURA", "data": data}]}


class QueriesTest(unittest.TestCase):
    """The queries over each model."""

    @classmethod
    def setUpClass(cls):
        folder = tempfile.TemporaryDirectory()
        cls.addClassCleanup(folder.cleanup)
        program = obtained(Path(folder.name))
        cls.models = [Model(program, name, Path(folder.name)) for name in MODELS]

    def compiled(self, model, calls):
        """What Menura makes of every query of `calls`, each once, failing when it refuses one."""
        found = {}
        for asked, plan in zip(calls, planned(calls)):
            self.assertEqual(set(plan["asks"]), {"answered"}, plan["asks"])
            for body in plan["queries"]:
                query = wide_table(body)
                key = json.dumps([query, asked["session"]], sort_keys=True)
                if key not in found:
                    found[key] = model.compiled(query, asked["session"])
                    self.assertEqual(found[key]["contract"], "menura.compiled_plan",
                                     f"{model.name}: {json.dumps(query)}\n{found[key]}")
                    self.assertEqual(found[key].get("warnings", []), [], json.dumps(query))
        return list(found.values())

    def test_con_9_3_kpi_1_25_the_cards_the_charts_and_the_tables_are_accepted(self):
        for model in self.models:
            parts = dashboards.Parts(model.catalog)
            with self.subTest(model=model.name):
                for session in dashboards.SESSIONS:
                    panels = dashboards.cards(parts) + dashboards.charts(parts)
                    calls = dashboards.in_calls(model.catalog, session, panels)
                    self.assertGreater(len(self.compiled(model, calls)), 20)

    def test_con_3_23_every_operator_on_every_field_is_accepted(self):
        for model in self.models:
            with self.subTest(model=model.name):
                panels = dashboards.filtered(dashboards.Parts(model.catalog))
                calls = dashboards.in_calls(model.catalog, dashboards.SESSIONS[0], panels)
                self.assertEqual(len(self.compiled(model, calls)), len(panels))

    def test_con_9_14_the_lists_of_the_filters_are_accepted(self):
        for model in self.models:
            with self.subTest(model=model.name):
                parts = dashboards.Parts(model.catalog)
                calls = [dashboards.lists(model.catalog, dashboards.SESSIONS[1], parts,
                                          MODELS[model.name])]
                self.assertGreater(len(self.compiled(model, calls)), len(parts.fields))

    def test_con_3_7_test_case_4_a_hostile_value_arrives_as_the_same_value(self):
        model = self.models[0]
        parts = dashboards.Parts(model.catalog)
        session = dashboards.SESSIONS[0]
        def made(text):
            calls = dashboards.in_calls(model.catalog, session, dashboards.filtered(parts, [text]))
            return self.compiled(model, calls)

        def asked(plan):
            # The model adds the values of its own policies.
            return [entry["value"] for entry in plan["parameters"]]

        plain = [(outside_literals(plan["sql"]), asked(plan)) for plan in made("plain")]
        self.assertTrue(all("plain" in values for _, values in plain))
        for value in HOSTILE:
            with self.subTest(value=value[:20]):
                expected = [(sql, [value if found == "plain" else found for found in values])
                            for sql, values in plain]
                self.assertEqual([(outside_literals(plan["sql"]), asked(plan))
                                  for plan in made(value)], expected)


if __name__ == "__main__":
    unittest.main()
