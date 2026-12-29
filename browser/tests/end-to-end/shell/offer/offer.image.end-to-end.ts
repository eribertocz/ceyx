// The images of the offer of what another person changed and of what it shows (TST-2.5 kind 9,
// NAV-21.17, FLU-6.4), at 390 px and at 1 440 px, in each appearance and language of the matrix.
import { WIDTHS } from "../../administration/screens";
import { expect, offered, openSales, test } from "./offer";

test.use({ timezoneId: "UTC" });

for (const width of WIDTHS) {
  test(`nav_21_17_the_offer_at_${String(width)}_px_looks_as_approved`, async ({ page, t }) => {
    await openSales(page, width);
    const offer = await offered(page);
    await page.mouse.move(0, 0);
    await expect.soft(page).toHaveScreenshot(`offer-${String(width)}.png`);
    await offer.getByRole("button", { name: t("folders.changed.show") }).click();
    await expect(page.locator("[data-tinted].ceyx-tints")).toHaveCount(2);
    await page.mouse.move(0, 0);
    await expect.soft(page).toHaveScreenshot(`offer-shown-${String(width)}.png`);
  });
}
