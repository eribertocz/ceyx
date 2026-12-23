"""The check `upgrade` finds a document the last release could not read; without these cases, a
search that finds nothing would prove nothing. The schemas are those of the working tree."""
import json
import unittest

from conformance.upgrade.documents import ROOT, refused, stored_documents, validators

EXAMPLES = ROOT / "contracts" / "examples"


def example(contract, name):
    """The example `name` of `contract`."""
    return json.loads((EXAMPLES / contract / f"{name}.json").read_text(encoding="utf-8"))


def stored(document):
    """The bytes of an object that holds `document` as the body of a step."""
    return json.dumps({"kind": "state", "body": document}).encode("utf-8")


class DocumentTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.schemas = validators(ROOT)

    def test_adm_11_4_sto_11_7_a_value_the_last_release_does_not_know_is_found(self):
        """A planted value of a closed list, in a document of the same version."""
        known, unknown = example("ceyx.grants", "two_groups"), example("ceyx.grants", "two_groups")
        unknown["grants"][0]["level"] = "invented"
        objects = {"grants/a/1": stored(known), "grants/a/2": stored(unknown)}
        [(name, contract, why)] = refused(objects, self.schemas)
        self.assertEqual((name, contract), ("grants/a/2", "ceyx.grants"))
        self.assertIn("invented", why)

    def test_adm_11_4_sto_11_7_a_newer_major_version_is_found(self):
        newer = {**example("ceyx.grants", "no_grant"), "contract_version": "2.0.0"}
        self.assertEqual([found[0] for found in refused({"grants/a/1": stored(newer)}, self.schemas)], ["grants/a/1"])

    def test_adm_11_4_a_contract_the_last_release_does_not_have_is_not_compared(self):
        without = {name: schema for name, schema in self.schemas.items() if name != "ceyx.grants"}
        document = {"contract": "ceyx.grants", "contract_version": "2.0.0"}
        self.assertEqual(refused({"grants/a/1": stored(document)}, without), [])

    def test_adm_11_4_a_sealed_step_and_a_file_are_no_documents(self):
        objects = {"sessions/a/1": b"\x00\x01noise", "content/b": b"export const a=1;", "content/c": b"[1]"}
        self.assertEqual(stored_documents(objects), {})
