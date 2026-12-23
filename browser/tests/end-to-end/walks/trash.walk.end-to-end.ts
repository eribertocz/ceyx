// The walk of the Trash bin (UXQ-1.1, NAV-20, NAV-21.8): what is in it, recovering, empty, failing.
import { expect, walk } from "./walker";

walk("trash", async ({ walker, page, t }) => {
  await walker.open({ at: "/trash", scene: "folders", delay: 600 });
  await walker.rest();
  await expect(page.getByRole("table").first()).toBeVisible();
  await walker.look("with items");
  await walker.reachEveryControl("with items");
  const row = page.getByRole("row").filter({ hasText: "Draft of the plan" });
  await row.getByRole("button", { name: t("item.recover") }).click();
  await expect(page.locator("[data-part='act']")).toContainText(
    t("trash.recovered", { name: "Draft of the plan" }),
  );
  await walker.look("an item recovered");
  await page.locator("[data-part='act']").getByRole("link").click();
  await expect(page.getByRole("heading", { level: 1, name: "Sales" })).toBeVisible();
  await walker.failsThenRetries(() =>
    page
      .getByRole("main")
      .getByRole("link", { name: t("screen.trash") })
      .first()
      .click(),
  );
  await expect(page.getByRole("table").first()).toBeVisible();
  await walker.open({ at: "/trash", scene: "trash-empty", delay: 600 });
  await walker.rest();
  await expect(page.getByText(t("trash.empty"))).toBeVisible();
  await walker.look("empty");
});
