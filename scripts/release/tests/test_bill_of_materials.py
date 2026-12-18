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


CONTAINERFILE = (
    "# An invented file.\n"
    "FROM registry.example/base/cc:nonroot@sha256:" + "ab" * 32 + "\n"
    "COPY ceyx /ceyx\n"
)


class ContainerBillOfMaterialsTest(unittest.TestCase):
    def test_cin_4_6_the_base_image_is_read_from_the_containerfile_pinned_by_digest(self):
        reference = bill_of_materials.base_image(CONTAINERFILE)
        self.assertEqual(reference, ("registry.example/base/cc", "nonroot", "sha256:" + "ab" * 32))

    def test_cin_4_6_a_base_image_without_digest_is_refused(self):
        with self.assertRaises(ValueError):
            bill_of_materials.base_image("FROM registry.example/base/cc:nonroot\n")
        with self.assertRaises(ValueError):
            bill_of_materials.base_image("COPY ceyx /ceyx\n")

    def test_adm_8_1_cin_4_6_the_image_lists_the_base_image_and_the_packages_of_ceyx(self):
        base = bill_of_materials.base_image(CONTAINERFILE)
        document = json.loads(bill_of_materials.render(metadata(), base))
        self.assertEqual(document["specVersion"], "1.5")
        self.assertEqual(
            document["metadata"]["component"],
            {"type": "container", "name": "ceyx", "version": "0.1.0"},
        )
        digest = "sha256:" + "ab" * 32
        self.assertEqual(
            document["components"][0],
            {
                "type": "container",
                "name": "registry.example/base/cc",
                "version": digest,
                "purl": "pkg:oci/cc@sha256%3A" + "ab" * 32
                + "?repository_url=registry.example/base/cc&tag=nonroot",
            },
        )
        names = [component["name"] for component in document["components"][1:]]
        self.assertEqual(names, ["a", "b"])
        self.assertEqual(
            bill_of_materials.render(metadata(), base), bill_of_materials.render(metadata(), base)
        )


if __name__ == "__main__":
    unittest.main()
