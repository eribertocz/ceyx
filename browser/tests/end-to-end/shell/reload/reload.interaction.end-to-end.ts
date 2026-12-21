// The reload offer in a real browser (ADM-11.2; administration-upgrade test case 2): an answer
// with another `Ceyx-Version` shows the warning "A new version of Ceyx is available…" once;
// "Reload" loads the same address again; the page never reloads by itself.
import { PLACE, expect, languageOf, openOffer, test } from "./reload";

test("adm_11_2_case_2_the_offer_is_shown_once_and_reload_opens_the_same_address", async ({
  page,
  locale,
  t,
}) => {
  const loads: string[] = [];
  page.on("load", () => {
    if (page.url() !== "about:blank") {
      loads.push(page.url());
    }
  });
  await openOffer(page, languageOf(locale));
  const offer = page.locator("[data-component='reload']");
  await expect(offer.getByText(t("reload.offer"))).toBeVisible();
  await expect(offer).toHaveCount(1);
  expect(loads).toHaveLength(1);
  await offer.getByRole("button", { name: t("reload.action") }).click();
  await page.waitForEvent("load");
  expect(new URL(page.url()).pathname + new URL(page.url()).search).toBe(PLACE);
});

test("adm_11_2_closing_the_offer_keeps_it_closed", async ({ page, locale, t }) => {
  await openOffer(page, languageOf(locale));
  const offer = page.locator("[data-component='reload']");
  await offer.getByRole("button", { name: t("common.close") }).click();
  await expect(offer).toHaveCount(0);
});
