// The server of the test page copied every icon of the application whole before it served the page,
// as `npm run build` does (DSG-8.1, technology 9.4): the files are not in the repository. They are
// copied again beside, and compared, so that nothing writes the ones being served.
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, readdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

import { expect, test } from "@playwright/test";

const browserFolder = fileURLToPath(new URL("../../..", import.meta.url));

/** The files of `folder`, each with what it holds, by name. */
function filesOf(folder: string): Record<string, string> {
  return Object.fromEntries(
    readdirSync(folder)
      .toSorted()
      .map((name) => [name, readFileSync(join(folder, name), "utf8")]),
  );
}

test("dsg_8_1_the_icons_are_copied_before_the_test_page_is_served", () => {
  const beside = mkdtempSync(join(tmpdir(), "icons-"));
  try {
    execFileSync(process.execPath, ["scripts/copy-icons.mjs", beside], { cwd: browserFolder });
    expect(filesOf(join(browserFolder, "src/icons/svg"))).toMatchObject(filesOf(beside));
  } finally {
    rmSync(beside, { recursive: true });
  }
});
