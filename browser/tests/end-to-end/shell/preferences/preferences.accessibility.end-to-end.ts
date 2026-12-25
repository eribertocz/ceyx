// The Preferences screen with the automatic checker and its WCAG 2.2 AA rule set (TST-2.5 kind
// 11): one `h1`, no skipped level, and the landmarks `banner`, `navigation` and `main` (NAV-6.6,
// navigation test case 35), at 1 440 px with the index and at 390 px without it.
import AxeBuilder from "@axe-core/playwright";

import { settled } from "../../base_components/gallery";
import { expect, openPreferences, test } from "./preferences";

/** The rule set of WCAG 2.2 at level AA, as the tags of the automatic checker. */
const wcagLevelAa = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"];

for (const width of [1440, 390]) {
  test(`nav_6_6_preferences_at_${width}_px_has_its_landmarks_one_h1_and_passes_the_checker`, async ({
    page,
    t,
  }) => {
    await page.setViewportSize({ width, height: 900 });
    await openPreferences(page);
    await expect(page.getByRole("button", { name: t("preferences.sessions.end") })).toHaveCount(2);
    await expect(page.getByRole("banner")).toHaveCount(1);
    await expect(page.getByRole("main")).toHaveCount(1);
    await expect(page.getByRole("navigation", { name: t("frame.bar.label") })).toHaveCount(1);
    await expect(page.getByRole("heading", { level: 1 })).toHaveText([t("screen.preferences")]);
    await expect(page.getByRole("heading", { level: 2 })).toHaveText([
      t("preferences.section.language"),
      t("preferences.section.appearance"),
      t("preferences.sessions"),
    ]);
    await settled(page);
    const results = await new AxeBuilder({ page }).withTags(wcagLevelAa).analyze();
    expect(
      results.violations.map((violation) => ({
        rule: violation.id,
        elements: violation.nodes.map((node) => node.target.join(" ")),
      })),
    ).toEqual([]);
  });
}
