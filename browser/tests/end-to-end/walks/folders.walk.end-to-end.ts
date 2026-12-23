// The walk of Folders (UXQ-1.1, NAV-18, NAV-19): the tree, the list and the cards of a folder, its
// menus, each dialog of an item, an empty folder and a read that fails.
import { DIALOGS, openDialog } from "../administration/dialogs";
import { expect, walk } from "./walker";

walk("folders", async ({ walker, page, t }) => {
  await walker.open({ at: "/folders", scene: "folders", delay: 600 });
  await walker.rest();
  await walker.look("the top level");
  await walker.open({ at: "/folders/f_sales", scene: "folders", delay: 600, width: 390 });
  await walker.rest();
  await walker.lookHere("a folder on a phone");
  await walker.open({ at: "/folders/f_sales", scene: "folders", delay: 600 });
  await walker.rest();
  const row = page.getByRole("button", { name: t("item.menu", { name: "Budget review" }) });
  await expect(row).toBeVisible();
  await walker.look("a folder as a list");
  await walker.reachEveryControl("a folder as a list");
  await row.click();
  await expect(page.locator("[role='menu']:not([hidden])")).toBeVisible();
  await walker.look("the menu of a dashboard");
  await page.keyboard.press("Escape");
  await page.getByRole("button", { name: t("item.menu", { name: "North region" }) }).click();
  await expect(page.locator("[role='menu']:not([hidden])")).toBeVisible();
  await walker.look("the menu of a folder");
  await page.keyboard.press("Escape");
  await page
    .getByRole("radiogroup", { name: t("folders.view") })
    .getByText(t("folders.view.cards"))
    .click();
  await expect(page.getByRole("article").first()).toBeVisible();
  await walker.look("a folder as cards");
  await page
    .getByRole("radiogroup", { name: t("folders.view") })
    .getByText(t("folders.view.list"))
    .click();

  for (const name of DIALOGS) {
    await openDialog(page, t, name);
    await walker.look(`the dialog ${name}`);
    await page
      .getByRole("dialog")
      .getByRole("button", { name: t("dialog.cancel") })
      .click();
    await expect(page.getByRole("dialog")).toBeHidden();
  }

  await row.click();
  await page.getByRole("menuitem", { name: t("item.endorse.remove") }).click();
  await expect(page.locator("[data-part='act']")).toContainText(
    t("item.endorse.removed", { name: "Budget review" }),
  );
  await walker.look("the reviewed mark removed");

  await page
    .getByRole("table")
    .getByRole("link", { name: /South region/u })
    .click();
  await expect(page.getByText(t("folders.empty"))).toBeVisible();
  await walker.rest();
  await walker.look("an empty folder");
  await walker.failsThenRetries(() =>
    page
      .getByRole("tree")
      .getByRole("treeitem", { name: /North region/u })
      .click(),
  );
  await expect(page.getByRole("heading", { level: 1, name: "North region" })).toBeVisible();

  await walker.open({ at: "/folders/f_sales?item=d_margin", scene: "folders" });
  await walker.rest();
  await walker.look("the place of a dashboard");
  await page
    .getByRole("link", { name: t("screen.home"), exact: true })
    .first()
    .click();
  await expect(page.getByRole("heading", { level: 1, name: t("home.question") })).toBeVisible();
});
