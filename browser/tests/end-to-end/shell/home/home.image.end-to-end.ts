// The images of Home of 0.3.0 and of the bars of 0.3.0 (TST-2.5 kind 9, FLU-6.4, FLU-6.5):
// Favorites, with none, the results of a search, with none, and the frame with its left bar
// collapsed and expanded and its bottom bar with More open, at 390 px and at 1 440 px, in each
// appearance and language of the matrix. Each is drawn in the language of its own project.
import type { Scene } from "../../administration/scenes";
import { WIDTHS, expect, fitHeight, openScene, test } from "../../administration/screens";

test.use({ timezoneId: "UTC" });

/** The scenes of Home, with what shows they are drawn whole. */
const SCENES: readonly (readonly [Scene, string])[] = [
  ["home", "Margin by store"],
  ["home-empty", ""],
  ["search", "Margin by store"],
  ["search-empty", ""],
];

for (const [scene, shown] of SCENES) {
  for (const width of WIDTHS) {
    test(`nav_17_the_scene_${scene}_at_${String(width)}_px_looks_as_approved`, async ({ page }) => {
      await openScene(page, scene, width);
      if (shown !== "") {
        await expect(page.getByRole("main").getByRole("link", { name: shown })).toBeVisible();
      }
      await page.waitForLoadState("networkidle");
      await fitHeight(page, width);
      await expect(page).toHaveScreenshot(`${scene}-${String(width)}.png`, { fullPage: true });
    });
  }
}

test("nav_16_2_the_left_bar_collapsed_with_its_pinned_items_looks_as_approved", async ({
  page,
  t,
}) => {
  await openScene(page, "home", 1440);
  await page.getByRole("button", { name: t("frame.bar.collapse") }).click();
  await expect(page.getByRole("list", { name: t("frame.pinned") }).getByRole("link")).toHaveCount(
    2,
  );
  await page.mouse.move(0, 0);
  await expect(page).toHaveScreenshot("bar-collapsed-1440.png");
});

test("nav_16_2_more_of_the_bottom_bar_looks_as_approved", async ({ page, t }) => {
  await openScene(page, "home", 390);
  await expect(page.getByRole("main").getByRole("link", { name: "Margin by store" })).toBeVisible();
  await page.getByRole("button", { name: t("frame.more") }).click();
  await expect(page.getByRole("menuitem", { name: "North region" })).toBeVisible();
  await expect(page).toHaveScreenshot("more-390.png");
});
