// The base components of 0.3.0 and their states, with the automatic checker and its WCAG 2.2 AA
// rule set (TST-2.5 kind 11), at a wide and a narrow width: every component has its role and its
// accessible name (DSG-10.2, DSG-10.3), and nothing is found.
import AxeBuilder from "@axe-core/playwright";
import type { Page } from "@playwright/test";

import { expect, openFixture, settled, test } from "./gallery";

/** The rule set of WCAG 2.2 at level AA, as the tags of the automatic checker. */
const wcagLevelAa = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"];

/** What the automatic checker finds on the page, each as its rule and the elements it names. */
async function violations(page: Page) {
  await settled(page);
  const results = await new AxeBuilder({ page }).withTags(wcagLevelAa).analyze();
  return results.violations.map((violation) => ({
    rule: violation.id,
    elements: violation.nodes.map((node) => node.target.join(" ")),
  }));
}

for (const width of [1440, 390]) {
  test(`dsg_10_3_the_components_of_0_3_0_pass_the_automatic_checker_at_${String(width)}_px`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: 900 });
    await openFixture(page, "gallery-0-3-0");
    expect(await violations(page)).toEqual([]);
  });
}

test("dsg_10_3_every_component_of_0_3_0_has_its_role_and_its_name", async ({ page, t }) => {
  await openFixture(page, "gallery-0-3-0");
  await expect(page.getByRole("checkbox", { name: t("preferences.high_contrast") })).toBeVisible();
  await expect(page.getByRole("radiogroup", { name: t("preferences.theme") })).toBeVisible();
  await expect(page.getByRole("textbox", { name: t("preferences.language") })).toBeVisible();
  await expect(
    page.getByRole("search").getByRole("searchbox", { name: t("frame.more") }),
  ).toBeVisible();
  await expect(page.getByRole("tree", { name: t("frame.bar.label") })).toBeVisible();
  await expect(page.getByRole("table", { name: t("frame.more") })).toHaveAttribute(
    "aria-rowcount",
    "100000",
  );
  await expect(page.getByRole("article", { name: "Sales" })).toBeVisible();
  await expect(page.getByRole("navigation", { name: t("component.breadcrumb") })).toBeVisible();
  await expect(
    page.getByRole("button", { name: t("component.load_more", { count: "50" }) }),
  ).toBeVisible();
  await expect(page.getByRole("group", { name: t("preferences.language") })).toBeVisible();
});

test("dsg_10_7_the_icons_of_0_3_0_are_drawn_and_never_read", async ({ page }) => {
  await openFixture(page, "gallery-0-3-0");
  const icons = page.locator("[data-icon]");
  for (const name of ["folder", "chevron-right", "search", "x", "check"]) {
    const icon = page.locator(`[data-icon='${name}']`).first();
    await expect(icon).toHaveAttribute("aria-hidden", "true");
    const mask = await icon.evaluate((element) => getComputedStyle(element).maskImage);
    expect([name, mask]).not.toEqual([name, "none"]);
    expect(mask).not.toContain("undefined");
  }
  expect(await icons.count()).toBeGreaterThan(0);
});
