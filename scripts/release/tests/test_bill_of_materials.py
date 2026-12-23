"""Tests of `bill_of_materials.py` (REL-1.4, CIN-4.6). The components are invented: no `cargo`,
no network."""
import json
import unittest

from scripts.release import bill_of_materials, components

FOUND = [
    components.Component("@invented/a", "2.0.0", "pkg:npm/%40invented/a@2.0.0", "MIT", ()),
    components.Component("b", "1.0.0", "pkg:cargo/b@1.0.0", "MIT OR Apache-2.0", ()),
]
CONTAINERFILE = (
    "# An invented file.\n"
    "FROM registry.example/base/cc:nonroot@sha256:" + "ab" * 32 + " AS base\n\n"
    "FROM scratch\n"
    "COPY --from=base /lib /lib\n"
)


def archive_bill():
    """Return the text of the bill of an invented archive."""
    return bill_of_materials.archive_bill("0.4.0", "Apache-2.0", FOUND)


class ArchiveBillTest(unittest.TestCase):
    def test_rel_1_4_the_bill_holds_the_program_and_each_component_with_its_license(self):
        document = json.loads(archive_bill())
        self.assertEqual((document["bomFormat"], document["specVersion"], document["version"]),
                         ("CycloneDX", "1.5", 1))
        self.assertEqual(document["metadata"]["component"],
                         {"type": "application", "name": "ceyx", "version": "0.4.0"})
        self.assertEqual(document["components"], [
            {"type": "application", "name": "ceyx", "version": "0.4.0",
             "purl": "pkg:github/eribertocz/ceyx@v0.4.0", "licenses": [{"expression": "Apache-2.0"}]},
            {"type": "library", "name": "@invented/a", "version": "2.0.0",
             "purl": "pkg:npm/%40invented/a@2.0.0", "licenses": [{"expression": "MIT"}]},
            {"type": "library", "name": "b", "version": "1.0.0", "purl": "pkg:cargo/b@1.0.0",
             "licenses": [{"expression": "MIT OR Apache-2.0"}]},
        ])

    def test_rel_1_4_the_same_components_give_the_same_bytes_without_time_or_serial(self):
        text = archive_bill()
        self.assertEqual(text, archive_bill())
        self.assertEqual(text, json.dumps(json.loads(text), indent=2, sort_keys=True) + "\n")
        self.assertNotIn("timestamp", text)
        self.assertNotIn("serialNumber", text)


class ContainerBillOfMaterialsTest(unittest.TestCase):
    def test_cin_4_6_the_base_image_is_read_from_the_containerfile_pinned_by_digest(self):
        reference = bill_of_materials.base_image(CONTAINERFILE)
        self.assertEqual(reference, ("registry.example/base/cc", "nonroot", "sha256:" + "ab" * 32))

    def test_cin_4_6_an_image_that_is_not_only_one_base_pinned_by_digest_is_refused(self):
        for text in (
            "FROM registry.example/base/cc:nonroot AS base\nFROM scratch\n",
            "COPY ceyx /ceyx\n",
            CONTAINERFILE.replace("FROM scratch", "FROM registry.example/other:1"),
            CONTAINERFILE + "FROM scratch\n",
        ):
            with self.subTest(text=text), self.assertRaises(ValueError):
                bill_of_materials.base_image(text)

    def test_adm_8_1_cin_4_6_the_image_lists_the_base_image_and_what_the_archive_holds(self):
        archive = json.loads(archive_bill())
        base = bill_of_materials.base_image(CONTAINERFILE)
        document = json.loads(bill_of_materials.image_bill(archive, base))
        self.assertEqual(document["specVersion"], "1.5")
        self.assertEqual(document["metadata"]["component"],
                         {"type": "container", "name": "ceyx", "version": "0.4.0"})
        self.assertEqual(document["components"][0], {
            "type": "container",
            "name": "registry.example/base/cc",
            "version": "sha256:" + "ab" * 32,
            "purl": "pkg:oci/cc@sha256%3A" + "ab" * 32
            + "?repository_url=registry.example/base/cc&tag=nonroot",
        })
        self.assertEqual(document["components"][1:], archive["components"])


if __name__ == "__main__":
    unittest.main()
