// The reload offer with the automatic checker and its WCAG 2.2 AA rule set (TST-2.5 kind 11):
// a warning notice and its button over the frame (ADM-11.2, DSG-10.3).
import AxeBuilder from "@axe-core/playwright";

import { settled } from "../../base_components/gallery";
import { expect, languageOf, openOffer, test } from "./reload";

/** The rule set of WCAG 2.2 at level AA, as the tags of the automatic checker. */
const wcagLevelAa = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"];

test("adm_11_2_the_reload_offer_passes_the_checker", async ({ page, locale }) => {
  await openOffer(page, languageOf(locale));
  await settled(page);
  const results = await new AxeBuilder({ page }).withTags(wcagLevelAa).analyze();
  expect(
    results.violations.map((violation) => [
      violation.id,
      violation.nodes.map((node) => node.target.join(" ")),
    ]),
  ).toEqual([]);
});
