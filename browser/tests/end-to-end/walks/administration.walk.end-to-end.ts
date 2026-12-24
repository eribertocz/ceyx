// The walks of the areas of Administration (UXQ-1.1, NAV-15, NAV-21.9 to NAV-21.12): each with what
// it lists, its menus and dialogs, empty and failing.
import { PEOPLE_DIALOGS, openPeopleDialog, openPersonActivity } from "../administration/dialogs";
import type { Walker } from "./walker";
import { expect, walk } from "./walker";
import type { TextOf } from "../base_components/gallery";
import type { TextKey } from "../../../src/texts";

/** Opens the area `area` from another one while the server fails, then with one press on Retry. */
async function failing(walker: Walker, t: TextOf, area: TextKey, from: string): Promise<void> {
  await walker.open({ at: from });
  await walker.rest();
  await walker.failsThenRetries(() =>
    walker.page
      .getByRole("navigation", { name: t("admin.areas") })
      .getByRole("link", { name: t(area), exact: true })
      .click(),
  );
}

walk("administration-folders", async ({ walker, page, t }) => {
  await walker.open({ at: "/admin/folders", delay: 600 });
  await walker.rest();
  await expect(page.getByRole("button", { name: "North region", exact: true })).toBeVisible();
  await walker.look("every folder");
  await walker.reachEveryControl("every folder");
  await page.getByRole("button", { name: t("item.menu", { name: "Luis Peña" }) }).click();
  await expect(page.locator("[role='menu']:not([hidden])")).toBeVisible();
  await walker.look("the menu of a personal folder");
  await page.keyboard.press("Escape");
  await page.getByRole("button", { name: "North region", exact: true }).click();
  await expect(page.getByRole("heading", { name: "North region" })).toBeVisible();
  await walker.rest();
  await walker.look("a folder open");
  await walker.open({ at: "/admin/folders", issuers: 3 });
  await walker.rest();
  await walker.look("with several identity providers");
  await failing(walker, t, "admin.area.folders", "/admin/health");
  await expect(page.getByRole("button", { name: "North region", exact: true })).toBeVisible();
});

walk("administration-people", async ({ walker, page, t }) => {
  await walker.open({ at: "/admin/people", scene: "admin-people", delay: 600 });
  await walker.rest();
  await expect(page.getByRole("table")).toHaveCount(2);
  await walker.look("everyone");
  await walker.reachEveryControl("everyone");
  await page
    .getByRole("table", { name: t("admin.area.people") })
    .getByRole("button", { name: t("admin.people.menu", { name: "Ana Ruiz" }) })
    .click();
  await expect(page.locator("[role='menu']:not([hidden])")).toBeVisible();
  await walker.look("the menu of a person");
  await page.keyboard.press("Escape");
  for (const issuers of [1, 3]) {
    await walker.open({ at: "/admin/people", scene: "admin-people", issuers });
    await walker.rest();
    await walker.look(`with ${String(issuers)} identity providers`);
    for (const name of PEOPLE_DIALOGS) {
      await openPeopleDialog(page, t, name);
      await walker.look(`the dialog ${name} with ${String(issuers)} identity providers`);
      await page
        .getByRole(name === "forget" ? "alertdialog" : "dialog")
        .getByRole("button", { name: t(name === "sessions" ? "common.close" : "dialog.cancel") })
        .last()
        .click();
    }
  }
  await failing(walker, t, "admin.area.people", "/admin/health");
  await walker.open({ at: "/admin/people", scene: "admin-people-empty", delay: 600 });
  await walker.rest();
  await expect(page.getByText(t("admin.people.empty"))).toBeVisible();
  await walker.look("no one yet");
});

walk("administration-library", async ({ walker, page, t }) => {
  await walker.open({ at: "/admin/library", delay: 600 });
  await walker.rest();
  await expect(page.getByRole("table")).toBeVisible();
  await walker.look("every entry");
  await walker.reachEveryControl("every entry");
  await page.getByRole("button", { name: t("item.menu", { name: "Cash position" }) }).click();
  await expect(page.locator("[role='menu']:not([hidden])")).toBeVisible();
  await walker.look("the menu of an entry");
  await page.keyboard.press("Escape");
  await page
    .getByRole("radiogroup", { name: t("admin.library.show") })
    .getByText(t("admin.library.trash"))
    .click();
  await expect(page.getByRole("button", { name: /Draft of the plan/u }).first()).toBeVisible();
  await walker.rest();
  await walker.look("the trash bin of everyone");
  await failing(walker, t, "admin.area.library", "/admin/health");
  await expect(page.getByRole("table")).toBeVisible();
});

walk("administration-activity", async ({ walker, page, t }) => {
  await walker.open({ at: "/admin/activity", scene: "admin-activity", delay: 600 });
  await walker.rest();
  await expect(page.getByRole("table")).toBeVisible();
  await walker.look("what everyone did");
  await walker.reachEveryControl("what everyone did");
  await page.getByRole("combobox", { name: t("activity.act") }).click();
  await expect(page.getByRole("listbox").first()).toBeVisible();
  await walker.look("the acts to choose");
  await page.keyboard.press("Escape");
  await page.getByRole("button", { name: t("admin.activity.verify") }).click();
  await expect(page.locator("[data-component='notice']")).toBeVisible();
  await walker.look("the log verified");
  await page
    .getByRole("radiogroup", { name: t("activity.outcome") })
    .getByText(t("activity.outcome.failed"))
    .click();
  await expect(page.getByText(t("activity.empty"))).toBeVisible();
  await walker.look("nothing was done");
  await walker.open({ at: "/admin/people", scene: "admin-people" });
  await walker.rest();
  await openPersonActivity(page, t);
  await walker.rest();
  await walker.look("the activity of one person");
  await failing(walker, t, "admin.area.activity", "/admin/health");
});

walk("administration-health", async ({ walker, page, t }) => {
  await walker.open({ at: "/admin/health", delay: 600 });
  await walker.rest();
  await expect(page.getByText(t("admin.health.well"))).toBeVisible();
  await walker.look("all well");
  await walker.reachEveryControl("all well");
  await page.getByRole("button", { name: t("admin.health.refresh") }).click();
  await walker.rest();
  await walker.open({ at: "/admin/health", scene: "admin-health-trouble", delay: 600 });
  await walker.rest();
  await expect(page.getByRole("article")).toHaveCount(7);
  await walker.look("with trouble");
  await failing(walker, t, "admin.area.health", "/admin/library");
  await expect(page.getByText(t("admin.health.well"))).toBeVisible();
});
