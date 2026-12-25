/**
 * What a person feels, measured every night in Chromium (PRF-8.5, UXQ-5.3, UXQ-6.2): the released
 * application with the large library, the processor slowed 4 times and the window of a phone
 * (PRF-2.4). One test at a time, so that nothing else takes the processor; none is run again: a
 * slow value is a slow value (PRF-7.6, TST-1.3).
 */
import { defineConfig, devices } from "@playwright/test";
import { fileURLToPath } from "node:url";

import { ADDRESS } from "./server";

export default defineConfig({
  testDir: ".",
  testMatch: "**/*.speed.ts",
  globalSetup: "./server.ts",
  forbidOnly: true,
  retries: 0,
  workers: 1,
  reporter: [["list"]],
  timeout: 20 * 60_000,
  expect: { timeout: 30_000 },
  outputDir: fileURLToPath(new URL("../../../target/speed", import.meta.url)),
  projects: [
    {
      name: "chromium",
      use: {
        ...devices["Desktop Chrome"],
        baseURL: ADDRESS,
        // A control that cannot be pressed fails its screen, rather than hold the night.
        actionTimeout: 30_000,
        ignoreHTTPSErrors: true,
        viewport: { width: 390, height: 844 },
        hasTouch: true,
        locale: "en",
        timezoneId: "UTC",
        trace: "off",
        // What is measured starts without the garbage of what came before it (`collected`).
        launchOptions: { args: ["--js-flags=--expose-gc"] },
      },
    },
  ],
});
