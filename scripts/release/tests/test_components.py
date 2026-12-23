"""Tests of `components.py` and `spdx.py` (REL-1.3): what the program holds, the license of each
component and its texts. The packages are invented and written by the test."""
import json
import pathlib
import tempfile
import unittest

from scripts.release import components, spdx


def metadata_package(name, version, manifest="Cargo.toml"):
    """Return one package as `cargo metadata` writes it."""
    return {"id": f"{name}@{version}", "name": name, "version": version, "license": "MIT",
            "license_file": None, "manifest_path": manifest}


class ExpressionTest(unittest.TestCase):
    def test_rel_1_3_an_expression_gives_its_licenses_once_in_order(self):
        for expression, expected in (
            ("MIT", ["MIT"]),
            ("MIT OR Apache-2.0", ["MIT", "Apache-2.0"]),
            ("ISC AND (Apache-2.0 OR ISC) AND MIT", ["ISC", "Apache-2.0", "MIT"]),
            ("((MIT))", ["MIT"]),
        ):
            with self.subTest(expression=expression):
                self.assertEqual(spdx.identifiers(expression), expected)

    def test_rel_1_3_what_is_not_an_expression_of_known_licenses_is_refused(self):
        for text in ("", "MIT License", "MIT/Apache-2.0", "MIT OR", "OR MIT", "(MIT", "MIT)", "()",
                     "MIT Apache-2.0", "SEE LICENSE IN LICENSE", "Invented-1.0", "../LICENSE",
                     "MIT WITH Invented-exception", "mit"):
            with self.subTest(text=text), self.assertRaises(spdx.NotAnExpression):
                spdx.identifiers(text)

    def test_rel_1_3_every_license_kept_has_its_standard_text(self):
        for path in spdx.LICENSES.iterdir():
            with self.subTest(license=path.name):
                self.assertEqual(path.suffix, ".txt")
                self.assertGreater(len(spdx.standard_text(path.stem)), 500)


class DescribeTest(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = pathlib.Path(folder.name)

    def write(self, path, content):
        """Write one file of the invented package."""
        target = self.folder / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(content if isinstance(content, bytes) else content.encode("utf-8"))

    def describe(self, expression="MIT", declared=None):
        """Return the component of the invented package."""
        return components.describe("invented", "1.0.0", "pkg:cargo/invented@1.0.0", expression,
                                   self.folder, declared)

    def paths(self, **arguments):
        """Return the paths of the texts of the invented package."""
        return [text.path for text in self.describe(**arguments).texts]

    def test_rel_1_3_a_package_carries_each_license_and_notice_in_any_folder(self):
        self.write("LICENSE-MIT", "One\r\nTwo\n")
        self.write("COPYING", "Three\n")
        self.write("NOTICE.txt", "Four\n")
        self.write("vendored/part/LICENSE", "Five\n")
        self.write("LICENSES/ISC.txt", "Six\n")
        self.write("src/license.rs", "fn license() {}\n")
        self.write("node_modules/other/LICENSE", "Seven\n")
        self.assertEqual(self.paths(), ["COPYING", "LICENSE-MIT", "LICENSES/ISC.txt",
                                        "vendored/part/LICENSE", "NOTICE.txt"])
        self.assertEqual(self.describe().texts[1].text, "One\nTwo\n")

    def test_rel_1_3_a_package_without_a_license_file_gets_the_standard_texts(self):
        self.write("NOTICE", "A notice\n")
        found = self.describe("MIT OR Apache-2.0")
        self.assertEqual([text.path for text in found.texts],
                         ["MIT, standard text", "Apache-2.0, standard text", "NOTICE"])
        self.assertEqual(found.texts[0].text, spdx.standard_text("MIT"))

    def test_rel_1_3_the_license_file_a_manifest_names_is_carried(self):
        self.write("TERMS", "Terms\n")
        self.assertEqual(self.paths(declared="TERMS"), ["TERMS"])

    def test_rel_1_3_a_component_without_an_spdx_license_stops_the_release_and_is_named(self):
        for expression in (None, "", "Custom", {"type": "MIT"}, ["MIT"]):
            with self.subTest(expression=expression):
                with self.assertRaisesRegex(components.ComponentRefused, "invented 1.0.0"):
                    self.describe(expression)

    def test_rel_1_3_a_license_that_is_empty_or_not_utf_8_stops_the_release(self):
        for content in (b" \n", b"\xff\xfe"):
            self.write("LICENSE", content)
            with self.subTest(content=content), self.assertRaises(components.ComponentRefused):
                self.describe()

    def test_rel_1_3_a_package_of_npm_has_its_scope_in_its_package_url(self):
        self.write("package.json", json.dumps(
            {"name": "@invented/part", "version": "2.0.0", "license": "ISC"}))
        found = components.npm_package(self.folder)
        self.assertEqual(found.purl, "pkg:npm/%40invented/part@2.0.0")
        self.assertEqual(found.license, "ISC")

    def test_rel_1_3_the_old_separator_is_read_only_for_a_crate(self):
        self.assertEqual(components.crate_expression("MIT/Apache-2.0"), "MIT OR Apache-2.0")
        self.assertEqual(components.crate_expression("Apache-2.0 / MIT"), "Apache-2.0 OR MIT")
        self.assertIsNone(components.crate_expression(None))
        self.write("package.json", json.dumps(
            {"name": "invented", "version": "1.0.0", "license": "MIT/Apache-2.0"}))
        with self.assertRaises(components.ComponentRefused):
            components.npm_package(self.folder)

    def test_rel_1_3_the_standard_library_is_a_component_with_the_notices_of_its_toolchain(self):
        with self.assertRaises(components.ComponentRefused):
            components.standard_library("1.97.0", self.folder)
        self.write(components.STANDARD_LIBRARY_NOTICES, "Notices\n")
        found = components.standard_library("1.97.0", self.folder)
        self.assertEqual((found.name, found.version, found.license),
                         ("std", "1.97.0", "MIT OR Apache-2.0"))
        self.assertEqual(found.texts[-1].text, "Notices\n")

    def test_rel_1_3_components_written_for_another_job_are_read_the_same(self):
        self.write("LICENSE", "Un texto con acentos: ñ\n")
        self.write("package.json", json.dumps({"name": "b", "version": "1.0.0", "license": "MIT"}))
        path = self.folder / "written.json"
        found = [components.npm_package(self.folder), self.describe()._replace(name="a")]
        components.write_components(found, path)
        self.assertEqual(components.read_components(path), [found[1], found[0]])


class LinkedPackagesTest(unittest.TestCase):
    METADATA = {"packages": [metadata_package("ceyx", "0.4.0"), metadata_package("part", "1.0.0"),
                             metadata_package("part", "2.0.0"), metadata_package("unused", "1.0.0")]}

    def test_rel_1_3_only_what_cargo_tree_names_is_linked(self):
        tree = "ceyx v0.4.0 (/work/crates/ceyx)\npart v1.0.0\npart v2.0.0\npart v1.0.0\n"
        found = components.linked_packages(tree, self.METADATA)
        self.assertEqual([package["id"] for package in found], ["part@1.0.0", "part@2.0.0"])

    def test_rel_1_3_a_line_that_names_no_package_stops_the_release(self):
        for tree in ("ceyx v0.4.0\npart v3.0.0\n", "ceyx v0.4.0\nsomething\n", "part v1.0.0\n", ""):
            with self.subTest(tree=tree), self.assertRaises(components.ComponentRefused):
                components.linked_packages(tree, self.METADATA)

    def test_rel_1_3_components_are_ordered_by_name_then_version_byte_by_byte(self):
        found = [components.Component(name, version, "", "MIT", ())
                 for name, version in (("b", "1.0.0"), ("a", "1.9.0"), ("a", "1.10.0"), ("B", "1.0.0"))]
        self.assertEqual([component[:2] for component in sorted(found, key=components.order)],
                         [("B", "1.0.0"), ("a", "1.10.0"), ("a", "1.9.0"), ("b", "1.0.0")])


if __name__ == "__main__":
    unittest.main()
