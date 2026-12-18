// The Sign-in screen in a real browser (TST-2.5 kind 10, NAV-13): the logo scaled into its box
// (navigation-sign-in test case 2), the notices and the countdown (test case 3), the busy button
// (test case 4, DSG-10.5), the language switch (test case 5, NAV-6.5), the place of the card and of
// the switch (NAV-13.2, NAV-13.3), the background (NAV-13.5) and the keyboard (test case 7).
import { answerLogo, cardOf, expect, openSignIn, test } from "./signin";

const LOGO = `/brand/${"e".repeat(64)}`;

for (const [width, height, shown] of [
  [2000, 680, [212, 72]],
  [100, 400, [18, 72]],
] as const) {
  test(`nav_13_2_a_logo_of_${width}_by_${height}_is_scaled_to_${shown[0]}_by_${shown[1]}`, async ({
    page,
  }) => {
    await answerLogo(page, LOGO, width, height);
    await openSignIn(page, { name: "Sales", logo: LOGO });
    const logo = page.getByRole("img", { name: "Sales" });
    await expect(logo).toBeVisible();
    const box = await logo.boundingBox();
    expect([Math.round(box?.width ?? 0), Math.round(box?.height ?? 0)]).toEqual(shown);
  });
}

for (const [width, cardWidth] of [
  [1440, 400],
  [390, 358],
] as const) {
  test(`nav_13_2_at_${width}_px_the_card_is_${cardWidth}_wide_centered_at_45_percent`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: 900 });
    await openSignIn(page);
    const card = await cardOf(page).boundingBox();
    expect(Math.round(card?.width ?? 0)).toBe(cardWidth);
    expect(Math.round((card?.x ?? 0) + (card?.width ?? 0) / 2)).toBe(width / 2);
    expect(Math.round((card?.y ?? 0) + (card?.height ?? 0) / 2)).toBe(405);
  });
}

for (const [width, gap] of [
  [1440, 24],
  [390, 12],
] as const) {
  test(`nav_13_3_at_${width}_px_the_switch_is_${gap}_px_from_the_top_and_the_end`, async ({
    page,
    t,
  }) => {
    await page.setViewportSize({ width, height: 900 });
    await openSignIn(page);
    const box = await page.getByRole("radiogroup", { name: t("signin.language") }).boundingBox();
    expect(Math.round(box?.y ?? 0)).toBe(gap);
    expect(Math.round(width - (box?.x ?? 0) - (box?.width ?? 0))).toBe(gap);
  });
}

test("nav_13_2_could_not_sign_in_is_in_the_card_with_retry", async ({ page, t }) => {
  await openSignIn(page, { code: "CYX_SIGN_FAILED", request: "r1" });
  const card = cardOf(page);
  await expect(card).toContainText(t("error.sign_failed.title"));
  await expect(card).toContainText(t("common.request_id", { id: "r1" }));
  await expect(card.getByRole("button")).toHaveText([t("common.retry")]);
});

test("nav_13_2_too_many_attempts_counts_3_2_1_then_enables_the_button", async ({ page, t }) => {
  await page.clock.install();
  await openSignIn(page, { code: "CYX_SIGN_TOO_MANY_ATTEMPTS", request: "r1", retry: "3" });
  const button = page.getByRole("button", { name: t("signin.button") });
  const wait = page.locator('[data-part="wait"]');
  await expect(button).toBeDisabled();
  for (const seconds of [3, 2, 1]) {
    await expect(wait).toHaveText(
      t("signin.wait", { seconds: { count: seconds, shown: `${seconds}` } }),
    );
    await page.clock.runFor(1000);
  }
  await expect(wait).toHaveCount(0);
  await expect(button).toBeEnabled();
});

test("nav_13_2_no_role_has_no_button_and_no_help_line", async ({ page, t }) => {
  await openSignIn(page, { code: "CYX_SIGN_NO_ROLE", request: "r1" });
  await expect(cardOf(page)).toContainText(t("error.sign_no_role.title"));
  await expect(page.getByRole("button")).toHaveCount(0);
  await expect(page.getByText(t("signin.help"))).toHaveCount(0);
});

test("nav_13_2_pressed_twice_one_navigation_busy_from_the_first_press", async ({ page, t }) => {
  await openSignIn(page);
  const button = page.getByRole("button", { name: t("signin.button") });
  await button.click();
  await button.click();
  await expect(page.getByTestId("left")).toHaveText("/signin?place=%2F");
  await expect(button).toHaveAttribute("aria-busy", "true");
  await expect(button.locator('[data-icon="loader-circle"]')).toBeVisible();
});

test("nav_13_3_a_choice_of_language_redraws_at_once_and_a_reload_forgets_it", async ({
  page,
  t,
}) => {
  await openSignIn(page);
  const other = t("signin.button") === "Sign in" ? "Español" : "English";
  const otherHeading = other === "Español" ? "Iniciar sesión" : "Sign in";
  await page.getByRole("radiogroup").getByText(other).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(otherHeading);
  await expect(page.locator("html")).toHaveAttribute("lang", other === "Español" ? "es" : "en");
  expect(await page.evaluate(() => localStorage.length + sessionStorage.length)).toBe(0);
  await page.reload();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(t("signin.button"));
});

test("nav_13_6_tab_reaches_the_switch_then_the_button_each_with_its_focus", async ({ page, t }) => {
  await openSignIn(page);
  await page.keyboard.press("Tab");
  const radio = page.getByRole("radio", { checked: true });
  await expect(radio).toBeFocused();
  await page.keyboard.press("Tab");
  const button = page.getByRole("button", { name: t("signin.button") });
  await expect(button).toBeFocused();
  const outline = await button.evaluate((element) => getComputedStyle(element).outlineStyle);
  expect(outline).not.toBe("none");
});

test("nav_13_5_the_background_is_drawn_except_under_high_contrast_and_forced_colors", async ({
  page,
}, testInfo) => {
  await openSignIn(page);
  const backdrop = page.locator('[data-part="backdrop"]');
  const plain = /high-contrast|forced-colors/u.test(testInfo.project.name);
  await (plain ? expect(backdrop).toBeHidden() : expect(backdrop).toBeAttached());
  await expect(backdrop).toHaveAttribute("aria-hidden", "true");
});
