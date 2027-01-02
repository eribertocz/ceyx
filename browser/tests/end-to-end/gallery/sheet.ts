// What the tests of the gallery share (UXQ-3.1): opening a part of the sheets, drawn with the page
// without its controls, in the theme and the language of the project.
import type { Locator, Page } from "@playwright/test";

import { settled } from "../base_components/gallery";
import { expect } from "../base_components/gallery";
import { builtAddress } from "../server";

/** The address of the gallery on the server of the test page. */
const GALLERY = builtAddress("index.html", import.meta.url);

/** The parts of the sheet of the KPI card, by their names. */
export const SECTIONS = [
  "sizes",
  "state_first_load",
  "state_updating",
  "state_ready",
  "state_no_results",
  "state_waiting_for_filter",
  "state_partial",
  "state_not_current",
  "state_error",
  "options",
  "comparisons",
  "grids",
  "hard_data",
] as const;

/** Opens the part `section` of the gallery, once its panels are drawn and still. */
export async function openSection(page: Page, section: string, asked = ""): Promise<Locator> {
  await page.goto(`${GALLERY}?plain&section=${section}${asked}`);
  const part = page.locator(`[data-section="${section}"]`);
  await expect(part.locator("[data-panel-state]").first()).toBeVisible();
  await page.evaluate(async () => {
    await document.fonts.ready;
  });
  await settled(page);
  return part;
}

/** The panel `name` of `part`. */
export function panelOf(part: Locator, name: string): Locator {
  return part.locator(`[data-panel="${name}"] [data-panel-state]`);
}
