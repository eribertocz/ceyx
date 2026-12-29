"""Tests of the check `size-budget` (ENG-7.4, PRF-3.16, PRF-3.17; performance.md test case 16).

The check is a Node script, since Brotli is in the standard library of Node and not of Python;
each test writes an invented build, a Vite manifest and its files, and runs the script on it.
Incompressible files come from a seeded generator, so every run writes the same bytes.
"""
import json
import random
import subprocess
import unittest

from scripts.ci.tests.support import SCRIPTS, TemporaryRepository

CHECK = SCRIPTS / "check_size_budget.mjs"
BUDGETS = SCRIPTS / "size_budgets"
ENTRY = "index.html"
ADMINISTRATION = "src/shell/screens/AdministrationScreen.svelte"
KB = 1000


def incompressible(size, seed=0):
    """Return `size` bytes that Brotli cannot make smaller."""
    return random.Random(seed).randbytes(size)


def rows_of_the_repository():
    """Return every row of the budgets, those of each area in the order of the files."""
    files = sorted(BUDGETS.glob("*.json"))
    return [row for file in files for row in json.loads(file.read_text(encoding="utf-8"))["chunks"]]


def budgets_of_the_repository():
    """Return the rule, the source and the budget of each row that has a budget."""
    rows = rows_of_the_repository()
    return [(row["rule"], row["source"], row["budget_bytes"]) for row in rows
            if "budget_bytes" in row]


def compressed_size(path):
    """Return the size of the file at `path` compressed with Brotli at quality 11, by Node."""
    script = ("const z=require('node:zlib');const b=require('node:fs').readFileSync(process.argv[1]);"
              "console.log(z.brotliCompressSync(b,{params:{[z.constants.BROTLI_PARAM_QUALITY]:11}})"
              ".length)")
    output = subprocess.run(["node", "-e", script, str(path)], capture_output=True, text=True,
                            check=True)
    return int(output.stdout)


class SizeBudgetTest(unittest.TestCase):
    def setUp(self):
        self.build = TemporaryRepository(self)
        self.manifest = {}

    def add_chunk(self, source, files, imports=()):
        """Add a chunk to the build: its script first, then style sheets and assets by suffix, and
        the keys of the chunks it imports."""
        entry = {"imports": list(imports)}
        for name, content in files.items():
            path = self.build.write(name, "")
            path.write_bytes(content)
            if name.endswith(".js"):
                entry["file"] = name
            elif name.endswith(".css"):
                entry.setdefault("css", []).append(name)
            else:
                entry.setdefault("assets", []).append(name)
        self.manifest[source] = entry

    def run_check(self, budgets=None):
        """Run the check with `budgets`, or with those of the repository, whose build has every
        chunk they name: a small one for each screen."""
        if budgets is None:
            for index, row in enumerate(rows_of_the_repository()):
                if row["source"] not in self.manifest:
                    self.add_chunk(row["source"], {f"assets/{index}.js": b"export {};\n"})
        self.build.write("manifest.json", json.dumps(self.manifest))
        arguments = ["node", str(CHECK), str(self.build.root)]
        if budgets is not None:
            budgets_file = self.build.write("budgets.json", json.dumps({"chunks": budgets}))
            arguments.append(str(budgets_file))
        result = subprocess.run(arguments, capture_output=True, text=True, check=False)
        return result.returncode, result.stdout.splitlines()

    def test_prf_3_17_entry_chunk_of_201_kb_fails(self):
        self.add_chunk(ENTRY, {"assets/main.js": incompressible(201 * KB)})
        status, lines = self.run_check()
        self.assertEqual(status, 1)
        size = compressed_size(self.build.root / "assets/main.js")
        self.assertGreater(size, 200 * KB)
        self.assertEqual(lines[0], f"PRF-3.17: chunk {ENTRY} is {size} bytes with Brotli, "
                                   "more than its budget of 200000")

    def test_prf_3_17_entry_chunk_within_200_kb_passes(self):
        self.add_chunk(ENTRY, {"assets/main.js": incompressible(199 * KB)})
        row = {"rule": "PRF-3.17", "chunk": "Entry", "source": ENTRY, "budget_bytes": 200 * KB}
        self.assertEqual(self.run_check([row]), (0, []))

    def test_prf_3_17_the_budget_of_the_entry_is_200_kb_of_1000_bytes(self):
        self.assertIn(("PRF-3.17", ENTRY, 200 * KB), budgets_of_the_repository())

    def test_prf_3_24_the_budget_of_administration_is_100_kb_of_1000_bytes(self):
        self.assertIn(("PRF-3.24", ADMINISTRATION, 100 * KB), budgets_of_the_repository())

    def test_prf_3_16_the_size_is_the_sum_of_the_brotli_sizes_of_the_chunk_files(self):
        self.add_chunk(ENTRY, {"assets/main.js": incompressible(3 * KB, seed=1),
                               "assets/main.css": b"body { margin: 0; }\n" * 500,
                               "assets/logo.svg": incompressible(2 * KB, seed=2)})
        size = sum(compressed_size(self.build.root / name)
                   for name in ("assets/main.js", "assets/main.css", "assets/logo.svg"))
        exact = [{"rule": "PRF-3.17", "chunk": "Entry", "source": ENTRY, "budget_bytes": size}]
        self.assertEqual(self.run_check(exact), (0, []))
        under = [dict(exact[0], budget_bytes=size - 1)]
        self.assertEqual(self.run_check(under)[0], 1)

    def test_prf_3_16_font_files_are_left_out_of_the_size_of_a_chunk(self):
        fonts = {f"assets/inter.{extension}": incompressible(50 * KB, seed=index)
                 for index, extension in enumerate(("woff2", "woff", "ttf", "otf"), start=3)}
        self.add_chunk(ENTRY, {"assets/main.js": incompressible(150 * KB, seed=1), **fonts})
        row = {"rule": "PRF-3.17", "chunk": "Entry", "source": ENTRY, "budget_bytes": 151 * KB}
        self.assertEqual(self.run_check([row]), (0, []))

    def test_prf_3_16_prf_3_17_a_script_over_the_budget_fails_beside_its_fonts(self):
        self.add_chunk(ENTRY, {"assets/main.js": incompressible(201 * KB, seed=1),
                               "assets/inter.woff2": incompressible(50 * KB, seed=3)})
        status, lines = self.run_check()
        size = compressed_size(self.build.root / "assets/main.js")
        self.assertEqual((status, lines[0]),
                         (1, f"PRF-3.17: chunk {ENTRY} is {size} bytes with Brotli, "
                             "more than its budget of 200000"))

    def test_prf_3_16_eng_7_4_a_chunk_no_row_names_fails(self):
        self.add_chunk(ENTRY, {"assets/main.js": b"export {};\n"})
        self.add_chunk("src/other.ts", {"assets/other.js": b"export {};\n"})
        self.assertEqual(self.run_check(),
                         (1, ["PRF-3.16: chunk src/other.ts is named by no row of the budgets"]))

    def test_prf_3_16_a_row_whose_chunk_is_not_in_the_build_fails(self):
        self.add_chunk("src/other.ts", {"assets/other.js": b"export {};\n"})
        other = {"rule": "PRF-3.18", "chunk": "Other", "source": "src/other.ts",
                 "budget_bytes": KB}
        entry = {"rule": "PRF-3.17", "chunk": "Entry", "source": ENTRY, "budget_bytes": KB}
        self.assertEqual(self.run_check([other, entry]),
                         (1, [f"PRF-3.17: chunk {ENTRY} is not in the build"]))

    def test_prf_3_16_an_asset_entry_of_the_manifest_is_not_a_chunk(self):
        self.add_chunk(ENTRY, {"assets/main.js": b"export {};\n"})
        self.build.write("assets/font.woff2", "font")
        self.manifest["fonts/font.woff2"] = {"file": "assets/font.woff2", "src": "fonts/font.woff2"}
        self.assertEqual(self.run_check(), (0, []))

    def test_prf_3_16_a_build_without_a_manifest_fails(self):
        result = subprocess.run(["node", str(CHECK), str(self.build.root)],
                                capture_output=True, text=True, check=False)
        self.assertEqual(result.returncode, 1)
        self.assertTrue(result.stdout.startswith("PRF-3.16: the build cannot be measured: "))

    def screen(self, size, **row):
        """Add the entry and a screen of `size` bytes, half of them in a chunk it shares with
        another; return the rows of the budgets, `row` in that of the screen."""
        shared = "_shared-abc.js"
        self.add_chunk(ENTRY, {"assets/main.js": incompressible(KB, seed=9)})
        self.add_chunk(shared, {"assets/shared.js": incompressible(size // 2, seed=1)}, [ENTRY])
        self.add_chunk("src/Screen.svelte",
                       {"assets/screen.js": incompressible(size - size // 2, seed=2)},
                       [ENTRY, shared])
        return [{"rule": "PRF-3.17", "chunk": "Entry", "source": ENTRY, "budget_bytes": 2 * KB},
                {"rule": "UXQ-6.3", "chunk": "Screen", "source": "src/Screen.svelte", **row}]

    def test_uxq_6_3_the_test_case_21_a_screen_3_percent_bigger_without_a_reason_fails(self):
        budgets = self.screen(103 * KB, bytes=100 * KB)
        status, lines = self.run_check(budgets)
        size = sum(compressed_size(self.build.root / name)
                   for name in ("assets/shared.js", "assets/screen.js"))
        self.assertEqual((status, lines),
                         (1, [f"UXQ-6.3: chunk src/Screen.svelte is {size} bytes with Brotli, more "
                              "than 2 % over the 100000 written in its row; say in its `raised` "
                              "the new size and why"]))

    def test_uxq_6_3_a_screen_within_2_percent_or_raised_with_a_reason_passes(self):
        self.assertEqual(self.run_check(self.screen(101 * KB, bytes=100 * KB)), (0, []))
        reason = {"to": 110 * KB, "why": "The list of the versions of an item (NAV-22.1)."}
        self.assertEqual(self.run_check(self.screen(110 * KB, bytes=100 * KB, raised=reason)),
                         (0, []))

    def test_uxq_6_3_a_raise_with_no_reason_or_to_less_than_it_is_fails(self):
        for reason in ({"to": 110 * KB, "why": " "}, {"to": 105 * KB, "why": "A list."}):
            budgets = self.screen(110 * KB, bytes=100 * KB, raised=reason)
            status, lines = self.run_check(budgets)
            self.assertEqual((status, len(lines)), (1, 1))

    def test_uxq_6_3_each_screen_of_the_application_has_its_row_with_its_bytes(self):
        rows = rows_of_the_repository()
        screens = sorted(path.name for path in
                         (SCRIPTS.parent.parent / "browser/src/shell/screens").glob("*Screen.svelte"))
        named = [row["source"].rsplit("/", 1)[-1] for row in rows]
        self.assertEqual([name for name in screens if name not in named], [])
        self.assertEqual([row["source"] for row in rows if "bytes" not in row], [])

    def test_prf_3_16_the_budgets_of_every_area_are_read_and_a_chunk_has_one_row(self):
        self.add_chunk(ENTRY, {"assets/main.js": b"export {};\n"})
        self.add_chunk("src/Screen.svelte", {"assets/screen.js": incompressible(2 * KB)})
        self.build.write("manifest.json", json.dumps(self.manifest))
        entry = {"rule": "PRF-3.17", "chunk": "Entry", "source": ENTRY, "budget_bytes": KB}
        screen = {"rule": "UXQ-6.3", "chunk": "Screen", "source": "src/Screen.svelte",
                  "budget_bytes": KB}
        self.build.write("areas/entry.json", json.dumps({"chunks": [entry]}))
        self.build.write("areas/screen.json", json.dumps({"chunks": [screen]}))
        run = ["node", str(CHECK), str(self.build.root), str(self.build.root / "areas")]
        lines = subprocess.run(run, capture_output=True, text=True, check=False).stdout
        self.assertTrue(lines.startswith("UXQ-6.3: chunk src/Screen.svelte is "), lines)
        self.build.write("areas/again.json", json.dumps({"chunks": [entry]}))
        lines = subprocess.run(run, capture_output=True, text=True, check=False).stdout
        self.assertEqual(lines, "PRF-3.16: the build cannot be measured: "
                                "two rows name the chunk index.html\n")


if __name__ == "__main__":
    unittest.main()
