// TST-2.5 kind 11: the automatic checker with its WCAG 2.2 AA rule set finds nothing, and every
// control has the role and the name a screen reader reads, in the order of the page.
import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";

/** The rule set of WCAG 2.2 at level AA, as the tags of the automatic checker. */
const wcagLevelAa = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"];

test("tst_2_5_accessibility_the_automatic_checker_finds_nothing", async ({ page }) => {
  await page.goto("/");
  await expect(page.getByRole("button", { name: "counter" })).toBeVisible();
  const results = await new AxeBuilder({ page }).withTags(wcagLevelAa).analyze();
  expect(results.violations).toEqual([]);
});

test("tst_2_5_accessibility_roles_and_names_in_reading_order", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("body")).toMatchAriaSnapshot(`
    - main:
      - button "counter"
      - status: "0"
  `);
});
