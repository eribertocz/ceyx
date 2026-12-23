// The Link and the link item of the Menu (DSG-10.3, components test cases 7 and 8), and the state
// Empty inside a dialog (DSG-6.3, design system test case 42), in a real browser. The address of
// another origin is answered by the test itself, so that no test leaves the machine.
import type { BrowserContext, Page } from "@playwright/test";

import { expect, openFixture, output, test } from "./gallery";

/** The address of another origin that the fixture links to. */
const otherOrigin = "https://help.example.org/start";

/** Answer every request to the other origin with an empty page. */
async function answerTheOtherOrigin(context: BrowserContext): Promise<void> {
  await context.route(`${new URL(otherOrigin).origin}/**`, (route) =>
    route.fulfill({
      status: 200,
      contentType: "text/html",
      body: "<!doctype html><title>.</title>",
    }),
  );
}

/** The tab `press` opens, with whether it can reach the page that opened it. */
async function tabOpenedBy(context: BrowserContext, press: () => Promise<void>) {
  const [tab] = await Promise.all([context.waitForEvent("page"), press()]);
  await tab.waitForLoadState();
  return { address: tab.url(), opener: await tab.evaluate(() => window.opener !== null) };
}

/** The address of `page` after its hash, or the empty text. */
function hashOf(page: Page): string {
  return new URL(page.url()).hash;
}

test.describe("the Link (DSG-10.3, components test case 7)", () => {
  test("dsg_10_3_enter_follows_a_link_of_the_same_origin_in_the_same_tab", async ({ page, t }) => {
    await openFixture(page, "gallery");
    const link = page.getByRole("link", { name: t("frame.skip_link") });
    await expect(link).not.toHaveAttribute("target");
    await link.focus();
    await page.keyboard.press("Enter");
    await expect.poll(() => hashOf(page)).toBe("#links");
  });

  test("dsg_10_3_a_link_to_another_origin_opens_in_a_new_tab_with_rel_noopener_noreferrer", async ({
    page,
    context,
    t,
  }) => {
    await answerTheOtherOrigin(context);
    await openFixture(page, "gallery");
    const link = page.getByRole("link", { name: t("frame.menu.help") });
    await expect(link).toHaveAttribute("target", "_blank");
    await expect(link).toHaveAttribute("rel", "noopener noreferrer");
    await link.focus();
    const tab = await tabOpenedBy(context, () => page.keyboard.press("Enter"));
    expect(tab).toEqual({ address: otherOrigin, opener: false });
    expect(context.pages()).toHaveLength(2);
    expect(new URL(page.url()).pathname).toBe("/");
  });
});

/** The computed value of the color custom property `name` on the root. */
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

test.describe("the states of the Link (DSG-10.3, DSG-6.3)", () => {
  // The colors of DSG-6.3 are those of the four themes; forced colors draws system colors.
  test.use({ forcedColors: "none" });

  test("dsg_10_3_a_link_is_action_underlined_with_surface_sunken_on_hover_and_the_ring_on_focus", async ({
    page,
    t,
  }) => {
    await openFixture(page, "gallery");
    const link = page.getByRole("link", { name: t("frame.skip_link") });
    const style = (property: string) =>
      link.evaluate((node, name) => getComputedStyle(node).getPropertyValue(name), property);
    expect(await style("color")).toBe(await tokenColor(page, "--color-action"));
    expect(await style("text-decoration-line")).toBe("underline");
    await link.hover();
    expect(await style("background-color")).toBe(await tokenColor(page, "--color-surface-sunken"));
    await page.mouse.move(0, 0);
    await page
      .getByRole("button", { name: t("common.retry") })
      .last()
      .focus();
    await page.keyboard.press("Tab");
    await expect(link).toBeFocused();
    expect(await style("outline-color")).toBe(await tokenColor(page, "--color-focus"));
    expect(await style("outline-style")).toBe("solid");
  });
});

test.describe("the link item of the Menu (DSG-10.3, components test case 8)", () => {
  test("dsg_10_3_enter_on_a_link_item_follows_it_closes_the_menu_and_focuses_its_button", async ({
    page,
    t,
  }) => {
    await openFixture(page, "gallery");
    const button = page.getByRole("button", { name: t("frame.menu.label") });
    await button.focus();
    await page.keyboard.press("ArrowDown");
    // The menu takes the keys once it holds the focus, which can come after the highlight.
    await expect(page.getByRole("menu")).toBeFocused();
    const shortcuts = page.getByRole("menuitem", { name: t("frame.menu.shortcuts") });
    await expect(page.getByRole("menuitem", { name: t("frame.menu.help") })).toHaveAttribute(
      "data-highlighted",
      "",
    );
    await page.keyboard.press("ArrowDown");
    await expect(shortcuts).toHaveAttribute("data-highlighted", "");
    await expect(shortcuts).toHaveAttribute("href", "#shortcuts");
    await page.keyboard.press("Enter");
    await expect.poll(() => hashOf(page)).toBe("#shortcuts");
    await expect(page.getByRole("menu")).toBeHidden();
    await expect(button).toBeFocused();
    await expect(output(page, "last")).toHaveText("");
  });

  test("dsg_10_3_enter_on_a_link_item_to_another_origin_opens_it_as_a_link_does", async ({
    page,
    context,
    t,
  }) => {
    await answerTheOtherOrigin(context);
    await openFixture(page, "gallery");
    const button = page.getByRole("button", { name: t("frame.menu.label") });
    await button.focus();
    await page.keyboard.press("ArrowDown");
    // The menu takes the keys once it holds the focus, which can come after the highlight.
    await expect(page.getByRole("menu")).toBeFocused();
    const help = page.getByRole("menuitem", { name: t("frame.menu.help") });
    await expect(help).toHaveAttribute("data-highlighted", "");
    await expect(help).toHaveAttribute("rel", "noopener noreferrer");
    const tab = await tabOpenedBy(context, () => page.keyboard.press("Enter"));
    expect(tab).toEqual({ address: otherOrigin, opener: false });
    await expect(page.getByRole("menu")).toBeHidden();
    await expect(button).toBeFocused();
    await expect(output(page, "last")).toHaveText("");
  });

  test("dsg_10_3_an_act_of_a_menu_with_link_items_still_acts", async ({ page, t }) => {
    await openFixture(page, "gallery");
    const button = page.getByRole("button", { name: t("frame.menu.label") });
    await button.focus();
    await page.keyboard.press("ArrowDown");
    // The menu takes the keys once it holds the focus, which can come after the highlight.
    await expect(page.getByRole("menu")).toBeFocused();
    await expect(page.getByRole("menuitem", { name: t("frame.menu.help") })).toHaveAttribute(
      "data-highlighted",
      "",
    );
    await page.keyboard.press("End");
    await expect(page.getByRole("menuitem", { name: t("frame.menu.sign_out") })).toHaveAttribute(
      "data-highlighted",
      "",
    );
    await page.keyboard.press("Enter");
    await expect(output(page, "last")).toHaveText("sign-out");
    await expect(button).toBeFocused();
  });
});

test.describe("the state Empty inside a dialog (DSG-6.3, design system test case 42)", () => {
  test("dsg_6_3_empty_inside_a_dialog_is_no_results_alone_and_the_close_of_the_dialog_closes_it", async ({
    page,
    t,
  }) => {
    await openFixture(page, "gallery");
    const opener = page.getByRole("button", { name: t("screen.home"), exact: true });
    await opener.focus();
    await page.keyboard.press("Enter");
    const dialog = page.getByRole("dialog", { name: t("screen.home"), exact: true });
    await expect(dialog).toBeVisible();
    // Visible is not yet open: the dialog has opened once it holds the focus, and only then does
    // it know what to give the focus back to (DSG-10.2).
    await expect(dialog.locator(":focus")).toHaveCount(1);
    const empty = dialog.locator("[data-state='empty']");
    await expect(empty).toHaveText(t("common.no_results"));
    await expect(empty.locator("button, a[href]")).toHaveCount(0);
    // The Close of its corner and the one of its Buttons, and nothing else.
    const close = dialog.getByRole("button", { name: t("common.close") }).first();
    await expect(dialog.getByRole("button")).toHaveCount(
      await dialog.getByRole("button", { name: t("common.close") }).count(),
    );
    await close.focus();
    await page.keyboard.press("Enter");
    await expect(dialog).toBeHidden();
    await expect(opener).toBeFocused();
  });
});
