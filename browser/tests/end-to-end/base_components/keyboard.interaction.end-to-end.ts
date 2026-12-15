// Every base component of 0.2.0 through the keyboard alone (components test case 2, NAV-10.6):
// each does what its row of DSG-10.3 says with the keys of its row, and Escape closes only the
// innermost layer, the focus returning to what opened it (NAV-10.2, DSG-5.8, navigation test
// case 36, components test case 5).

import { expect, openFixture, output, test } from "./gallery";

test.describe("the components by keyboard alone (DSG-10.2, DSG-10.3, NAV-10.6)", () => {
  test("dsg_10_3_a_button_is_pressed_with_enter_and_space", async ({ page, t }) => {
    await openFixture(page, "gallery");
    const button = page.getByRole("button", { name: t("common.continue") });
    await button.focus();
    await page.keyboard.press("Enter");
    await expect(output(page, "presses")).toHaveText("1");
    await page.keyboard.press("Space");
    await expect(output(page, "presses")).toHaveText("2");
  });

  test("dsg_10_3_a_disabled_button_is_not_reached_by_tab", async ({ page, t }) => {
    await openFixture(page, "gallery");
    await page.getByRole("button", { name: t("common.continue") }).focus();
    await page.keyboard.press("Tab");
    await expect(page.getByRole("button", { name: t("common.details") })).not.toBeFocused();
    await expect(page.getByRole("button", { name: t("common.retry") }).first()).toBeFocused();
  });

  test("dsg_10_3_an_icon_button_is_pressed_by_keyboard_and_shows_its_tooltip", async ({
    page,
    t,
  }) => {
    await openFixture(page, "gallery");
    await page
      .getByRole("button", { name: t("common.retry") })
      .first()
      .focus();
    await page.keyboard.press("Tab");
    const close = page.getByRole("button", { name: t("common.close") }).first();
    await expect(close).toBeFocused();
    await expect(page.getByRole("tooltip")).toHaveText(t("common.close"));
    await page.keyboard.press("Enter");
    await expect(output(page, "last")).toHaveText("close");
  });

  test("dsg_10_3_a_segmented_control_moves_and_chooses_with_arrows_home_and_end", async ({
    page,
    t,
  }) => {
    await openFixture(page, "gallery");
    const group = page.getByRole("radiogroup", { name: t("signin.language") });
    await expect(group).toBeVisible();
    await group.getByRole("radio", { name: t("language.en") }).focus();
    await page.keyboard.press("ArrowRight");
    await expect(output(page, "segment")).toHaveText("more");
    await expect(group.getByRole("radio", { name: t("frame.more") })).toBeFocused();
    await page.keyboard.press("Home");
    await expect(output(page, "segment")).toHaveText("es");
    await expect(group.getByRole("radio", { name: t("language.es") })).toBeFocused();
    await page.keyboard.press("End");
    await expect(output(page, "segment")).toHaveText("more");
    await page.keyboard.press("ArrowLeft");
    await expect(output(page, "segment")).toHaveText("en");
    await expect(group.getByRole("radio", { name: t("language.en") })).toBeChecked();
  });

  for (const key of ["Enter", "Space", "ArrowDown"]) {
    test(`dsg_10_3_a_menu_button_opens_its_menu_at_the_first_item_with_${key}`, async ({
      page,
      t,
    }) => {
      await openFixture(page, "gallery");
      const button = page.getByRole("button", { name: t("frame.more") });
      await expect(button).toHaveAttribute("aria-haspopup", "menu");
      await expect(button).toHaveAttribute("aria-expanded", "false");
      await button.focus();
      await page.keyboard.press(key);
      await expect(button).toHaveAttribute("aria-expanded", "true");
      await expect(page.getByRole("menu")).toBeVisible();
      await expect(page.getByRole("menuitem", { name: t("frame.menu.help") })).toHaveAttribute(
        "data-highlighted",
        "",
      );
    });
  }

  test("dsg_10_3_a_menu_moves_with_arrows_home_end_and_a_letter_and_acts_with_enter", async ({
    page,
    t,
  }) => {
    await openFixture(page, "gallery");
    const button = page.getByRole("button", { name: t("frame.more") });
    await button.focus();
    await page.keyboard.press("ArrowDown");
    const item = (name: string) => page.getByRole("menuitem", { name });
    // The menu takes the keys once it holds the focus, which can come after the highlight.
    await expect(item(t("frame.menu.help"))).toHaveAttribute("data-highlighted", "");
    await expect(page.getByRole("menu")).toBeFocused();
    await page.keyboard.press("ArrowDown");
    await expect(item(t("frame.menu.shortcuts"))).toHaveAttribute("data-highlighted", "");
    await page.keyboard.press("End");
    await expect(item(t("frame.menu.sign_out"))).toHaveAttribute("data-highlighted", "");
    await page.keyboard.press("Home");
    await expect(item(t("frame.menu.help"))).toHaveAttribute("data-highlighted", "");
    await page.keyboard.press(t("frame.menu.shortcuts").charAt(0).toLowerCase());
    await expect(item(t("frame.menu.shortcuts"))).toHaveAttribute("data-highlighted", "");
    await page.keyboard.press("Enter");
    await expect(output(page, "last")).toHaveText("shortcuts");
    await expect(page.getByRole("menu")).toBeHidden();
    await expect(button).toBeFocused();
  });

  test("dsg_10_3_escape_closes_a_menu_and_gives_the_focus_back_to_its_button", async ({
    page,
    t,
  }) => {
    await openFixture(page, "gallery");
    const button = page.getByRole("button", { name: t("frame.more") });
    await button.focus();
    await page.keyboard.press("Enter");
    await expect(page.getByRole("menu")).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(page.getByRole("menu")).toBeHidden();
    await expect(button).toBeFocused();
  });

  test("dsg_10_3_a_select_opens_moves_jumps_and_chooses_by_keyboard", async ({ page, t }) => {
    await openFixture(page, "gallery");
    const select = page.getByRole("combobox", { name: t("signin.language") });
    await select.focus();
    await page.keyboard.press("ArrowDown");
    const list = page.getByRole("listbox");
    await expect(list).toBeVisible();
    // The list takes the keys once it holds the focus and its chosen option is highlighted.
    await expect(list).toBeFocused();
    await expect(page.getByRole("option", { name: t("language.es") })).toHaveAttribute(
      "data-highlighted",
      "",
    );
    await page.keyboard.press("End");
    await expect(page.getByRole("option", { name: t("language.en") })).toHaveAttribute(
      "data-highlighted",
      "",
    );
    await page.keyboard.press("Home");
    await expect(page.getByRole("option", { name: t("language.es") })).toHaveAttribute(
      "data-highlighted",
      "",
    );
    await page.keyboard.press(t("language.en").charAt(0).toLowerCase());
    await expect(page.getByRole("option", { name: t("language.en") })).toHaveAttribute(
      "data-highlighted",
      "",
    );
    await page.keyboard.press("Enter");
    await expect(output(page, "language")).toHaveText("en");
    await expect(page.getByRole("listbox")).toBeHidden();
    await expect(select).toBeFocused();
  });

  for (const key of ["Enter", "Space"]) {
    test(`dsg_10_3_a_select_opens_with_${key}_and_escape_closes_it`, async ({ page, t }) => {
      await openFixture(page, "gallery");
      const select = page.getByRole("combobox", { name: t("signin.language") });
      await select.focus();
      await page.keyboard.press(key);
      await expect(page.getByRole("listbox")).toBeVisible();
      await page.keyboard.press("Escape");
      await expect(page.getByRole("listbox")).toBeHidden();
      await expect(select).toBeFocused();
      await expect(output(page, "language")).toHaveText("es");
    });
  }

  test("dsg_10_3_a_dialog_keeps_the_focus_inside_and_escape_closes_it", async ({ page, t }) => {
    await openFixture(page, "gallery");
    const opener = page.getByRole("button", { name: t("screen.preferences") });
    await opener.focus();
    await page.keyboard.press("Enter");
    const dialog = page.getByRole("dialog", { name: t("screen.preferences") });
    await expect(dialog).toBeVisible();
    await expect(dialog).toHaveAttribute("aria-modal", "true");
    // The dialog takes the focus after it is drawn; a Tab before that leaves from the opener.
    await expect
      .poll(() => dialog.evaluate((element) => element.contains(document.activeElement)))
      .toBe(true);
    for (let press = 0; press < 3; press += 1) {
      await page.keyboard.press("Tab");
      expect(await dialog.evaluate((element) => element.contains(document.activeElement))).toBe(
        true,
      );
    }
    await page.keyboard.press("Escape");
    await expect(dialog).toBeHidden();
    await expect(opener).toBeFocused();
  });

  test("dsg_10_3_escape_closes_a_notice_that_has_the_focus_after_its_inner_tooltip", async ({
    page,
    t,
  }) => {
    await openFixture(page, "gallery");
    const notices = page.locator("[data-component='notice']");
    await expect(notices).toHaveCount(3);
    await page.getByRole("button", { name: t("screen.preferences") }).focus();
    await page.keyboard.press("Tab");
    await page.keyboard.press("Tab");
    await expect(notices.nth(1).getByRole("button", { name: t("common.close") })).toBeFocused();
    await expect(page.getByRole("tooltip")).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(page.getByRole("tooltip")).toBeHidden();
    await expect(notices).toHaveCount(3);
    await page.keyboard.press("Escape");
    await expect(notices).toHaveCount(2);
    await expect(output(page, "last")).toHaveText("closed warning");
  });
});

test.describe("Escape closes only the innermost layer (NAV-10.2, DSG-5.8)", () => {
  test("nav_10_2_escape_with_a_menu_open_inside_a_dialog_closes_the_menu_then_the_dialog", async ({
    page,
    t,
  }) => {
    await openFixture(page, "layers");
    const opener = page.getByRole("button", { name: t("screen.preferences") });
    await opener.focus();
    await page.keyboard.press("Enter");
    const dialog = page.getByRole("dialog", { name: t("screen.preferences") });
    await expect(dialog).toBeVisible();
    const menuButton = dialog.getByRole("button", { name: t("frame.more") });
    await menuButton.focus();
    await page.keyboard.press("Enter");
    await expect(page.getByRole("menu")).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(page.getByRole("menu")).toBeHidden();
    await expect(dialog).toBeVisible();
    await expect(menuButton).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(dialog).toBeHidden();
    await expect(opener).toBeFocused();
  });

  test("dsg_10_3_the_session_warning_is_an_alertdialog_that_escape_does_not_close", async ({
    page,
    t,
  }) => {
    await openFixture(page, "layers");
    const opener = page.getByRole("button", { name: t("frame.menu.sign_out") });
    await opener.focus();
    await page.keyboard.press("Enter");
    const warning = page.getByRole("alertdialog", {
      name: t("session.ending.minutes", { minutes: { count: 2, shown: "2" } }),
    });
    await expect(warning).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(warning).toBeVisible();
    await warning.getByRole("button", { name: t("common.continue") }).focus();
    await page.keyboard.press("Enter");
    await expect(warning).toBeHidden();
    await expect(opener).toBeFocused();
  });
});

test.describe("everything is reachable without a pointer (NAV-10.6)", () => {
  test("nav_10_6_tab_reaches_every_control_of_the_components_that_can_be_operated", async ({
    page,
  }) => {
    await openFixture(page, "gallery");
    const operable = await page
      .locator("button:not([disabled]), input[type='radio']:checked, a[href]:visible")
      .evaluateAll((nodes) => {
        nodes.forEach((node, index) => node.setAttribute("data-operable", String(index)));
        return nodes.length;
      });
    expect(operable).toBeGreaterThan(5);
    const reached = new Set<string>();
    for (let press = 0; press < operable; press += 1) {
      await page.keyboard.press("Tab");
      reached.add(
        await page.evaluate(() => document.activeElement?.getAttribute("data-operable") ?? ""),
      );
    }
    reached.delete("");
    expect(reached.size).toBe(operable);
  });
});
