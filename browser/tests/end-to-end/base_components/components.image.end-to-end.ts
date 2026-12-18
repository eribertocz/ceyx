// The images of the base components of 0.2.0 in their states (TST-2.5 kind 9, FLU-6.5): one per
// component, in each appearance and language, compared pixel for pixel with the approved image.
// What they show is the look of DSG-6.3, DSG-6.4, DSG-8.1 and DSG-10.4; the images are the ones
// the pull request shows for approval.
import type { Locator, Page } from "@playwright/test";

import { expect, openFixture, test } from "./gallery";

/** Open the gallery, its typeface loaded, so that the images do not depend on load order. */
async function openGallery(page: Page): Promise<void> {
  await openFixture(page, "gallery");
  await page.evaluate(async () => {
    await document.fonts.ready;
  });
}

/**
 * Compare `element` with its image `name`. A capture changes how Chromium draws what the page
 * shows after it: the tooltip shown after the image of its icon button had the shaded pixels of
 * its rounded corners one level apart from run to run, and the same on every run once it was
 * the first capture of a freshly opened page. So a test that opens something after an image
 * opens the gallery again first, and what it opens is the first capture of its page.
 */
async function looksLike(element: Locator, name: string): Promise<void> {
  await expect(element).toHaveScreenshot(`${name}.png`);
}

for (const run of Array.from({ length: 20 }, (_, index) => index + 1)) {
  test.describe(`the images of the components (DSG-10.3), run ${run}`, () => {
    test("dsg_6_3_the_buttons_in_their_states_look_as_approved", async ({ page }) => {
      await openGallery(page);
      await looksLike(page.getByTestId("buttons"), "buttons");
    });

    test("dsg_8_1_the_icon_button_and_its_tooltip_look_as_approved", async ({ page, t }) => {
      await openGallery(page);
      await looksLike(page.getByTestId("icon-button"), "icon-button");
      await openGallery(page);
      await page
        .getByRole("button", { name: t("common.close") })
        .first()
        .hover();
      const tooltip = page
        .getByRole("tooltip")
        .and(page.getByText(t("common.close")))
        .first();
      await expect(tooltip).toBeVisible();
      await looksLike(tooltip, "tooltip");
    });

    test("dsg_10_3_the_segmented_control_looks_as_approved", async ({ page }) => {
      await openGallery(page);
      await looksLike(page.locator("[data-component='segmented-control']"), "segmented-control");
    });

    test("dsg_10_3_the_menu_button_and_its_open_menu_look_as_approved", async ({ page, t }) => {
      await openGallery(page);
      const button = page.getByRole("button", { name: t("frame.more") });
      await looksLike(button, "menu-button");
      await openGallery(page);
      await button.focus();
      await page.keyboard.press("ArrowDown");
      await expect(page.getByRole("menuitem", { name: t("frame.menu.help") })).toHaveAttribute(
        "data-highlighted",
        "",
      );
      await looksLike(page.getByRole("menu"), "menu");
    });

    test("dsg_10_3_the_select_and_its_open_list_look_as_approved", async ({ page, t }) => {
      await openGallery(page);
      const select = page.locator("[data-component='select']");
      await looksLike(select, "select");
      await openGallery(page);
      await page.getByRole("combobox", { name: t("signin.language") }).focus();
      await page.keyboard.press("ArrowDown");
      const list = page.getByRole("listbox");
      await expect(list).toBeFocused();
      await looksLike(list, "select-list");
    });

    test("dsg_10_4_the_dialog_looks_as_approved", async ({ page, t }) => {
      await openGallery(page);
      await page.getByRole("button", { name: t("screen.preferences") }).click();
      const dialog = page.getByRole("dialog", { name: t("screen.preferences") });
      await expect(dialog).toBeVisible();
      await looksLike(dialog, "dialog");
    });

    test("dsg_10_3_the_three_notices_look_as_approved", async ({ page }) => {
      await openGallery(page);
      await looksLike(page.getByTestId("notices"), "notices");
    });

    test("dsg_6_4_empty_and_error_look_as_approved", async ({ page }) => {
      await openGallery(page);
      await looksLike(page.locator("[data-state='empty']"), "empty");
      await looksLike(page.locator("[data-state='error']"), "error");
    });

    test("dsg_10_3_the_links_look_as_approved", async ({ page }) => {
      await openGallery(page);
      await looksLike(page.getByTestId("links"), "links");
    });

    test("dsg_10_3_the_menu_with_link_items_looks_as_approved", async ({ page, t }) => {
      await openGallery(page);
      await page.getByRole("button", { name: t("frame.menu.label") }).focus();
      await page.keyboard.press("ArrowDown");
      await expect(page.getByRole("menuitem", { name: t("frame.menu.help") })).toHaveAttribute(
        "data-highlighted",
        "",
      );
      await looksLike(page.getByRole("menu"), "menu-with-links");
    });

    test("dsg_6_3_the_empty_state_inside_a_dialog_looks_as_approved", async ({ page, t }) => {
      await openGallery(page);
      await page.getByRole("button", { name: t("screen.home"), exact: true }).click();
      const dialog = page.getByRole("dialog", { name: t("screen.home"), exact: true });
      await expect(dialog).toBeVisible();
      await looksLike(dialog, "empty-in-dialog");
    });
  });
}
