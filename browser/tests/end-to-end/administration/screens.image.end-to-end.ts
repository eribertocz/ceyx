// The images of the screens of 0.3.0 (TST-2.5 kind 9, FLU-6.4, FLU-6.5): Folders, its place of an
// entry, the Trash bin, the areas Folders and Library of Administration, one's own activity, and
// every dialog of an item, at 390 px and at 1 440 px, in each appearance and language of the
// matrix, compared pixel for pixel with the image CI drew (TST-2.7). Each is drawn in the language
// of its own project, from its own screen.
import type { TextOf } from "../base_components/gallery";
import { DIALOGS, openDialog } from "./dialogs";
import type { Scene } from "./scenes";
import { WIDTHS, expect, fitHeight, openScene, test } from "./screens";

test.use({ timezoneId: "UTC" });

/** The scenes of this file, with what shows they are drawn whole, in the language of the test. */
const SCENES: readonly (readonly [Scene, (t: TextOf) => string])[] = [
  ["folders", () => "Budget review"],
  ["folders-top", () => "Andina Retail"],
  ["folders-empty", (t) => t("folders.empty")],
  ["folders-failed", (t) => t("connection.lost")],
  ["place", () => "Margin by store"],
  ["trash", () => "Second quarter"],
  ["trash-empty", (t) => t("trash.empty")],
  ["admin-folders", () => "Andina Retail"],
  ["admin-library", () => "Weekly report"],
  ["activity", (t) => t("activity.act.rename")],
];

for (const [scene, shown] of SCENES) {
  for (const width of WIDTHS) {
    test(`nav_18_nav_20_nav_15_the_scene_${scene}_at_${String(width)}_px_looks_as_approved`, async ({
      page,
      t,
    }) => {
      await openScene(page, scene, width);
      await expect(
        page.getByRole("main").getByText(shown(t), { exact: true }).last(),
      ).toBeVisible();
      await page.waitForLoadState("networkidle");
      await fitHeight(page, width);
      await expect(page).toHaveScreenshot(`${scene}-${String(width)}.png`, { fullPage: true });
    });
  }
}

for (const dialog of DIALOGS) {
  for (const width of WIDTHS) {
    test(`nav_19_the_dialog_${dialog}_at_${String(width)}_px_looks_as_approved`, async ({
      page,
      t,
    }) => {
      await openScene(page, "folders", width);
      await openDialog(page, t, dialog);
      if (dialog === "new-folder") {
        // Forced colors draw the caret of an empty field over `caret: "hide"`, on some runs
        // only; a name typed and selected, as the rename dialog shows it, draws no caret.
        await page.getByRole("dialog").getByRole("textbox").fill("Third quarter");
        await page.getByRole("dialog").getByRole("textbox").selectText();
      }
      await page.mouse.move(0, 0);
      await expect(page).toHaveScreenshot(`dialog-${dialog}-${String(width)}.png`);
    });
  }
}
