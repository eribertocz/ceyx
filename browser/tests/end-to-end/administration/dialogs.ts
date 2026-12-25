// The dialogs of an item opened on the scene "folders" as a person opens them (NAV-19): from the
// menu of a row, or from the toolbar, and, for Move and "Who can view", with a choice made, so that
// the image shows what the act would change (NAV-19.7, NAV-21.7).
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

/** The dialogs of the area People, with the scene they open on. */
export const PEOPLE_DIALOGS = ["sessions", "forget", "reassign"] as const;

/** A dialog of the area People. */
export type PeopleDialogName = (typeof PEOPLE_DIALOGS)[number];

/** Opens the dialog `name` of the area People on its scene, once it is drawn whole. */
export async function openPeopleDialog(
  page: Page,
  t: TextOf,
  name: PeopleDialogName,
): Promise<void> {
  const list = page.getByRole("table", {
    name: t(name === "reassign" ? "admin.people.personal_folders" : "admin.area.people"),
  });
  await list.getByRole("button", { name: t("admin.people.menu", { name: "Ana Ruiz" }) }).click();
  await page.getByRole("menuitem", { name: t(`admin.people.${name}`), exact: true }).click();
  const dialog = page.getByRole(name === "forget" ? "alertdialog" : "dialog");
  await expect(dialog).toBeVisible();
  if (name === "sessions") {
    await expect(dialog.getByText(t("preferences.sessions.device.phone"))).toBeVisible();
  }
  if (name === "reassign") {
    await dialog.getByRole("checkbox", { name: "Luis Peña" }).click();
    await expect(
      dialog.getByRole("button", {
        name: t("admin.people.reassign.confirm", { name: "Luis Peña" }),
      }),
    ).toBeEnabled();
  }
}

/** Shows the activity of Ana Ruiz from the menu of People, as the scene of one person asks. */
export async function openPersonActivity(page: Page, t: TextOf): Promise<void> {
  const list = page.getByRole("table", { name: t("admin.area.people") });
  await list.getByRole("button", { name: t("admin.people.menu", { name: "Ana Ruiz" }) }).click();
  await page.getByRole("menuitem", { name: t("admin.people.activity"), exact: true }).click();
  await expect(page.getByText(t("activity.person", { name: "Ana Ruiz" }))).toBeVisible();
}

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
      // With its text selected: under forced colors a field shows its caret in some runs.
      await page.getByRole("dialog").getByRole("textbox").fill("costs");
      await page.getByRole("dialog").getByRole("textbox").selectText();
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
      await expect(
        page.getByRole("dialog").getByRole("button", { name: t("dialog.move.confirm") }),
      ).toBeEnabled();
      break;
    case "access":
      await choose(page, t, "North region", t("item.access"));
      await page
        .getByRole("dialog")
        .getByRole("button", { name: t("access.remove", { name: "north" }) })
        .click();
      await expect(
        page.getByRole("dialog").getByRole("button", { name: t("dialog.access.confirm") }),
      ).toBeEnabled();
      break;
  }
  await expect(page.getByRole("dialog")).toBeVisible();
}
