// The states of the components as DSG-6.3 draws them, empty never drawn like error (DSG-6.4), the
// tooltip by pointer and by focus (DSG-6.1, design system test case 26), and the sizes of
// DSG-10.4 (components test case 6).
import type { Locator, Page } from "@playwright/test";

import { TOUCH_DURATION } from "../../../src/base_components/timing";
import { expect, openFixture, test } from "./gallery";

/** The moment the clock of the page starts from, before it stands still. */
const CLOCK_START = new Date("2026-12-14T09:00:00Z");

/**
 * The moment the clock of the page stands at while a press is read: an hour after it starts, so
 * that it is still ahead of the clock however long the step between the two takes.
 */
const PRESS_MOMENT = new Date("2026-12-14T10:00:00Z");

/** The computed value of the custom property `name` on the root, as a color or a length. */
async function tokenColor(page: Page, name: string): Promise<string> {
  return page.evaluate((property) => {
    const probe = document.createElement("span");
    probe.style.color = `var(${property})`;
    document.body.append(probe);
    const color = getComputedStyle(probe).color;
    probe.remove();
    return color;
  }, name);
}

/** The computed style `property` of `element`. */
async function styleOf(element: Locator, property: string): Promise<string> {
  return element.evaluate((node, name) => getComputedStyle(node).getPropertyValue(name), property);
}

test.describe("the states every component has (DSG-6.3)", () => {
  // The colors of DSG-6.3 are those of the four themes; forced colors draws system colors.
  test.use({ forcedColors: "none" });

  test("dsg_6_3_hover_draws_surface_sunken_behind_a_control", async ({ page, t }) => {
    await openFixture(page, "gallery");
    const button = page.getByRole("button", { name: t("common.continue") });
    await button.hover();
    expect(await styleOf(button, "background-color")).toBe(
      await tokenColor(page, "--color-surface-sunken"),
    );
  });

  test("dsg_6_3_a_press_draws_selection_behind_it", async ({ page, t }) => {
    // The state Pressed ends by a timer of `duration.touch`: the clock of the page stands still
    // until its look is read, so that a slow run cannot end it between the steps (TST-1.3).
    await page.clock.install({ time: CLOCK_START });
    await page.clock.pauseAt(PRESS_MOMENT);
    await openFixture(page, "gallery");
    const button = page.getByRole("button", { name: t("common.continue") });
    await button.click();
    await expect(button).toHaveAttribute("data-pressed", "");
    expect(await styleOf(button, "background-color")).toBe(
      await tokenColor(page, "--color-selection"),
    );
    await page.clock.runFor(TOUCH_DURATION);
    await expect(button).not.toHaveAttribute("data-pressed", "");
  });

  test("dsg_6_3_disabled_is_text_muted_with_aria_disabled_and_loading_is_a_busy_skeleton", async ({
    page,
    t,
  }) => {
    await openFixture(page, "gallery");
    const disabled = page.getByRole("button", { name: t("common.details") });
    await expect(disabled).toHaveAttribute("aria-disabled", "true");
    await expect(disabled).toBeDisabled();
    expect(await styleOf(disabled, "color")).toBe(await tokenColor(page, "--color-text-muted"));
    const loading = page.getByRole("button", { name: t("common.retry") }).first();
    await expect(loading).toHaveAttribute("aria-busy", "true");
    expect(await styleOf(loading, "background-color")).toBe(
      await tokenColor(page, "--color-skeleton"),
    );
  });

  test("dsg_6_3_the_selected_segment_has_selection_behind_it_and_a_check_mark", async ({
    page,
  }) => {
    await openFixture(page, "gallery");
    const chosen = page.locator(
      "[data-component='segmented-control'] [data-part='item'][data-state='checked']",
    );
    await expect(chosen).toHaveCount(1);
    await expect(chosen.locator("[data-icon='check']")).toHaveCount(1);
    // What is behind it is a mark of its own, which slides from one segment to the next (UXQ-5.1).
    const behind = chosen.locator(".chosen");
    expect(await styleOf(behind, "background-color")).toBe(
      await tokenColor(page, "--color-selection"),
    );
  });
});

test.describe("empty is never drawn like error (DSG-6.4)", () => {
  // The colors of DSG-6.4 are those of the four themes; forced colors draws system colors.
  test.use({ forcedColors: "none" });

  test("dsg_6_4_empty_is_text_muted_and_error_is_negative_with_its_icon_and_word", async ({
    page,
    t,
  }) => {
    await openFixture(page, "gallery");
    const empty = page.locator("[data-state='empty']");
    const error = page.locator("[data-state='error']");
    expect(await styleOf(empty.locator("p").first(), "color")).toBe(
      await tokenColor(page, "--color-text-muted"),
    );
    await expect(empty).toContainText(t("common.no_results"));
    await expect(empty).not.toContainText(t("common.error"));
    const word = error.locator(".word");
    await expect(word).toHaveText(t("common.error"));
    expect(await styleOf(word, "color")).toBe(await tokenColor(page, "--color-negative"));
    await expect(word.locator("[data-icon='circle-exclamation-point']")).toHaveCount(1);
    await expect(error).toContainText(t("common.request_id", { id: "" }).trim());
    await expect(error.getByText("req-7", { exact: true }).first()).toBeVisible();
    await expect(error.getByRole("button", { name: t("common.retry") })).toBeVisible();
  });
});

test.describe("hover content (DSG-6.1)", () => {
  test("dsg_6_1_a_tooltip_shows_by_pointer_and_by_focus_closes_on_escape_and_stays_when_pointed_at", async ({
    page,
    t,
  }) => {
    await openFixture(page, "gallery");
    const button = page.getByRole("button", { name: t("common.close") }).first();
    const tooltip = page
      .getByRole("tooltip")
      .and(page.getByText(t("common.close")))
      .first();
    await button.hover();
    await expect(tooltip).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(tooltip).toBeHidden();
    await page.mouse.move(0, 0);
    await button.hover();
    await expect(tooltip).toBeVisible();
    await tooltip.hover();
    await expect(tooltip).toBeVisible();
    await page.mouse.move(0, 0);
    await expect(tooltip).toBeHidden();
    await page.getByRole("button", { name: t("common.continue") }).focus();
    await page.keyboard.press("Tab");
    await page.keyboard.press("Tab");
    await expect(button).toBeFocused();
    await expect(tooltip).toBeVisible();
  });
});

/** The controls in sight; a segmented control is one, and its segments stand inside it. */
const CONTROLS = ".ceyx-control:not(.ceyx-segment):visible, .ceyx-segments:not(.copy):visible";

for (const [density, height] of [
  ["comfortable", 44],
  ["compact", 32],
] as const) {
  test.describe(`the sizes of the components, ${density} (DSG-10.4)`, () => {
    test(`dsg_10_4_every_control_is_${height}_px_high_${density}`, async ({ page }) => {
      await openFixture(page, "gallery", density);
      const controls = page.locator(CONTROLS);
      expect(await controls.count()).toBeGreaterThan(5);
      for (const box of await controls.evaluateAll((nodes) =>
        nodes.map((node) => node.getBoundingClientRect().height),
      )) {
        expect(box).toBe(height);
      }
    });
  });
}

test.describe("the sizes on a coarse pointer (DSG-10.4, DSG-5.4)", () => {
  test.use({ hasTouch: true, isMobile: false });

  test("dsg_10_4_every_control_is_44_px_high_on_a_coarse_pointer_even_in_compact", async ({
    page,
  }) => {
    await openFixture(page, "gallery", "compact");
    // Only a browser that reports a coarse pointer for touch gives 44 px; the others keep 32.
    const coarse = await page.evaluate(() => matchMedia("(pointer: coarse)").matches);
    const height = coarse ? 44 : 32;
    const controls = page.locator(CONTROLS);
    for (const box of await controls.evaluateAll((nodes) =>
      nodes.map((node) => node.getBoundingClientRect()),
    )) {
      expect(box.height).toBe(height);
      expect(box.width).toBeGreaterThanOrEqual(height);
    }
  });
});

test.describe("the width of a dialog (DSG-10.4)", () => {
  /** The box of the dialog once it is open: its movement has ended (UXQ-5.1). */
  async function openedBox(page: Page) {
    const dialog = page.getByRole("dialog");
    await dialog.evaluate((element) =>
      Promise.all(element.getAnimations().map((movement) => movement.finished)),
    );
    return dialog.boundingBox();
  }

  test("dsg_10_4_a_dialog_is_at_most_560_px_wide_on_a_wide_screen", async ({ page, t }) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await openFixture(page, "gallery");
    await page.getByRole("button", { name: t("screen.preferences") }).click();
    const box = await openedBox(page);
    expect(box?.width).toBe(560);
  });

  test("dsg_10_4_a_dialog_is_the_whole_width_under_640_px_as_a_sheet_from_the_bottom", async ({
    page,
    t,
  }) => {
    await page.setViewportSize({ width: 390, height: 700 });
    await openFixture(page, "gallery");
    await page.getByRole("button", { name: t("screen.preferences") }).click();
    const box = await openedBox(page);
    expect(box?.width).toBe(390);
    expect(box === null ? 0 : box.y + box.height).toBe(700);
  });
});
