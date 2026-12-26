// The focus (DSG-5.5, DSG-5.7, DSG-5.8): its ring on every focusable element, never fully covered
// by a sticky or fixed area (design system test case 33), and where it goes after a removal.
import type { Locator } from "@playwright/test";

import { expect, openFixture, test } from "./gallery";

/** The outline of `element` as drawn, and the value of the token `focus` it should use. */
async function ringOf(element: Locator) {
  return element.evaluate((node) => {
    const style = getComputedStyle(node);
    const probe = document.createElement("span");
    probe.style.color = "var(--color-focus)";
    document.body.append(probe);
    const focus = getComputedStyle(probe).color;
    probe.remove();
    return {
      style: style.outlineStyle,
      width: style.outlineWidth,
      offset: style.outlineOffset,
      color: style.outlineColor,
      focus,
    };
  });
}

test.describe("the focus ring (DSG-5.5)", () => {
  test("dsg_5_5_every_focusable_control_has_a_2_px_ring_2_px_away_in_focus", async ({
    page,
    t,
  }) => {
    await openFixture(page, "gallery");
    await page.getByRole("button", { name: t("common.continue") }).focus();
    const seen: string[] = [];
    for (let press = 0; press < 9; press += 1) {
      const input = page.locator("[data-part='item']:has(input:focus)");
      const focused = (await input.count()) > 0 ? input : page.locator(":focus");
      const ring = await ringOf(focused);
      const name = await focused.evaluate(
        (node) => node.getAttribute("aria-label") ?? node.textContent ?? "",
      );
      seen.push(name.trim());
      expect(ring.style, name).toBe("solid");
      expect(ring.width, name).toBe("2px");
      expect(ring.offset, name).toBe("2px");
      expect(ring.color, name).toBe(ring.focus);
      await page.keyboard.press("Tab");
    }
    expect(seen.length).toBe(9);
  });

  test("dsg_5_5_the_focus_ring_is_drawn_on_an_option_of_an_open_menu", async ({ page, t }) => {
    await openFixture(page, "gallery");
    await page.getByRole("button", { name: t("frame.more") }).focus();
    await page.keyboard.press("ArrowDown");
    // The menu is shown first, and takes the focus of the keys then.
    await expect(page.getByRole("menu")).toBeFocused();
    const item = page.getByRole("menuitem", { name: t("frame.menu.help") });
    const ring = await ringOf(item);
    expect([ring.style, ring.width, ring.offset, ring.color]).toEqual([
      "solid",
      "2px",
      "2px",
      ring.focus,
    ]);
    const option = await item.boundingBox();
    const menu = await page.getByRole("menu").boundingBox();
    // The ring, 2 px away and 2 px wide, fits inside the menu.
    expect(option !== null && menu !== null && option.x - 4 >= menu.x).toBe(true);
    expect(option !== null && menu !== null && option.y - 4 >= menu.y).toBe(true);
  });
});

test.describe("the focus is never covered (DSG-5.7)", () => {
  test.use({ viewport: { width: 390, height: 640 } });

  test("dsg_5_7_a_focused_control_is_scrolled_clear_of_the_bottom_bar_and_the_header", async ({
    page,
  }) => {
    await openFixture(page, "covered");
    const header = page.locator("[data-covers='top']");
    const bar = page.locator("[data-covers='bottom']");
    const controls = page.locator(".controls button");
    const count = await controls.count();
    await controls.first().focus();
    for (let index = 1; index < count; index += 1) {
      await page.keyboard.press("Tab");
      await expect(controls.nth(index)).toBeFocused();
      const control = await controls.nth(index).boundingBox();
      const barBox = await bar.boundingBox();
      expect(
        control === null || barBox === null ? Infinity : control.y + control.height,
        `${index}`,
      ).toBeLessThanOrEqual(barBox?.y ?? 0);
    }
    for (let index = count - 2; index >= 0; index -= 1) {
      await page.keyboard.press("Shift+Tab");
      await expect(controls.nth(index)).toBeFocused();
      const control = await controls.nth(index).boundingBox();
      const headerBox = await header.boundingBox();
      expect(control?.y ?? 0, `${index}`).toBeGreaterThanOrEqual(
        headerBox === null ? Infinity : headerBox.y + headerBox.height,
      );
    }
  });
});

test.describe("the focus after a removal (DSG-5.8)", () => {
  test("dsg_5_8_removing_the_focused_item_moves_the_focus_next_then_previous_then_heading", async ({
    page,
    t,
  }) => {
    await openFixture(page, "removal");
    const item = (id: number) =>
      page.getByRole("button", { name: t("common.request_id", { id: String(id) }) });
    await item(1).focus();
    await page.keyboard.press("Enter");
    await expect(item(2)).toBeFocused();
    await page.keyboard.press("Enter");
    await expect(item(0)).toBeFocused();
    await page.keyboard.press("Enter");
    await expect(page.getByRole("heading", { name: t("screen.home") })).toBeFocused();
  });
});
