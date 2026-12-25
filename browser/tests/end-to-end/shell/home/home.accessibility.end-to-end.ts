// Home of 0.3.0 and the bars of 0.3.0 with the automatic checker and its WCAG 2.2 AA rule set
// (TST-2.5 kind 11): Favorites and the results of a search, at 1 440 px and at 390 px, the left bar
// collapsed and More open, with one `h1` and no violation (NAV-6.6, NAV-17.1).
import AxeBuilder from "@axe-core/playwright";
import type { Page } from "@playwright/test";

import { settled } from "../../base_components/gallery";
import { WIDTHS, expect, openScene, test } from "../../administration/screens";

/** The rule set of WCAG 2.2 at level AA, as the tags of the automatic checker. */
const wcagLevelAa = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"];

/** The violations the checker finds on `page`. */
async function violationsOf(page: Page) {
  await settled(page);
  const results = await new AxeBuilder({ page }).withTags(wcagLevelAa).analyze();
  return results.violations.map((violation) => ({
    rule: violation.id,
    elements: violation.nodes.map((node) => node.target.join(" ")),
  }));
}

for (const scene of ["home", "search"] as const) {
  for (const width of WIDTHS) {
    test(`nav_17_1_the_scene_${scene}_at_${String(width)}_px_passes_the_checker`, async ({
      page,
    }) => {
      await openScene(page, scene, width);
      await expect(
        page.getByRole("main").getByRole("link", { name: "Margin by store" }),
      ).toBeVisible();
      await expect(page.getByRole("heading", { level: 1 })).toHaveCount(1);
      expect(await violationsOf(page)).toEqual([]);
    });
  }
}

test("nav_16_2_the_collapsed_bar_and_more_pass_the_checker", async ({ page, t }) => {
  await openScene(page, "home", 1440);
  await page.getByRole("button", { name: t("frame.bar.collapse") }).click();
  expect(await violationsOf(page)).toEqual([]);
  await page.setViewportSize({ width: 390, height: 900 });
  await page.getByRole("button", { name: t("frame.more") }).click();
  await expect(page.getByRole("menu")).toBeVisible();
  expect(await violationsOf(page)).toEqual([]);
});
