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
BUDGETS = SCRIPTS / "size_budgets.json"
ENTRY = "index.html"
ADMINISTRATION = "src/administration/areas/index.ts"
KB = 1000


def incompressible(size, seed=0):
    """Return `size` bytes that Brotli cannot make smaller."""
    return random.Random(seed).randbytes(size)


def budgets_of_the_repository():
    """Return the rule, the source and the budget of each row of the budgets."""
    rows = json.loads(BUDGETS.read_text(encoding="utf-8"))["chunks"]
    return [(row["rule"], row["source"], row["budget_bytes"]) for row in rows]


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

    def add_chunk(self, source, files):
        """Add a chunk to the build: its script first, then style sheets and assets by suffix."""
        entry = {}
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
        chunk they name: a small one for Administration."""
        if budgets is None:
            self.add_chunk(ADMINISTRATION, {"assets/administration.js": b"export {};\n"})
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
        self.assertEqual(lines, [f"PRF-3.17: chunk {ENTRY} is {size} bytes with Brotli, "
                                 "more than its budget of 200000"])

    def test_prf_3_17_entry_chunk_within_200_kb_passes(self):
        self.add_chunk(ENTRY, {"assets/main.js": incompressible(199 * KB)})
        self.assertEqual(self.run_check(), (0, []))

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
        self.assertEqual(self.run_check(), (0, []))

    def test_prf_3_16_prf_3_17_a_script_over_the_budget_fails_beside_its_fonts(self):
        self.add_chunk(ENTRY, {"assets/main.js": incompressible(201 * KB, seed=1),
                               "assets/inter.woff2": incompressible(50 * KB, seed=3)})
        status, lines = self.run_check()
        size = compressed_size(self.build.root / "assets/main.js")
        self.assertEqual((status, lines),
                         (1, [f"PRF-3.17: chunk {ENTRY} is {size} bytes with Brotli, "
                              "more than its budget of 200000"]))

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


if __name__ == "__main__":
    unittest.main()
