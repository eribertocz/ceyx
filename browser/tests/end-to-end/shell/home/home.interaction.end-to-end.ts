// Home of 0.3.0 and the bars of 0.3.0 by keyboard and by pointer in a real browser (TST-2.5 kind
// 10): Enter in the search field opens the search, Escape on its results opens Home (NAV-17.3); a
// collapsed item of the left bar shows its name as its tooltip on focus (DSG-8.2, NAV-16.2); and
// More of the bottom bar holds the pinned items (NAV-16.2).
import { expect, openScene, test } from "../../administration/screens";

test("nav_17_3_enter_opens_the_search_with_its_spaces_removed", async ({ page, t }) => {
  await openScene(page, "home", 1440);
  const field = page.getByRole("main").getByRole("searchbox", { name: t("search.label") });
  await field.fill("  store ");
  await field.press("Enter");
  await expect(page).toHaveURL(/\/\?search=store$/u);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(t("frame.search"));
});

test("nav_17_3_escape_on_the_results_opens_home", async ({ page, t }) => {
  await openScene(page, "search", 1440);
  const field = page.getByRole("main").getByRole("searchbox", { name: t("search.label") });
  await expect(field).toHaveValue("store");
  await field.press("Escape");
  await expect(field).toHaveValue("");
  await expect(page).toHaveURL(/\/$/u);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(t("home.question"));
});

test("nav_16_2_a_collapsed_item_has_its_name_as_its_tooltip_on_focus", async ({ page, t }) => {
  await openScene(page, "home", 834);
  const folders = page.getByRole("navigation", { name: t("frame.bar.label") }).getByRole("link", {
    name: t("screen.folders"),
  });
  await folders.focus();
  await expect(page.getByRole("tooltip", { name: t("screen.folders") })).toBeVisible();
});

test("nav_16_2_nav_21_2_more_holds_favorites_the_trash_bin_administration_and_the_pinned_items", async ({
  page,
  t,
}) => {
  await openScene(page, "home", 390);
  await page.getByRole("button", { name: t("frame.more") }).click();
  await expect(page.getByRole("menuitem")).toHaveText([
    t("home.favorites"),
    t("screen.trash"),
    t("screen.administration"),
    "Budget review",
    "North region",
  ]);
});
