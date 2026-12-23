// The frame with the line of a server that is read-only, with the automatic checker and its WCAG
// 2.2 AA rule set (TST-2.5 kind 11, REL-6.3).
import AxeBuilder from "@axe-core/playwright";

import { settled } from "../../base_components/gallery";
import { expect, openReadOnly, test } from "./read_only";

/** The rule set of WCAG 2.2 at level AA, as the tags of the automatic checker. */
const wcagLevelAa = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"];

for (const width of [390, 1440]) {
  test(`rel_6_3_the_line_at_${width}_px_passes_the_checker`, async ({ page }) => {
    await openReadOnly(page, width, { development: true });
    await settled(page);
    const results = await new AxeBuilder({ page }).withTags(wcagLevelAa).analyze();
    expect(results.violations.map((violation) => violation.id)).toEqual([]);
  });
}
