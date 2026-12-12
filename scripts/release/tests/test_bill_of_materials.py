"""Tests of `bill_of_materials.py` (CIN-4.5): rows 1 and 2 of the tests of issue #210.

The input is a `cargo metadata` output written by the test: no `cargo`, no network.
"""
import json
import unittest

from scripts.release import bill_of_materials

REGISTRY = "registry+https://github.com/rust-lang/crates.io-index"


def package(name, version, source=REGISTRY):
    return {
        "name": name,
        "version": version,
        "id": f"{name}@{version}",
        "source": source,
    }


def dependency(name, version, kind):
    return {"pkg": f"{name}@{version}", "dep_kinds": [{"kind": kind, "target": None}]}


def metadata():
    """Package `ceyx` 0.1.0 -> `b` 1.0.0 -> `a` 2.0.0; dev `t` 1.0.0; build `u` 1.0.0."""
    return {
        "packages": [
            package("u", "1.0.0"),
            package("ceyx", "0.1.0", source=None),
            package("t", "1.0.0"),
            package("b", "1.0.0"),
            package("a", "2.0.0"),
        ],
        "workspace_members": ["ceyx@0.1.0"],
        "resolve": {
            "root": None,
            "nodes": [
                {
                    "id": "ceyx@0.1.0",
                    "deps": [
                        dependency("b", "1.0.0", None),
                        dependency("t", "1.0.0", "dev"),
                        dependency("u", "1.0.0", "build"),
                    ],
                },
                {"id": "b@1.0.0", "deps": [dependency("a", "2.0.0", None)]},
                {"id": "a@2.0.0", "deps": []},
                {"id": "t@1.0.0", "deps": []},
                {"id": "u@1.0.0", "deps": []},
            ],
        },
    }


class BillOfMaterialsTest(unittest.TestCase):
    def test_cin_4_5_components_are_the_normal_dependency_closure_of_ceyx(self):
        document = json.loads(bill_of_materials.render(metadata()))
        self.assertEqual(document["bomFormat"], "CycloneDX")
        self.assertEqual(document["specVersion"], "1.5")
        self.assertEqual(document["version"], 1)
        component = document["metadata"]["component"]
        self.assertEqual((component["name"], component["version"]), ("ceyx", "0.1.0"))
        self.assertEqual(
            document["components"],
            [
                {
                    "type": "library",
                    "name": "a",
                    "version": "2.0.0",
                    "purl": "pkg:cargo/a@2.0.0",
                    "externalReferences": [{"type": "distribution", "url": REGISTRY}],
                },
                {
                    "type": "library",
                    "name": "b",
                    "version": "1.0.0",
                    "purl": "pkg:cargo/b@1.0.0",
                    "externalReferences": [{"type": "distribution", "url": REGISTRY}],
                },
            ],
        )

    def test_cin_4_5_the_same_input_gives_the_same_bytes_without_time_or_serial(self):
        first = bill_of_materials.render(metadata())
        second = bill_of_materials.render(metadata())
        self.assertEqual(first.encode("utf-8"), second.encode("utf-8"))
        self.assertTrue(first.endswith("}\n"))
        self.assertFalse(first.endswith("\n\n"))
        self.assertNotIn("timestamp", first)
        self.assertNotIn("serialNumber", first)
        self.assertEqual(first, json.dumps(json.loads(first), indent=2, sort_keys=True) + "\n")

    def test_cin_4_5_a_package_without_source_has_no_distribution_reference(self):
        found = metadata()
        found["packages"][3]["source"] = None
        components = json.loads(bill_of_materials.render(found))["components"]
        self.assertNotIn("externalReferences", components[1])


if __name__ == "__main__":
    unittest.main()
