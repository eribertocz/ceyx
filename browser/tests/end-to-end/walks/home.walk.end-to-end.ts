// The walk of Home (UXQ-1.1, NAV-21.3) and of the frame around every screen (NAV-21.1, NAV-21.2):
// the hero, the favorites, the bars, the person's menu and the notices.
import { expect, walk } from "./walker";

walk("home", async ({ walker, page, t }) => {
  await walker.open({ at: "/", delay: 600 });
  await walker.rest();
  await expect(page.getByRole("article")).toHaveCount(5);
  await walker.look("ready");
  await walker.reachEveryControl("ready");

  await page.getByRole("button", { name: t("item.menu", { name: "Budget review" }) }).click();
  await expect(page.locator("[role='menu']:not([hidden])")).toBeVisible();
  await walker.look("the menu of a dashboard");
  await page.keyboard.press("Escape");
  await page.getByRole("button", { name: t("item.menu", { name: "Sales" }) }).click();
  await expect(page.locator("[role='menu']:not([hidden])")).toBeVisible();
  await walker.look("the menu of a folder");
  await page.keyboard.press("Escape");

  await page
    .getByRole("article", { name: "Margin by store" })
    .getByRole("button", { name: t("item.favorite.remove") })
    .click();
  await expect(page.getByRole("article")).toHaveCount(4);
  await walker.look("a favorite removed");

  const bar = page.getByRole("navigation", { name: t("frame.bar.label") });
  await bar.getByRole("button", { name: t("frame.bar.collapse") }).click();
  await walker.look("the bar contracted");
  await bar.getByRole("button", { name: t("frame.bar.expand") }).click();

  await page.getByRole("button", { name: new RegExp(t("frame.menu.label"), "u") }).click();
  await expect(page.locator("[role='menu']:not([hidden])")).toBeVisible();
  await walker.look("the menu of the person");
  await page.getByRole("menuitem", { name: t("frame.menu.shortcuts") }).click();
  await expect(page.getByRole("dialog")).toBeVisible();
  await walker.look("the shortcuts");
  await page.keyboard.press("Escape");

  await walker.loseConnection();
  await expect(page.getByText(t("connection.lost"))).toBeVisible();
  await walker.look("the connection lost");
  await walker.findConnection();
  await expect(page.getByText(t("connection.back"))).toBeVisible();
  await walker.look("the connection back");
  await page
    .locator("[data-component='notice']")
    .filter({ hasText: t("connection.back") })
    .getByRole("button", { name: t("common.close") })
    .click();

  await walker.open({ at: "/", scene: "home-empty", delay: 600 });
  await walker.rest();
  await expect(page.getByText(t("home.favorites.empty"))).toBeVisible();
  await walker.look("without favorites");

  await walker.open({ at: "/folders" });
  await walker.rest();
  await walker.failsThenRetries(() =>
    bar.getByRole("link", { name: t("screen.home"), exact: true }).click(),
  );
  await expect(page.getByRole("article").first()).toBeVisible();

  await walker.open({ at: "/", is: ["development"] });
  await walker.rest();
  await walker.look("in development mode");
  await walker.open({ at: "/", is: ["development", "read-only"] });
  await walker.rest();
  await expect(page.locator("[data-component='read-only']")).toBeVisible();
  await walker.look("read-only");
  await walker.reachEveryControl("read-only");

  await walker.open({ at: "/", width: 390 });
  await walker.rest();
  await walker.reachEveryControl("on a phone");
  await page.getByRole("button", { name: t("frame.more") }).click();
  await expect(page.locator("[role='menu']:not([hidden])")).toBeVisible();
  await walker.lookHere("More on a phone");
  await page.getByRole("menuitem", { name: t("screen.trash") }).click();
  await expect(page.getByRole("heading", { level: 1, name: t("screen.trash") })).toBeVisible();
});
