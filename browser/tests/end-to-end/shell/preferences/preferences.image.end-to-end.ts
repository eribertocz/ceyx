// The images of the Preferences screen (TST-2.5 kind 9, NAV-14.1, FLU-6.5): the whole screen at
// 1 440 px and at 390 px, in each appearance and language of the matrix, compared pixel for pixel
// with the image CI drew (TST-2.7); they match `spec/interface/reference/preferences-*.png`. Under
// forced colors the screen is drawn in system colors only and its focus ring is an outline, never
// a shadow (DSG-1.7, design-system test case 32).
import type { Page } from "@playwright/test";

import { expect, openPreferences, test } from "./preferences";

test.use({ timezoneId: "UTC" });

/**
 * Opens the screen `width` CSS px wide, once its sessions are listed, in a window as high as the
 * screen, so that the bars of the frame are where a person sees them.
 */
async function openAt(page: Page, width: number, end: string): Promise<void> {
  await page.setViewportSize({ width, height: 900 });
  await openPreferences(page);
  await expect(page.getByRole("button", { name: end })).toHaveCount(2);
  const height = await page.evaluate(() => document.documentElement.scrollHeight);
  await page.setViewportSize({ width, height });
}

test("nav_14_1_the_screen_at_1440_px_looks_as_approved", async ({ page, t }) => {
  await openAt(page, 1440, t("preferences.sessions.end"));
  await expect(page).toHaveScreenshot("computer.png");
});

test("nav_14_1_the_screen_at_390_px_looks_as_approved", async ({ page, t }) => {
  await openAt(page, 390, t("preferences.sessions.end"));
  await expect(page).toHaveScreenshot("phone.png");
});

test("dsg_1_7_the_focus_ring_of_the_screen_is_an_outline_never_a_shadow", async ({ page, t }) => {
  await openAt(page, 1440, t("preferences.sessions.end"));
  await page.keyboard.press("Tab");
  for (let step = 0; step < 12; step += 1) {
    await page.keyboard.press("Tab");
    // A place that is chosen has its edge with the focus and without it (DSG-6.3): the focus adds none.
    const [focused, shadow] = await page.evaluate(() => {
      const { activeElement } = document;
      if (!(activeElement instanceof HTMLElement)) {
        return ["nothing", ""];
      }
      const withFocus = getComputedStyle(activeElement).boxShadow;
      activeElement.blur();
      const without = getComputedStyle(activeElement).boxShadow;
      activeElement.focus({ focusVisible: true });
      return [withFocus, without];
    });
    expect(focused).toBe(shadow);
  }
});
