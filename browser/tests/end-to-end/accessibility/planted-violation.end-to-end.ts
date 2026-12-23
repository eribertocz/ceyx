// TST-1.8: the check `accessibility` refuses a planted violation. The button of the test page
// loses its name, and the automatic checker, which finds nothing on the page as it is, names it.
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

/** The rules of WCAG 2.2 at level AA that the automatic checker finds broken on `page`. */
async function brokenRules(page: Page): Promise<string[]> {
  const tags = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"];
  const results = await new AxeBuilder({ page }).withTags(tags).analyze();
  return results.violations.map((violation) => violation.id);
}

test("tst_1_8_tst_2_5_accessibility_refuses_a_button_without_a_name", async ({ page }) => {
  await page.goto("/");
  const button = page.getByRole("button", { name: "counter" });
  await expect(button).toBeVisible();
  expect(await brokenRules(page)).toEqual([]);
  await button.evaluate((native) => {
    native.textContent = "";
  });
  expect(await brokenRules(page)).toEqual(["button-name"]);
});
