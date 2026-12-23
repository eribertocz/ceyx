// The live region of a screen with the automatic checker and its WCAG 2.2 AA rule set (TST-2.5
// kind 11): one polite live region, no alert, with the notice of a lost connection and an error
// said in it (NAV-6.9, ERR-5.4, ERR-5.6).
import AxeBuilder from "@axe-core/playwright";

import { settled } from "../../base_components/gallery";
import { expect, openHarness, test } from "./announce";

/** The rule set of WCAG 2.2 at level AA, as the tags of the automatic checker. */
const wcagLevelAa = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"];

test("nav_6_9_the_live_region_with_a_notice_and_an_error_passes_the_checker", async ({
  page,
  context,
  t,
}) => {
  await openHarness(page);
  await context.setOffline(true);
  await page.locator('[data-action="fail"]').click();
  await expect(page.getByText(t("connection.lost"))).toHaveCount(1);
  await expect(page.locator('[aria-live="polite"]')).toHaveCount(1);
  await expect(page.getByRole("alert")).toHaveCount(0);
  await settled(page);
  const results = await new AxeBuilder({ page }).withTags(wcagLevelAa).analyze();
  expect(
    results.violations.map((violation) => [
      violation.id,
      violation.nodes.map((node) => node.target.join(" ")),
    ]),
  ).toEqual([]);
  await context.setOffline(false);
});
