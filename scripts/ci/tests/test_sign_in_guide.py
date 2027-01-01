"""Tests of what the installation guide says of a refused sign-in (SGN-12.7): the names of its tables
are those the server writes, each with its meaning and its correction in one line. They read the
committed files; no network."""
import pathlib
import re
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[3]
GUIDE = ROOT / "docs" / "installation.md"
RULES = ROOT / "spec" / "behavior" / "sign-in-reasons.md"
ATTEMPT = ROOT / "crates" / "sign_in" / "src" / "attempt"
SCOPE_LINE = "sign_in_scope_missing."

CHAPTER = re.compile(r"^## 3\. The identity provider\n(.*?)^## ", re.MULTILINE | re.DOTALL)
SECTION = re.compile(r"^### When a sign-in is refused\n(.*?)^### ", re.MULTILINE | re.DOTALL)
NAME = re.compile(r"=> \"([a-z_.]+)\"")
RULE_NAME = re.compile(r"^  \| `([a-z_]+)` \|", re.MULTILINE)


def names_of_the_code():
    """Return the names the code gives to the reasons and to the scopes that were not given."""
    reasons = NAME.findall((ATTEMPT / "reason.rs").read_text(encoding="utf-8"))
    scopes = NAME.findall((ATTEMPT / "scopes.rs").read_text(encoding="utf-8"))
    return reasons + [name for name in scopes if name.startswith(SCOPE_LINE)]


def chapter():
    """Return the chapter of the guide on the identity provider."""
    return CHAPTER.search(GUIDE.read_text(encoding="utf-8")).group(1)


def rows():
    """Return the cells of each row of the tables of the guide, without their heads."""
    lines = SECTION.search(chapter()).group(1).splitlines()
    table = [line.strip("|").split("|") for line in lines if line.startswith("| `")]
    return [[cell.strip() for cell in cells] for cells in table]


class SignInGuideTest(unittest.TestCase):
    def test_sgn_12_7_case_8_the_guide_has_the_names_of_the_code_and_no_other(self):
        written = [cells[0].strip("`") for cells in rows()]
        self.assertEqual(sorted(written), sorted(names_of_the_code()))
        self.assertEqual(len(written), len(set(written)))

    def test_sgn_12_7_the_names_are_those_of_the_rules(self):
        rules = RULES.read_text(encoding="utf-8")
        added = RULE_NAME.findall(rules)
        self.assertEqual(len(added), 6)
        scopes = re.findall(r"`(sign_in_scope_missing\.[a-z_]+)`", rules.split("## Test cases")[0])
        expected = {*added, "provider_error", "exchange_failed", *scopes}
        self.assertEqual(set(names_of_the_code()), expected)

    def test_sgn_12_7_each_name_says_what_it_means_and_how_to_correct_it(self):
        for cells in rows():
            with self.subTest(name=cells[0]):
                self.assertEqual(len(cells), 3)
                self.assertTrue(all(cells))

    def test_sgn_12_7_the_guide_says_that_the_scope_groups_is_never_asked_for(self):
        text = " ".join(chapter().split())
        self.assertIn("Ceyx never asks for the scope `groups`", text)


if __name__ == "__main__":
    unittest.main()
