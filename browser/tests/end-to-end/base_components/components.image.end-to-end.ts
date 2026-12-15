// The images of the base components of 0.2.0 in their states (TST-2.5 kind 9, FLU-6.5): one per
// component, in each appearance and language, compared pixel for pixel with the approved image.
// What they show is the look of DSG-6.3, DSG-6.4, DSG-8.1 and DSG-10.4; the images are the ones
// the pull request shows for approval.
import type { Locator, Page, TestInfo } from "@playwright/test";

import type { Language } from "../matrix";
import { expect, openFixture, test } from "./gallery";

/** Open the gallery, its typeface loaded, so that the images do not depend on load order. */
async function openGallery(page: Page): Promise<void> {
  await openFixture(page, "gallery");
  await page.evaluate(async () => {
    await document.fonts.ready;
  });
}

/** The longest piece of an image that one line of the log carries. */
const LOG_PIECE_LENGTH = 4000;

/**
 * Temporary (#383): write the image of `element` to the log, as the reference `name` of the
 * project in `language`, so that the references can be taken from the run of CI. Removed by the
 * next commit.
 */
async function writeToLog(
  element: Locator,
  name: string,
  testInfo: TestInfo,
  language: Language,
): Promise<void> {
  const image = await element.screenshot({ animations: "disabled", caret: "hide", scale: "css" });
  const encoded = image.toString("base64");
  const project = testInfo.project.name.replace(/-en$/, `-${language}`);
  const pieces = Math.ceil(encoded.length / LOG_PIECE_LENGTH);
  for (let piece = 0; piece < pieces; piece += 1) {
    const text = encoded.slice(piece * LOG_PIECE_LENGTH, (piece + 1) * LOG_PIECE_LENGTH);
    console.log(`CEYX-IMAGE ${name}/${project}.png ${piece + 1}/${pieces} ${text}`);
  }
}

/** Declare the tests of the images in `language`; only the language of the project compares. */
function imagesIn(language: Language, compares: boolean): void {
  /** Compare `element` with its image `name`, after writing it to the log. */
  async function looksLike(testInfo: TestInfo, element: Locator, name: string): Promise<void> {
    await writeToLog(element, name, testInfo, language);
    if (compares) {
      await expect.soft(element).toHaveScreenshot(`${name}.png`);
    }
  }

  test("dsg_6_3_the_buttons_in_their_states_look_as_approved", async ({ page }, testInfo) => {
    await openGallery(page);
    await looksLike(testInfo, page.getByTestId("buttons"), "buttons");
  });

  test("dsg_8_1_the_icon_button_and_its_tooltip_look_as_approved", async ({
    page,
    t,
  }, testInfo) => {
    await openGallery(page);
    await looksLike(testInfo, page.getByTestId("icon-button"), "icon-button");
    await page
      .getByRole("button", { name: t("common.close") })
      .first()
      .hover();
    const tooltip = page
      .getByRole("tooltip")
      .and(page.getByText(t("common.close")))
      .first();
    await expect(tooltip).toBeVisible();
    await looksLike(testInfo, tooltip, "tooltip");
  });

  test("dsg_10_3_the_segmented_control_looks_as_approved", async ({ page }, testInfo) => {
    await openGallery(page);
    await looksLike(
      testInfo,
      page.locator("[data-component='segmented-control']"),
      "segmented-control",
    );
  });

  test("dsg_10_3_the_menu_button_and_its_open_menu_look_as_approved", async ({
    page,
    t,
  }, testInfo) => {
    await openGallery(page);
    const button = page.getByRole("button", { name: t("frame.more") });
    await looksLike(testInfo, button, "menu-button");
    await button.focus();
    await page.keyboard.press("ArrowDown");
    await expect(page.getByRole("menuitem", { name: t("frame.menu.help") })).toHaveAttribute(
      "data-highlighted",
      "",
    );
    await looksLike(testInfo, page.getByRole("menu"), "menu");
  });

  test("dsg_10_3_the_select_and_its_open_list_look_as_approved", async ({ page, t }, testInfo) => {
    await openGallery(page);
    const select = page.locator("[data-component='select']");
    await looksLike(testInfo, select, "select");
    await page.getByRole("combobox", { name: t("signin.language") }).focus();
    await page.keyboard.press("ArrowDown");
    const list = page.getByRole("listbox");
    await expect(list).toBeFocused();
    await looksLike(testInfo, list, "select-list");
  });

  test("dsg_10_4_the_dialog_looks_as_approved", async ({ page, t }, testInfo) => {
    await openGallery(page);
    await page.getByRole("button", { name: t("screen.preferences") }).click();
    const dialog = page.getByRole("dialog", { name: t("screen.preferences") });
    await expect(dialog).toBeVisible();
    await looksLike(testInfo, dialog, "dialog");
  });

  test("dsg_10_3_the_three_notices_look_as_approved", async ({ page }, testInfo) => {
    await openGallery(page);
    await looksLike(testInfo, page.getByTestId("notices"), "notices");
  });

  test("dsg_6_4_empty_and_error_look_as_approved", async ({ page }, testInfo) => {
    await openGallery(page);
    await looksLike(testInfo, page.locator("[data-state='empty']"), "empty");
    await looksLike(testInfo, page.locator("[data-state='error']"), "error");
  });
}

test.describe("the images of the components (DSG-10.3)", () => {
  imagesIn("en", true);
});

test.describe("the images of the components in Spanish, for the log (#383)", () => {
  test.use({ locale: "es" });
  test.beforeEach(({ locale }, testInfo) => {
    const takesItsOwn = locale !== "es" || !testInfo.project.name.endsWith("-en");
    test.skip(takesItsOwn, "the project of Spanish takes its own");
  });
  imagesIn("es", false);
});
