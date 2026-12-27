// What the tests of the live region share: opening the screen made for them on the test page.
// The page loads `harness.ts`, which is built with it.
import type { Page } from "@playwright/test";

import { expect } from "../../base_components/gallery";
import { builtAddress } from "../../server";

export { expect, test } from "../../base_components/gallery";

/** The address of `harness.ts` on the server of the test page. */
const HARNESS = builtAddress("harness.ts", import.meta.url);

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
