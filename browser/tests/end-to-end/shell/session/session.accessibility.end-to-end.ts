// The session warning with the automatic checker and its WCAG 2.2 AA rule set (TST-2.5 kind 11):
// an alert dialog, named by the time left, over the frame (SGN-4.7, NAV-1.6).
import AxeBuilder from "@axe-core/playwright";

import { settled } from "../../base_components/gallery";
import { expect, languageOf, openWarning, test } from "./session";

/** The rule set of WCAG 2.2 at level AA, as the tags of the automatic checker. */
const wcagLevelAa = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"];

test("sgn_4_7_the_session_warning_passes_the_checker", async ({ page, locale }) => {
  await openWarning(page, languageOf(locale), 120, "idle");
  await settled(page);
  const results = await new AxeBuilder({ page }).withTags(wcagLevelAa).analyze();
  expect(
    results.violations.map((violation) => [
      violation.id,
      violation.nodes.map((node) => node.target.join(" ")),
    ]),
  ).toEqual([]);
});
