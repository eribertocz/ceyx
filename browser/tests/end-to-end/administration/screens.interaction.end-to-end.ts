// The screens of 0.3.0 by keyboard and by pointer in a real browser (TST-2.5 kind 10): the order
// of Tab and the focus on the `h1` of an opened folder (NAV-18.7), Shift+F10 on a row (NAV-18.4),
// Escape in a dialog and the focus back on the menu button (NAV-19.1), the place of an entry
// focused (NAV-16.3), the areas of Administration (NAV-15.2) and the filters of one's own
// activity (NAV-15.7).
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
  await expect(page.getByRole("dialog")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog")).toBeHidden();
  await expect(button).toBeFocused();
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
