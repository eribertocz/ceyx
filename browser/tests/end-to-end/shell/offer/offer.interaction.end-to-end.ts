// The offer of what another person changed, in a real browser (TST-2.5 kind 10, NAV-21.17; the finished
// screens, test cases 16, 17 and 21): one layer over the bottom bar of a phone, with controls of 44 px,
// that takes no focus and moves nothing; with less motion only its opacity changes.
import type { Locator } from "@playwright/test";

import { expect, offered, openSales, test } from "./offer";

/** The least side of a control on a phone, in CSS px (NAV-21.17, 5). */
const CONTROL = 44;

/** Whether `line`, which never goes on in a second one, holds more than it shows. */
function isCut(line: Locator): Promise<boolean> {
  return line.evaluate((element) => element.scrollWidth > element.clientWidth);
}

test("nav_21_17_test_case_21_on_a_phone_it_is_one_line_over_the_bottom_bar", async ({ page }) => {
  await openSales(page, 390);
  const rows = page.locator("[data-key]");
  const before = await rows.evaluateAll((all) => all.map((row) => row.getBoundingClientRect().top));
  const focused = await page.evaluateHandle(() => document.activeElement);
  const offer = await offered(page);
  await page.waitForFunction(() => document.getAnimations().length === 0);
  expect(await focused.evaluate((element) => element === document.activeElement)).toBe(true);
  expect(
    await rows.evaluateAll((all) => all.map((row) => row.getBoundingClientRect().top)),
  ).toEqual(before);
  const [count, names] = [offer.locator("p").first(), offer.locator("p").nth(1)];
  await expect(names).toContainText("Budget review bis");
  // Each has one line: the count is whole, and the names are cut with an ellipsis.
  expect(await isCut(count)).toBe(false);
  expect(await isCut(names)).toBe(true);
  const bar = await page.locator("nav [data-place='bottom']").first().boundingBox();
  const box = await offer.boundingBox();
  expect((box?.y ?? Infinity) + (box?.height ?? 0)).toBeLessThanOrEqual(bar?.y ?? 0);
  for (const control of await offer.getByRole("button").all()) {
    const size = await control.boundingBox();
    expect(Math.min(size?.width ?? 0, size?.height ?? 0)).toBeGreaterThanOrEqual(CONTROL);
  }
});

test("nav_21_17_test_case_21_with_less_motion_only_its_opacity_changes", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.addInitScript(() => {
    const animate = Element.prototype.animate;
    const moved: string[] = [];
    Object.assign(globalThis, { moved });
    Element.prototype.animate = function (frames, options) {
      if (this.matches("[data-component='offer']") && Array.isArray(frames)) {
        moved.push(...frames.flatMap((frame) => Object.keys(frame)));
      }
      return animate.call(this, frames, options);
    };
  });
  await openSales(page, 390);
  await offered(page);
  const moved = await page.evaluate(() => Reflect.get(globalThis, "moved") as string[]);
  expect(new Set(moved)).toEqual(new Set(["opacity"]));
});

test("nav_21_17_test_case_17_what_it_shows_has_the_focus_and_the_scroll_stays", async ({
  page,
  t,
}) => {
  await openSales(page, 1440);
  const offer = await offered(page);
  const scrolled = await page.evaluate(() => scrollY);
  await offer.getByRole("button", { name: t("folders.changed.show") }).click();
  await expect(offer).toHaveCount(0);
  const added = page.locator("[data-tinted].ceyx-tints").first();
  await expect(added).toContainText(t("folders.changed.added"));
  await expect(added.locator("[data-item]")).toBeFocused();
  expect(await page.evaluate(() => scrollY)).toBe(scrolled);
});
