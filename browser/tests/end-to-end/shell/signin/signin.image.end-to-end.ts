// The Sign-in screen as the reference images show it (TST-2.5 kind 9, NAV-13.1, NAV-13.5,
// navigation-sign-in test case 6): at 390, 834 and 1 440 px in each appearance of the project, and
// each notice at 390 px; with 2 and with 8 identity providers at the three widths (REL-6.1,
// delivery test case 30), and a row of theirs pointed at, with its light (30b), focused, and waiting for the page to
// leave (30a). The references are those CI drew (TST-2.7).
import { fitHeight } from "../../administration/screens";
import { answerLogo, expect, openSignIn, test, type SignInValues } from "./signin";

const LOGO = `/brand/${"c".repeat(64)}`;

for (const [width, height] of [
  [390, 844],
  [834, 1112],
  [1440, 900],
] as const) {
  test(`nav_13_1_the_screen_at_${width}_px`, async ({ page }) => {
    await page.setViewportSize({ width, height });
    await openSignIn(page, { name: "Sales" });
    await expect(page).toHaveScreenshot(`sign-in-${width}.png`);
  });
}

const NOTICES: readonly (readonly [string, SignInValues])[] = [
  ["logo", { name: "Sales", logo: LOGO }],
  ["could-not-sign-in", { name: "Sales", code: "CYX_SIGN_FAILED", request: "r1" }],
  ["too-many-attempts", { name: "Sales", code: "CYX_SIGN_TOO_MANY_ATTEMPTS", retry: "12" }],
  ["no-role", { name: "Sales", code: "CYX_SIGN_NO_ROLE", request: "r1" }],
];

for (const [name, values] of NOTICES) {
  test(`nav_13_1_the_screen_${name}_at_390_px`, async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.clock.install();
    await answerLogo(page, LOGO, 400, 100);
    await openSignIn(page, values);
    await expect(page).toHaveScreenshot(`sign-in-${name}.png`);
  });
}

for (const count of ["2", "8"]) {
  for (const width of [390, 834, 1440]) {
    test(`rel_6_1_test_case_30_the_screen_with_${count}_issuers_at_${width}_px`, async ({
      page,
    }) => {
      await page.setViewportSize({ width, height: 900 });
      await openSignIn(page, { name: "Sales", issuers: count });
      await fitHeight(page, width);
      await expect(page).toHaveScreenshot(`sign-in-${count}-issuers-${width}.png`);
    });
  }
}

for (const count of ["2", "8"]) {
  for (const width of [390, 1440]) {
    test(`rel_6_1_test_case_30a_a_row_of_${count}_pointed_at_focused_and_waiting_at_${width}_px`, async ({
      page,
    }) => {
      await page.setViewportSize({ width, height: 900 });
      await openSignIn(page, { name: "Sales", issuers: count });
      await fitHeight(page, width);
      await page.getByRole("main").getByRole("button").nth(1).hover();
      await expect.soft(page).toHaveScreenshot(`sign-in-${count}-issuers-pointed-${width}.png`);
      await page.mouse.move(0, 0);
      await page.getByRole("radio", { checked: true }).focus();
      await page.keyboard.press("Tab");
      await page.keyboard.press("Tab");
      await expect(page.getByRole("main").getByRole("button").nth(1)).toBeFocused();
      await expect.soft(page).toHaveScreenshot(`sign-in-${count}-issuers-focused-${width}.png`);
      await page.keyboard.press("Enter");
      await expect(page.locator('[data-icon="loader-circle"]')).toBeVisible();
      await expect.soft(page).toHaveScreenshot(`sign-in-${count}-issuers-waiting-${width}.png`);
    });
  }
}
