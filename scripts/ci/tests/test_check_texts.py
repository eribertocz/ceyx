"""Tests of the check `texts` (ENG-3.17; standards.md test cases 16 and 17).

The catalogs, the registry and the code of each test are invented.
"""
import unittest

from scripts.ci.tests.support import SCRIPTS, TemporaryRepository

import check_texts

REGISTRY = (
    "| Code | Class | When | Message | Rule | Contract |\n"
    "|---|---|---|---|---|---|\n"
    "| `CYX_EXAMPLE_REFUSED` | `invalid_document` | When | Refused. | EXA-1.1 | — |\n"
    "| `CYX_EXAMPLE_FINDING` | `finding: advice` | When | Advice. | EXA-1.2 | — |\n"
)
ENGLISH = {
    "frame.title": "Ceyx",
    "list.more": "and {count, plural, one {# more} other {# more}}",
    "list.greeting": "Hello, {name}",
    "error.example_refused.title": "Refused.",
    "error.example_refused.action": "Try another.",
}
SPANISH = {
    "frame.title": "Ceyx",
    "list.more": "y {count, plural, one {# más} many {# más} other {# más}}",
    "list.greeting": "Hola, {name}",
    "error.example_refused.title": "Rechazado.",
    "error.example_refused.action": "Pruebe otro.",
}
CODE = 'const keys = ["frame.title", "list.more"];\nconst other = `list.greeting`;\n'
SAME = "# Same on purpose.\nes frame.title\n"


def catalog_file(name, texts):
    """Return the text of a catalog file that exports `texts` under `name`."""
    lines = [f"/** Invented texts. */\nexport const {name} = {{\n"]
    for key, text in texts.items():
        quoted = text.replace("\\", "\\\\").replace('"', '\\"')
        lines.append(f'  "{key}":\n    "{quoted}",\n')
    return "".join(lines) + "};\n"


class TextsCheckTest(unittest.TestCase):
    def setUp(self):
        self.repository = TemporaryRepository(self)
        self.english = dict(ENGLISH)
        self.spanish = dict(SPANISH)
        self.code = CODE
        self.same = SAME

    def problems(self):
        write = self.repository.write
        write("browser/src/texts/catalog/english/screens.ts", catalog_file("ENGLISH", self.english))
        write("browser/src/texts/catalog/spanish/screens.ts", catalog_file("SPANISH", self.spanish))
        write("browser/src/shell/keys.ts", self.code)
        write(check_texts.REGISTRY, REGISTRY)
        write(check_texts.SAME_TEXTS, self.same)
        return check_texts.find_problems(self.repository.root)

    def test_eng_3_17_complete_catalogs_pass(self):
        self.assertEqual(self.problems(), [])

    def test_eng_3_17_texts_joined_by_plus_are_one_text(self):
        self.repository.write(
            "browser/src/texts/catalog/english/screens.ts",
            'export const E = {\n  "a.b":\n    "one " +\n    "two \\"three\\"",\n};\n',
        )
        texts = check_texts.catalog_of(self.repository.root, "english")
        self.assertEqual(texts, {"a.b": 'one two "three"'})

    def test_eng_3_17_key_missing_in_a_language_fails(self):
        del self.spanish["list.greeting"]
        self.spanish["list.farewell"] = "Adiós"
        self.code += 'const extra = "list.farewell";\n'
        self.assertEqual(
            self.problems(),
            [
                "ENG-3.17: en: list.farewell: the key is missing",
                "ENG-3.17: es: list.greeting: the key is missing",
            ],
        )

    def test_eng_3_17_placeholder_present_only_in_spanish_fails(self):
        self.spanish["list.greeting"] = "Hola, {name} de {place}"
        self.assertEqual(
            self.problems(),
            ["ENG-3.17: es: list.greeting: the placeholders differ from those of en"],
        )

    def test_eng_3_17_message_with_a_count_and_no_plural_fails(self):
        self.spanish["list.more"] = "y {count} más"
        self.assertEqual(
            self.problems(), ["ENG-3.17: es: list.more: the placeholders differ from those of en"]
        )

    def test_eng_3_17_plural_without_every_category_of_the_language_fails(self):
        self.spanish["list.more"] = "y {count, plural, one {# más} other {# más}}"
        self.english["list.more"] = "and {count, plural, other {# more}}"
        self.assertEqual(
            self.problems(),
            [
                "ENG-3.17: en: list.more: the plural count lacks one",
                "ENG-3.17: es: list.more: the plural count lacks many",
            ],
        )

    def test_eng_3_17_and_1_more_and_37_more_have_their_forms_in_both_languages(self):
        self.assertEqual(check_texts.PLURAL_CATEGORIES["en"], ("one", "other"))
        self.assertEqual(check_texts.PLURAL_CATEGORIES["es"], ("one", "many", "other"))
        found = check_texts.placeholders_of(SPANISH["list.more"])
        self.assertEqual(found, [("count", "plural", frozenset({"one", "many", "other"}))])
        self.assertEqual(self.problems(), [])

    def test_eng_3_17_text_not_of_the_subset_fails(self):
        texts = (
            "{count, number}",
            "Open {",
            "Close }",
            "{n, plural, one {#}}",
            "{n, plural, =0 {none} other {#}}",
        )
        for text in texts:
            with self.subTest(text=text):
                self.spanish["list.greeting"] = text
                self.assertEqual(
                    self.problems(),
                    ["ENG-3.17: es: list.greeting: the text is not a message of the subset"],
                )

    def test_eng_3_17_select_and_nested_plural_are_of_the_subset(self):
        text = "{role, select, author {{count, plural, one {# draft} other {# drafts}}} other {{name}}}"
        found = check_texts.placeholders_of(text)
        self.assertEqual(
            [(name, kind) for name, kind, _ in found],
            [("count", "plural"), ("name", "argument"), ("role", "select")],
        )

    def test_eng_3_17_key_no_code_uses_fails(self):
        self.code = 'const keys = ["frame.title"];\n'
        self.assertEqual(
            self.problems(),
            [
                "ENG-3.17: en: list.more: no code uses the key",
                "ENG-3.17: en: list.greeting: no code uses the key",
            ],
        )

    def test_eng_3_17_a_key_made_from_a_part_is_declared_where_it_is_used(self):
        self.repository.write("browser/src/shell/made.ts", "const text = `list.${name}`;\n")
        self.assertEqual(
            self.problems(),
            [
                "ENG-3.17: browser/src/shell/made.ts: `list.${…}` makes keys the file does not"
                " declare: list.more, list.greeting"
            ],
        )
        self.repository.write(
            "browser/src/shell/made.ts",
            'const KEYS = ["list.more", "list.greeting"];\nconst text = `list.${name}`;\n',
        )
        self.assertEqual(self.problems(), [])

    def test_eng_3_17_the_keys_of_the_codes_need_no_declaration(self):
        self.repository.write("browser/src/texts/errors.ts", "const key = `error.${name}.title`;\n")
        self.assertEqual(self.problems(), [])

    def test_eng_3_14_eng_3_17_the_catalog_of_the_repository_passes(self):
        self.assertEqual(check_texts.find_problems(SCRIPTS.parent.parent), [])

    def test_eng_3_17_err_5_10_code_without_its_keys_fails(self):
        del self.english["error.example_refused.action"]
        del self.spanish["error.example_refused.action"]
        self.assertEqual(
            self.problems(),
            [
                "ENG-3.17: CYX_EXAMPLE_REFUSED: the code has not both its keys"
                " error.example_refused.title, error.example_refused.action"
            ],
        )

    def test_eng_3_17_error_key_of_a_code_not_in_the_registry_is_unused(self):
        self.english["error.example_gone.title"] = "Gone."
        self.spanish["error.example_gone.title"] = "Desaparecido."
        self.assertEqual(
            self.problems(), ["ENG-3.17: en: error.example_gone.title: no code uses the key"]
        )

    def test_eng_3_17_text_equal_to_english_without_an_entry_fails(self):
        self.same = "# None.\n"
        self.assertEqual(
            self.problems(),
            [
                "ENG-3.17: es: frame.title: the text equals the English one and texts-same.txt"
                " has no entry for it"
            ],
        )


if __name__ == "__main__":
    unittest.main()
