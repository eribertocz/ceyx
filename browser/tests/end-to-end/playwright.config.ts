// The configuration of the checks `image`, `interaction` and `accessibility` (TST-2.5 kinds 9 to
// 11, CIN-1.4), which run inside the container of Playwright pinned by its digest (TST-2.1,
// CIN-1.1). An image passes only when no pixel differs from its reference image, and a missing
// reference image fails instead of being written (TST-2.1, FLU-6.5). Nothing is retried and a
// focused test fails the run (TST-1.3). The projects are those of `matrix.ts` and those of the walks
// (`walks/projects.ts`).
import { defineConfig } from "@playwright/test";
import { fileURLToPath } from "node:url";

import { matrixProjects } from "./matrix";
import { applicationFolder, testPageAddress } from "./server";
import { withWalks } from "./walks/projects";

const browserFolder = fileURLToPath(new URL("../..", import.meta.url));
const resultsFolder = fileURLToPath(new URL("../../../target/end-to-end", import.meta.url));

export default defineConfig({
  testMatch: "**/*.end-to-end.ts",
  forbidOnly: true,
  retries: 0,
  fullyParallel: true,
  reporter: [["list"]],
  outputDir: resultsFolder,
  updateSnapshots: "none",
  snapshotPathTemplate: "{testDir}/references/{arg}/{projectName}{ext}",
  expect: {
    toHaveScreenshot: {
      threshold: 0,
      maxDiffPixels: 0,
      animations: "disabled",
      caret: "hide",
      stylePath: fileURLToPath(new URL("image/still.css", import.meta.url)),
      scale: "css",
    },
  },
  use: { baseURL: testPageAddress, trace: "off" },
  projects: withWalks(matrixProjects()),
  webServer: {
    command: [
      "npx vite build --config tests/end-to-end/vite.config.ts",
      `npx vite build --outDir ${applicationFolder}`,
      "npx vite preview --config tests/end-to-end/vite.config.ts",
    ].join(" && "),
    cwd: browserFolder,
    url: testPageAddress,
    reuseExistingServer: false,
  },
});
