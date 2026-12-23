// TST-1.8: the check `image` refuses a planted violation. One pixel of an approved screen is drawn
// in another color, and the comparison of TST-2.1, which passes on the screen as approved, fails.
import { expect, fitHeight, test } from "../administration/screens";

const WIDTH = 390;
const REFERENCE = `not-found-${String(WIDTH)}.png`;

test.use({ timezoneId: "UTC" });

test("tst_1_8_tst_2_1_image_refuses_a_screen_with_one_pixel_changed", async ({ page, t }) => {
  await page.setViewportSize({ width: WIDTH, height: 900 });
  await page.goto("/?fixture=application&at=%2Fadmin&person=reader");
  const title = page.getByRole("main").getByText(t("notice.not_found.title"), { exact: true });
  await expect(title.last()).toBeVisible();
  await page.waitForLoadState("networkidle");
  await fitHeight(page, WIDTH);
  await expect(page).toHaveScreenshot(REFERENCE, { fullPage: true });
  await page.evaluate(() => {
    const pixel = document.createElement("div");
    pixel.style.cssText =
      "position:fixed;inset:0 auto auto 0;inline-size:1px;block-size:1px;z-index:9999;" +
      "forced-color-adjust:none;background:rgb(255 0 255)";
    document.body.append(pixel);
  });
  await expect(expect(page).toHaveScreenshot(REFERENCE, { fullPage: true })).rejects.toThrow(
    /1 pixels .*are different/,
  );
});
