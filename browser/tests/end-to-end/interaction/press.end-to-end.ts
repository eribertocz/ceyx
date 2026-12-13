// TST-2.5 kind 10: a function done by pointer, by touch and by keyboard in a real browser, on the
// button of the test page, whose status shows how many times it was pressed.
import { expect, test, type Page } from "@playwright/test";

/** Open the test page and return its button and its status. */
async function openButton(page: Page) {
  await page.goto("/");
  const button = page.getByRole("button", { name: "counter" });
  const presses = page.getByRole("status");
  await expect(presses).toHaveText("0");
  return { button, presses };
}

test.describe("by pointer and by keyboard", () => {
  test("tst_2_5_interaction_a_button_is_pressed_by_pointer", async ({ page }) => {
    const { button, presses } = await openButton(page);
    await button.click();
    await expect(presses).toHaveText("1");
  });

  test("tst_2_5_interaction_a_button_is_reached_and_pressed_by_keyboard", async ({ page }) => {
    const { button, presses } = await openButton(page);
    await page.keyboard.press("Tab");
    await expect(button).toBeFocused();
    await page.keyboard.press("Enter");
    await page.keyboard.press("Space");
    await expect(presses).toHaveText("2");
  });
});

test.describe("by touch", () => {
  test.use({ hasTouch: true });

  test("tst_2_5_interaction_a_button_is_pressed_by_touch", async ({ page }) => {
    const { button, presses } = await openButton(page);
    await button.tap();
    await expect(presses).toHaveText("1");
  });
});
