// TST-1.8: the check `interaction` refuses a planted violation. The button of the test page is
// hidden behind an element that only a pointer presses, and the test of the keyboard, which passes on
// the button, fails on it.
import { expect, test, type Page } from "@playwright/test";

/** Reaches the control "counter" by keyboard and presses it, as TST-2.5 kind 10 asks. */
async function pressByKeyboard(page: Page): Promise<void> {
  const presses = page.getByRole("status");
  const before = Number(await presses.textContent());
  await page.keyboard.press("Tab");
  await page.keyboard.press("Enter");
  await expect(presses).toHaveText(String(before + 1), { timeout: 1_000 });
}

test("tst_1_8_tst_2_5_interaction_refuses_a_control_the_keyboard_does_not_press", async ({
  page,
}) => {
  await page.goto("/");
  const button = page.getByRole("button", { name: "counter" });
  await expect(button).toBeVisible();
  await pressByKeyboard(page);
  await button.evaluate((native) => {
    const pointerOnly = document.createElement("div");
    pointerOnly.setAttribute("role", "button");
    pointerOnly.textContent = native.textContent;
    pointerOnly.addEventListener("click", () => {
      (native as HTMLButtonElement).click();
    });
    (native as HTMLButtonElement).hidden = true;
    native.after(pointerOnly);
  });
  await button.click();
  await expect(page.getByRole("status")).toHaveText("2");
  await expect(pressByKeyboard(page)).rejects.toThrow(/toHaveText/);
});
