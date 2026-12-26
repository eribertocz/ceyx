// The screens of 0.3.0 by keyboard and by pointer in a real browser (TST-2.5 kind 10): the order
// of Tab and the focus on the `h1` of an opened folder (NAV-18.7), Shift+F10 on a row (NAV-18.4),
// Escape in a dialog and the focus back on the menu button (NAV-19.1), the place of an entry
// focused (NAV-16.3), the areas of Administration (NAV-15.2, NAV-15.4, NAV-15.6, NAV-15.8) and the
// filters of one's own activity (NAV-15.7).
import { openPeopleDialog, openPersonActivity } from "./dialogs";
import { expect, openScene, test } from "./screens";

test.use({ timezoneId: "UTC" });

test("nav_18_7_the_h1_takes_the_focus_and_tab_reaches_the_tree_the_toolbar_then_the_list", async ({
  page,
  t,
}) => {
  await openScene(page, "folders", 1440);
  await expect(page.getByRole("heading", { level: 1 })).toBeFocused();
  await expect(page.getByRole("main").locator("[data-item='entry d_budget']")).toBeVisible();
  const order: string[] = [];
  await page.getByRole("tree").getByRole("treeitem", { selected: true }).focus();
  for (let step = 0; step < 12; step += 1) {
    order.push(
      await page.evaluate(() => {
        const focused = document.activeElement;
        return (
          focused?.closest("[data-component]")?.getAttribute("data-component") ??
          focused?.tagName ??
          ""
        );
      }),
    );
    await page.keyboard.press("Tab");
  }
  const tree = order.indexOf("tree");
  const toolbar = order.indexOf("button");
  const list = order.indexOf("list-with-columns");
  expect(tree).toBeLessThan(toolbar);
  expect(toolbar).toBeLessThan(list);
  await expect(page.getByRole("button", { name: t("folders.new_folder") })).toBeVisible();
});

test("nav_18_4_shift_f10_on_a_row_opens_its_menu_and_escape_closes_it", async ({ page, t }) => {
  await openScene(page, "folders", 1440);
  const name = page.getByRole("main").locator("[data-item='entry d_margin']");
  await name.focus();
  await page.keyboard.press("Shift+F10");
  await expect(page.getByRole("menu")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("menu")).toBeHidden();
  await expect(
    page.getByRole("button", { name: t("item.menu", { name: "Margin by store" }) }),
  ).toBeFocused();
});

test("nav_19_1_escape_closes_a_dialog_and_gives_the_focus_back_to_the_menu_button", async ({
  page,
  t,
}) => {
  await openScene(page, "folders", 1440);
  const button = page.getByRole("button", { name: t("item.menu", { name: "Budget review" }) });
  await button.click();
  await page.getByRole("menuitem", { name: t("item.rename"), exact: true }).click();
  await expect(page.getByRole("dialog").getByRole("textbox")).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog")).toBeHidden();
  await expect(button).toBeFocused();
});

test("uxq_1_6_a_field_pressed_as_soon_as_its_dialog_is_in_sight_keeps_the_focus", async ({
  page,
  t,
}) => {
  await openScene(page, "folders", 1440);
  // A person quicker than the first focus of the dialog, which comes some frames after it is drawn.
  await page.evaluate(() => {
    new MutationObserver((_, observer) => {
      const field = document.querySelector<HTMLElement>(".ceyx-dialog input[type='text']");
      if (field !== null) {
        observer.disconnect();
        field.focus();
      }
    }).observe(document.body, { childList: true, subtree: true });
  });
  await page
    .getByRole("button", { name: t("item.menu", { name: "North region" }) })
    .first()
    .click();
  await page.getByRole("menuitem", { name: t("item.access"), exact: true }).click();
  const dialog = page.getByRole("dialog");
  await expect(dialog).toBeVisible();
  // The first focus is given long before the dialog has come in.
  await dialog.evaluate((element) =>
    Promise.allSettled(
      element.getAnimations({ subtree: true }).map((animation) => animation.finished),
    ),
  );
  await expect(dialog.getByRole("textbox", { name: t("access.group") })).toBeFocused();
});

test("nav_16_3_the_place_of_an_entry_has_its_row_first_and_focused", async ({ page }) => {
  await openScene(page, "place", 1440);
  const placed = page.getByRole("main").locator("[data-item='entry d_margin']");
  await expect(placed).toBeFocused();
  await expect(page.getByRole("row").nth(1)).toHaveAttribute("aria-current", "true");
});

test("nav_15_2_the_area_shown_is_the_current_link_of_the_areas", async ({ page, t }) => {
  await openScene(page, "admin-library", 1440);
  const areas = page.getByRole("navigation", { name: t("admin.areas") });
  await expect(areas.getByRole("link", { name: t("admin.area.library") })).toHaveAttribute(
    "aria-current",
    "page",
  );
  await expect(page.getByRole("heading", { level: 2 })).toHaveText(t("admin.area.library"));
});

test("nav_15_7_the_outcome_chosen_reads_the_list_again", async ({ page, t }) => {
  await openScene(page, "activity", 1440);
  await expect(page.getByRole("table").getByText(t("activity.act.rename"))).toBeVisible();
  await page
    .getByRole("radiogroup", { name: t("activity.outcome") })
    .getByText(t("activity.outcome.refused"))
    .click();
  await expect(page.getByText(t("activity.empty"))).toBeVisible();
});

test("nav_15_4_escape_leaves_the_alertdialog_of_forget_open_and_cancel_gives_the_focus_back", async ({
  page,
  t,
}) => {
  await openScene(page, "admin-people", 1440);
  await openPeopleDialog(page, t, "forget");
  await page.keyboard.press("Escape");
  await expect(page.getByRole("alertdialog")).toBeVisible();
  await page
    .getByRole("alertdialog")
    .getByRole("button", { name: t("dialog.cancel") })
    .press("Enter");
  await expect(page.getByRole("alertdialog")).toBeHidden();
  const people = page.getByRole("table", { name: t("admin.area.people") });
  await expect(
    people.getByRole("button", { name: t("admin.people.menu", { name: "Ana Ruiz" }) }),
  ).toBeFocused();
});

test("nav_15_4_escape_clears_the_search_of_reassign_then_leaves_it_then_closes_the_dialog", async ({
  page,
  t,
}) => {
  await openScene(page, "admin-people", 1440);
  await openPeopleDialog(page, t, "reassign");
  const dialog = page.getByRole("dialog");
  const field = dialog.getByRole("searchbox");
  await field.fill("luis");
  await field.press("Enter");
  await expect(dialog.getByRole("checkbox")).toHaveCount(1);
  await page.keyboard.press("Escape");
  await expect(field).toHaveValue("");
  await expect(dialog.getByRole("checkbox")).toHaveCount(3);
  await page.keyboard.press("Escape");
  await expect(field).not.toBeFocused();
  await expect(dialog).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
});

test("nav_15_4_a_session_ended_by_the_keyboard_keeps_the_focus_in_the_list", async ({
  page,
  t,
}) => {
  await openScene(page, "admin-people", 1440);
  await openPeopleDialog(page, t, "sessions");
  const dialog = page.getByRole("dialog");
  await dialog
    .getByRole("button", { name: t("preferences.sessions.end") })
    .first()
    .press("Enter");
  await expect(dialog.getByText(t("preferences.sessions.ended"))).toBeVisible();
  await expect(dialog.getByRole("button", { name: t("preferences.sessions.end") })).toBeFocused();
});

test("nav_15_6_see_activity_shows_one_person_and_show_everyone_shows_all", async ({ page, t }) => {
  await openScene(page, "admin-activity-person", 1440);
  await openPersonActivity(page, t);
  await expect(page).toHaveURL(/\/admin\/activity$/u);
  const table = page.getByRole("table");
  await expect(table.getByText("Ana Ruiz")).toBeVisible();
  await expect(table.getByText("Luis Peña")).toBeHidden();
  await page.getByRole("button", { name: t("activity.person.clear") }).press("Enter");
  await expect(table.getByText("Luis Peña")).toBeVisible();
});

test("nav_15_6_download_hands_a_file_named_by_its_days", async ({ page, t }) => {
  await openScene(page, "admin-activity", 1440);
  const waiting = page.waitForEvent("download");
  await page.getByRole("button", { name: t("admin.activity.download") }).click();
  expect((await waiting).suggestedFilename()).toBe("ceyx-activity-2026-12-18-2026-12-18.ndjson");
});

test("nav_15_8_refresh_keeps_the_focus_and_what_was_read", async ({ page, t }) => {
  await openScene(page, "admin-health", 1440);
  await expect(page.getByText(t("admin.health.reachable"))).toBeVisible();
  const refresh = page.getByRole("button", { name: t("admin.health.refresh") });
  await refresh.press("Enter");
  await expect(refresh).toBeFocused();
  await expect(page.getByText(t("admin.health.reachable"))).toBeVisible();
});
