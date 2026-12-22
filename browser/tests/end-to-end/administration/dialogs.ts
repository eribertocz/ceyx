// The dialogs of an item opened on the scene "folders" as a person opens them (NAV-19): from the
// menu of a row, or from the toolbar, and, for Move and "Who can view", checked once, so that the
// image shows what the act would change (NAV-19.7).
import type { Page } from "@playwright/test";

import type { TextOf } from "../base_components/gallery";
import { expect } from "./screens";

/** A dialog of the reference images. */
export const DIALOGS = [
  "new-folder",
  "rename",
  "tags",
  "move",
  "access",
  "delete",
  "import",
] as const;

/** A dialog of the reference images. */
export type DialogName = (typeof DIALOGS)[number];

/** Chooses `act` in the menu of the row `name`. */
async function choose(page: Page, t: TextOf, name: string, act: string): Promise<void> {
  await page.getByRole("button", { name: t("item.menu", { name }) }).click();
  await page.getByRole("menuitem", { name: act, exact: true }).click();
}

/** Opens the dialog `name` on the scene "folders", once it is drawn whole. */
export async function openDialog(page: Page, t: TextOf, name: DialogName): Promise<void> {
  await expect(page.getByRole("main").getByText("Budget review").first()).toBeVisible();
  switch (name) {
    case "new-folder":
      await page.getByRole("button", { name: t("folders.new_folder") }).click();
      break;
    case "import":
      await page.getByRole("button", { name: t("folders.import") }).click();
      break;
    case "rename":
      await choose(page, t, "Budget review", t("item.rename"));
      break;
    case "tags":
      await choose(page, t, "Budget review", t("item.tags"));
      break;
    case "delete":
      await choose(page, t, "North region", t("item.delete"));
      break;
    case "move":
      await choose(page, t, "Budget review", t("item.move"));
      await page
        .getByRole("dialog")
        .getByRole("treeitem", { name: /^Mariana Rojas/ })
        .click();
      await page
        .getByRole("dialog")
        .getByRole("button", { name: t("dialog.move.check") })
        .click();
      await expect(
        page.getByRole("dialog").getByRole("button", { name: t("dialog.move.confirm") }),
      ).toBeVisible();
      break;
    case "access":
      await choose(page, t, "North region", t("item.access"));
      await page
        .getByRole("dialog")
        .getByRole("button", { name: t("dialog.access.check") })
        .click();
      await expect(
        page.getByRole("dialog").getByRole("button", { name: t("dialog.access.confirm") }),
      ).toBeVisible();
      break;
  }
  await expect(page.getByRole("dialog")).toBeVisible();
}
