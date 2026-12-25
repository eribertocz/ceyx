// What the tests of the offer of what another person changed share (NAV-21.17): the application open
// at the folder Sales, and another person who adds a dashboard to it and renames another.
import type { Locator, Page } from "@playwright/test";

import { expect } from "../../base_components/gallery";

export { expect, test } from "../../base_components/gallery";

/** The folder that is open. */
const FOLDER = "f_sales";

/** How many folders and dashboards it holds. */
const CONTENTS = 5;

/** Opens Sales, `width` CSS px wide, as a list or as cards, once its contents are drawn. */
export async function openSales(page: Page, width: number): Promise<void> {
  await page.setViewportSize({ width, height: 900 });
  const asked = new URLSearchParams({ fixture: "application", at: `/folders/${FOLDER}` });
  await page.goto(`/?${asked.toString()}`);
  // Its folders come first, its dashboards after them, and the heading takes the focus once all are
  // read: a test that began before would take that focus for one the offer gave.
  await expect(page.locator("[data-key]")).toHaveCount(CONTENTS);
  await expect(page.getByRole("heading", { level: 1 })).toBeFocused();
}

/** Another person changes the folder; the offer, once it is there. */
export async function offered(page: Page): Promise<Locator> {
  await page.evaluate((folder) => {
    dispatchEvent(new CustomEvent("another-person", { detail: folder }));
  }, FOLDER);
  const offer = page.locator("[data-component='offer']");
  await expect(offer).toBeVisible();
  return offer;
}
