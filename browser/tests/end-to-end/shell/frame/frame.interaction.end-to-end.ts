// The frame of 0.2.0 in a real browser (ENG-5.7): the skip link (NAV-6.1), the bars at 1 024 px
// and at 390 px (NAV-2.1, NAV-2.3, navigation test case 41), the person's menu with Help and
// "Keyboard shortcuts" (NAV-1.5, navigation test case 40), the logo in its box (ADM-10.3,
// administration test case 32), the development-mode mark (ADM-8.8) and the notice of an
// HTTP/1.1 connection (ADM-8.11, administration test cases 28 and 40). Another origin is answered
// by the test itself, so that no test leaves the machine.
import { answerLogo, expect, openFrame, test } from "./frame";

const HELP = "https://help.example.org/start";
const LOGO = `/brand/${"e".repeat(64)}`;

test.describe("the skip link (NAV-6.1)", () => {
  test("nav_6_1_skip_to_content_is_the_first_stop_of_the_keyboard", async ({ page, t }) => {
    await openFrame(page, { help: HELP });
    await page.keyboard.press("Tab");
    const skip = page.getByRole("link", { name: t("frame.skip_link") });
    await expect(skip).toBeFocused();
    await expect(skip).toBeInViewport();
    await page.keyboard.press("Enter");
    await expect.poll(() => new URL(page.url()).hash).toBe("#content");
  });
});

test.describe("the bars of 0.2.0 (NAV-2.1, NAV-2.3, navigation test case 41)", () => {
  test("nav_2_1_dsg_12_3_at_1024_px_the_left_bar_is_expanded_240_px_wide_and_collapses_to_56", async ({
    page,
    t,
  }) => {
    await page.setViewportSize({ width: 1024, height: 768 });
    await openFrame(page, { name: "Acme" });
    const bar = page.getByRole("navigation", { name: t("frame.bar.label") });
    await expect(bar.getByRole("link")).toHaveText([t("screen.home")]);
    await expect(bar.getByRole("link")).toHaveAttribute("href", "/");
    expect((await bar.boundingBox())?.width).toBe(240);
    await expect(bar.getByText("Acme")).toBeVisible();
    await bar.getByRole("button", { name: t("frame.bar.collapse") }).click();
    expect((await bar.boundingBox())?.width).toBe(56);
    const banner = page.getByRole("banner");
    await expect(banner.getByRole("button", { name: t("frame.menu.label") })).toBeVisible();
    await page.reload();
    await expect(page.getByRole("main")).toBeVisible();
    expect((await bar.boundingBox())?.width).toBe(240);
  });

  test("nav_2_3_at_390_px_the_top_bar_stays_and_the_bottom_bar_has_no_more", async ({
    page,
    t,
  }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await openFrame(page, { name: "Acme" });
    const banner = page.getByRole("banner");
    await expect(banner.getByText("Acme")).toBeVisible();
    await expect(banner.getByRole("button", { name: t("frame.menu.label") })).toBeVisible();
    const bar = page.getByRole("navigation", { name: t("frame.bar.label") });
    await expect(bar.getByRole("link")).toHaveText([t("screen.home")]);
    await expect(bar.getByText(t("frame.more"))).toHaveCount(0);
    await expect(bar.getByRole("button")).toHaveCount(0);
    // It floats 12 px over the lower edge.
    const barBox = await bar.boundingBox();
    expect((barBox?.y ?? 0) + (barBox?.height ?? 0)).toBe(844 - 12);
  });
});

test.describe("the person's menu (NAV-1.5, navigation test case 40)", () => {
  test("nav_1_5_help_opens_in_a_new_tab_between_preferences_and_keyboard_shortcuts", async ({
    page,
    context,
    t,
  }) => {
    await context.route(`${new URL(HELP).origin}/**`, (route) =>
      route.fulfill({
        status: 200,
        contentType: "text/html",
        body: "<!doctype html><title>.</title>",
      }),
    );
    await openFrame(page, { help: HELP });
    await page.getByRole("button", { name: t("frame.menu.label") }).click();
    const items = page.getByRole("menuitem");
    await expect(items).toHaveText([
      t("screen.preferences"),
      t("frame.menu.help"),
      t("frame.menu.shortcuts"),
      t("frame.menu.sign_out"),
    ]);
    const [tab] = await Promise.all([
      context.waitForEvent("page"),
      items.filter({ hasText: t("frame.menu.help") }).click(),
    ]);
    await tab.waitForLoadState();
    expect(tab.url()).toBe(HELP);
    expect(new URL(page.url()).searchParams.get("fixture")).toBe("frame");
  });

  test("nav_1_5_without_help_keyboard_shortcuts_shows_no_results", async ({ page, t }) => {
    await openFrame(page);
    await page.getByRole("button", { name: t("frame.menu.label") }).click();
    await expect(page.getByRole("menuitem")).toHaveText([
      t("screen.preferences"),
      t("frame.menu.shortcuts"),
      t("frame.menu.sign_out"),
    ]);
    await page.getByRole("menuitem", { name: t("frame.menu.shortcuts") }).click();
    const dialog = page.getByRole("dialog", { name: t("frame.menu.shortcuts") });
    await expect(dialog.getByText(t("common.no_results"))).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(dialog).toHaveCount(0);
    await expect(page.getByRole("button", { name: t("frame.menu.label") })).toBeFocused();
  });
});

test.describe("the logo (ADM-10.3, administration test case 32)", () => {
  test("adm_10_3_nav_21_1_without_a_logo_the_name_is_text_on_the_bar", async ({ page, t }) => {
    await openFrame(page, { name: "Acme" });
    const bar = page.getByRole("navigation", { name: t("frame.bar.label") });
    await expect(bar.getByText("Acme")).toBeVisible();
    await expect(bar.getByRole("img")).toHaveCount(0);
  });

  test("adm_10_3_a_logo_of_400_by_100_pixels_is_drawn_128_by_32", async ({ page, t }) => {
    await answerLogo(page, LOGO, 400, 100);
    await openFrame(page, { name: "Acme", logo: LOGO });
    const logo = page
      .getByRole("navigation", { name: t("frame.bar.label") })
      .getByRole("img", { name: "Acme" });
    await expect(logo).toBeVisible();
    await expect.poll(() => logo.evaluate((image: HTMLImageElement) => image.complete)).toBe(true);
    expect(await logo.boundingBox()).toMatchObject({ width: 128, height: 32 });
  });
});

test.describe("development mode and an HTTP/1.1 connection (ADM-8.8, ADM-8.11)", () => {
  test("adm_8_8_development_mode_says_so_on_the_screen", async ({ page, t }) => {
    await openFrame(page, { development: true });
    await expect(page.getByRole("banner").getByText(t("frame.development"))).toBeVisible();
  });

  test("adm_8_11_over_http_1_1_the_notice_is_the_content_of_the_screen_inside_the_frame", async ({
    page,
    t,
  }) => {
    await openFrame(page, { protocol: "http/1.1" });
    const main = page.getByRole("main");
    await expect(main.getByRole("heading", { level: 1 })).toHaveText(
      t("frame.connection_too_old.title"),
    );
    await expect(main.getByText(t("frame.connection_too_old.action"))).toBeVisible();
    await expect(main.getByText(t("screen.home"))).toHaveCount(0);
    await expect(page.getByRole("banner")).toBeVisible();
  });

  test("adm_8_11_over_h2_or_an_empty_protocol_there_is_no_notice", async ({ page, t }) => {
    for (const protocol of ["h2", ""]) {
      await openFrame(page, { protocol });
      await expect(page.getByRole("main").getByRole("heading", { level: 1 })).toHaveText(
        t("screen.home"),
      );
    }
  });
});
