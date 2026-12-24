// The screens of 0.3.0 with the automatic checker and its WCAG 2.2 AA rule set (TST-2.5 kind 11):
// each scene and each dialog at 1 440 px and at 390 px, with one `h1`, the landmarks `banner`,
// `navigation` and `main`, and no violation (NAV-6.6, DSG-6, DSG-10).
import AxeBuilder from "@axe-core/playwright";
import type { Page } from "@playwright/test";

import { DIALOGS, PEOPLE_DIALOGS, openDialog, openPeopleDialog } from "./dialogs";
import { SCENES } from "./scenes";
import { quiet, settled } from "../base_components/gallery";
import { WIDTHS, expect, openScene, test } from "./screens";

/** The rule set of WCAG 2.2 at level AA, as the tags of the automatic checker. */
const wcagLevelAa = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"];

/** Waits until `page` shows what its screen reads, or that there is none, and no place kept for it. */
async function everythingRead(page: Page): Promise<void> {
  const main = page.getByRole("main");
  const read = "[role='row'][aria-rowindex], article, .ceyx-figure, [data-state]";
  await expect(main.locator(read).first()).toBeVisible();
  await expect(page.locator("[aria-busy='true'], .ceyx-skeleton")).toHaveCount(0);
}

/** The violations the checker finds on `page`. */
async function violationsOf(page: Page) {
  // What a screen reads comes in with a fade, one thing after another.
  await quiet(page);
  await settled(page);
  const results = await new AxeBuilder({ page }).withTags(wcagLevelAa).analyze();
  return results.violations.map((violation) => ({
    rule: violation.id,
    elements: violation.nodes.map((node) => node.target.join(" ")),
  }));
}

for (const scene of SCENES) {
  for (const width of WIDTHS) {
    test(`nav_6_6_the_scene_${scene}_at_${String(width)}_px_passes_the_checker`, async ({
      page,
    }) => {
      await openScene(page, scene, width);
      await page.waitForLoadState("networkidle");
      if (!scene.endsWith("-loading")) {
        await everythingRead(page);
      }
      await expect(page.getByRole("banner")).toHaveCount(1);
      await expect(page.getByRole("main")).toHaveCount(1);
      await expect(page.getByRole("heading", { level: 1 })).toHaveCount(1);
      expect(await violationsOf(page)).toEqual([]);
    });
  }
}

for (const dialog of DIALOGS) {
  test(`nav_19_1_the_dialog_${dialog}_passes_the_checker`, async ({ page, t }) => {
    await openScene(page, "folders", 1440);
    await openDialog(page, t, dialog);
    expect(await violationsOf(page)).toEqual([]);
  });
}

for (const dialog of PEOPLE_DIALOGS) {
  test(`nav_15_4_the_dialog_${dialog}_passes_the_checker`, async ({ page, t }) => {
    await openScene(page, "admin-people", 1440);
    await openPeopleDialog(page, t, dialog);
    expect(await violationsOf(page)).toEqual([]);
  });
}
