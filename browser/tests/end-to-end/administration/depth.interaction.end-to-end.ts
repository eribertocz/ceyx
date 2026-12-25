// What the navigation of 0.4.0 does in a real browser and no page without a window can show
// (navigation-depth test cases 4, 9 and 10): Back leaves Search however much was typed, the act of
// a row of the Trash bin is a Button or its icon by the room there is, and the areas scroll
// sideways by themselves on a phone.
import { boxesOf } from "./measures";
import { expect, openScene, test } from "./screens";

test("nav_21_4_the_test_case_4_back_leaves_search_whatever_was_typed", async ({ page, t }) => {
  await openScene(page, "home", 1440);
  const field = page.getByRole("searchbox");
  await field.fill("st");
  await field.press("Enter");
  const heading = page.getByRole("heading", { level: 1, name: t("frame.search") });
  await expect(heading).toBeVisible();
  const search = page.getByRole("main").getByRole("searchbox");
  await search.pressSequentially("ore");
  await expect(search).toHaveValue("store");
  await expect.poll(() => new URL(page.url()).searchParams.get("search")).toBe("store");
  await expect(page.locator("mark").first()).toHaveText(/^store$/iu);
  await page.goBack();
  await expect(heading).toBeHidden();
  await expect(page.locator(".ceyx-hero")).toBeVisible();
});

test("nav_21_8_the_test_case_9_recover_is_a_button_with_its_text_and_an_icon_on_a_phone", async ({
  page,
  t,
}) => {
  await openScene(page, "trash", 1440);
  const recover = page
    .getByRole("main")
    .getByRole("button", { name: t("admin.library.recover") })
    .first();
  await expect(recover).toHaveText(t("admin.library.recover"));
  await openScene(page, "trash", 390);
  await expect(recover).toBeVisible();
  const [box] = await boxesOf(recover);
  expect(box?.width).toBe(box?.height);
  await expect(recover.locator(".icon")).toHaveCount(1);
});

test("nav_21_9_the_test_case_10_the_areas_scroll_sideways_and_the_page_does_not", async ({
  page,
  t,
}) => {
  await openScene(page, "admin-health", 390);
  const tabs = page.getByRole("navigation", { name: t("admin.areas") });
  const line = tabs.getByRole("list");
  const open = tabs.getByRole("link", { name: t("admin.area.health") });
  await expect(open).toHaveAttribute("aria-current", "page");
  const { scrolls, page: isPageWider } = await line.evaluate((each) => ({
    scrolls: each.scrollWidth > each.clientWidth && each.scrollLeft > 0,
    page: document.documentElement.scrollWidth > innerWidth,
  }));
  expect(scrolls).toBe(true);
  expect(isPageWider).toBe(false);
  const [[link], [room]] = [await boxesOf(open), await boxesOf(line)];
  expect(link?.left).toBeGreaterThanOrEqual(room?.left ?? 0);
  expect(link?.right).toBeLessThanOrEqual((room?.right ?? 0) + 0.5);
});

test("nav_19_4_the_dialog_of_tags_opens_with_the_focus_on_its_field", async ({ page, t }) => {
  await openScene(page, "folders", 1440);
  await page.getByRole("button", { name: t("item.menu", { name: "Budget review" }) }).click();
  await page.getByRole("menuitem", { name: t("item.tags"), exact: true }).click();
  await expect(page.getByRole("dialog").getByRole("textbox")).toBeFocused();
});
