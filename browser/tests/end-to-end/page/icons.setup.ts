// Copies the icons of the application into `src/icons/svg/` before the test page is first asked
// for, as `npm run build` does (DSG-8.1, technology 9.4): the files are not in the repository.
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";

import { test } from "@playwright/test";

const browserFolder = fileURLToPath(new URL("../../..", import.meta.url));

test("dsg_8_1_the_icons_are_copied_before_the_test_page_is_served", () => {
  execFileSync(process.execPath, ["scripts/copy-icons.mjs"], { cwd: browserFolder });
});
