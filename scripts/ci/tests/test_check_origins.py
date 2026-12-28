"""Tests of `check_origins.py` (ENG-7.5; standards.md test case 25b): each SHA-256 written by hand
says beside it where it comes from. Each fixture is an invented repository."""
import unittest

from scripts.ci.tests.support import SCRIPTS, TemporaryRepository

import check_origins

ROOT = SCRIPTS.parent.parent
HEX = "0123456789abcdef" * 4
OTHER = "fedcba9876543210" * 4
SIGNED = "# Origin (ENG-7.5): signed list of one 1.2.3; 2026-12-28; `one verify list`.\n"
UNSIGNED = ("# Origin (ENG-7.5): no signed list; the registry of one, by\n"
            "# its tag; 2026-12-28; `one inspect tag`, then `sha256sum`.\n")


class OriginsTest(unittest.TestCase):
    def problems(self, path, text):
        repository = TemporaryRepository(self)
        repository.write(path, text)
        return check_origins.find_problems(repository.root)

    def test_eng_7_5_case_25b_a_sha_256_without_the_comment_of_its_origin_fails(self):
        for path, text in (("scripts/ci/one.toml", f'sha256 = "{HEX}"\n'),
                           ("scripts/release/one.py", f'IMAGE = (\n    "one:1"\n    "@sha256:{HEX}",\n)\n'),
                           ("scripts/release/Containerfile", f"# The base.\nFROM one@sha256:{HEX}\n"),
                           (".github/workflows/one.yml", f"    container:\n      image: one@sha256:{HEX}\n"),
                           ("conformance/one/store.py", f'IMAGE = "one:1@sha256:{HEX}"\n')):
            with self.subTest(path=path):
                [problem] = self.problems(path, text)
                self.assertTrue(problem.startswith(f"ENG-7.5: {path}:"), problem)
                self.assertIn(HEX, problem)

    def test_eng_7_5_a_comment_of_origin_beside_it_passes(self):
        for comment in (SIGNED, UNSIGNED):
            for path, text in (("scripts/ci/one.toml", f'{comment}sha256 = "{HEX}"\n'),
                               ("scripts/release/one.py",
                                f'IMAGES = (\n{comment}    "one:1"\n    "@sha256:{HEX}",\n)\n'),
                               ("scripts/release/two.py",
                                f'{comment}IMAGE = (\n    "one:1"\n    "@sha256:{HEX}"\n)\n'),
                               (".github/workflows/one.yml",
                                f"{comment}    container:\n      image: one@sha256:{HEX}\n"),
                               ("scripts/release/Containerfile",
                                f"# The base.\n{comment}FROM one@sha256:{HEX}\n")):
                with self.subTest(path=path, comment=comment):
                    self.assertEqual(self.problems(path, text), [])

    def test_eng_7_5_a_comment_that_lacks_a_part_fails(self):
        for comment in ("# The SHA-256 of one.\n", SIGNED.replace("2026-12-28; ", ""),
                        SIGNED.replace("`", ""), SIGNED.replace("signed list of one 1.2.3; ", ""),
                        UNSIGNED.replace("the registry of one, by\n# its tag; ", ""),
                        SIGNED + "\n", SIGNED + 'version = "1.2.3"\n'):
            with self.subTest(comment=comment):
                self.assertEqual(len(self.problems("scripts/ci/one.toml",
                                                   f'{comment}sha256 = "{HEX}"\n')), 1)

    def test_eng_7_5_a_value_says_its_origin_once_in_a_file_and_another_value_its_own(self):
        text = f'{SIGNED}one = "{HEX}"\n\ntwo = "{HEX}"\n'
        self.assertEqual(self.problems("scripts/ci/one.toml", text), [])
        self.assertEqual(len(self.problems("scripts/ci/one.toml", text + f'three = "{OTHER}"\n')), 1)

    def test_eng_7_5_lock_files_invented_values_and_keys_need_no_comment(self):
        for path, text in (("scripts/ci/tests/test_one.py", f'ONE = "{HEX}"\n'),
                           ("conformance/requirements.txt", f"one==1 --hash=sha256:{HEX}\n"),
                           ("conformance/one/server.py", f'SESSION_KEY = "{HEX}"\n'),
                           ("scripts/ci/one.py", f'COMMIT = "{HEX[:40]}"\n')):
            with self.subTest(path=path):
                self.assertEqual(self.problems(path, text), [])

    def test_eng_7_5_every_sha_256_of_the_repository_says_its_origin(self):
        self.assertEqual(check_origins.find_problems(ROOT), [])

    def test_eng_7_5_the_list_of_files_that_still_lack_an_origin_is_closed(self):
        self.assertLessEqual(set(check_origins.STILL_WITHOUT), {
            "conformance/identity/providers.py", "conformance/upgrade/store.py"})

    def test_eng_7_5_a_file_that_still_lacks_its_origin_is_named_only_while_it_does(self):
        for path in check_origins.STILL_WITHOUT:
            with self.subTest(path=path):
                text = (ROOT / path).read_text(encoding="utf-8")
                self.assertNotEqual(check_origins.problems_of(path, text), [])


if __name__ == "__main__":
    unittest.main()
