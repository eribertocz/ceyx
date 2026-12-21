// The image of the reload offer (TST-2.5 kind 9, ADM-8.13): the warning and its "Reload" at 390
// and 1440 pixels wide, in each appearance and language, compared pixel for pixel with the
// approved image.
import { expect, languageOf, openOffer, test } from "./reload";

for (const width of [390, 1440]) {
  test(`adm_11_2_adm_8_13_the_reload_offer_looks_as_approved_at_${width}`, async ({
    page,
    locale,
  }) => {
    await page.setViewportSize({ width, height: 768 });
    await openOffer(page, languageOf(locale));
    await expect(page.locator("[data-component='reload']")).toHaveScreenshot(`offer-${width}.png`);
  });
}
