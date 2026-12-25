// The frame with the line of a server that is read-only as the reference images show it (TST-2.5
// kind 9, REL-6.3): at 390, 834 and 1 440 px, alone and under the notice of development.
import { quiet, settled } from "../../base_components/gallery";
import { expect, openReadOnly, test } from "./read_only";

for (const width of [390, 834, 1440]) {
  for (const [name, development] of [
    ["alone", false],
    ["under_development", true],
  ] as const) {
    test(`rel_6_3_the_line_${name}_at_${width}_px_looks_as_approved`, async ({ page }) => {
      await openReadOnly(page, width, { development });
      await expect(page.getByRole("article").first()).toBeVisible();
      await page.evaluate(() => document.fonts.ready);
      await quiet(page);
      await settled(page);
      await expect(page).toHaveScreenshot(`read-only-${name.replace("_", "-")}-${width}.png`);
    });
  }
}
