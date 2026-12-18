// What the tests of the live region share: opening the screen made for them on the test page.
// The page loads `harness.ts` from the source folder, through the address Vite gives a file
// outside the root of the page (`/@fs/<path>`).
import type { Page } from "@playwright/test";
import { fileURLToPath } from "node:url";

import { expect } from "../../base_components/gallery";

export { expect, test } from "../../base_components/gallery";

/** The address of `harness.ts` on the server of the test page. */
const HARNESS = `/@fs${fileURLToPath(new URL("harness.ts", import.meta.url))}`;

/** The module `harness.ts`, as the page loads it. */
interface HarnessModule {
  /** Draws the screen of the live region. */
  readonly mountHarness: () => void;
}

/** Open the screen of the live region, once it is drawn. */
export async function openHarness(page: Page): Promise<void> {
  await page.goto("/");
  await page.evaluate(async (address) => {
    const harness = (await import(/* @vite-ignore */ address)) as HarnessModule;
    harness.mountHarness();
  }, HARNESS);
  await expect(page.getByRole("main")).toBeVisible();
}
