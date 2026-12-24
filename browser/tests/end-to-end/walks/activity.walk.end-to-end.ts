// The walk of one's own activity (UXQ-1.1, NAV-15.7, NAV-21.13): the list, its filters, nothing to
// show and a read that fails.
import { expect, walk } from "./walker";

walk("activity", async ({ walker, page, t }) => {
  await walker.open({ at: "/activity", scene: "activity", delay: 600 });
  await walker.rest();
  await expect(page.getByRole("table")).toBeVisible();
  await walker.look("what one did");
  await walker.reachEveryControl("what one did");
  await page.getByRole("combobox", { name: t("activity.range") }).click();
  await page.getByRole("option", { name: t("activity.range.7_days") }).click();
  await walker.rest();
  await page
    .getByRole("radiogroup", { name: t("activity.outcome") })
    .getByText(t("activity.outcome.refused"))
    .click();
  await expect(page.getByText(t("activity.empty"))).toBeVisible();
  await walker.look("nothing was done");
  await walker.open({ at: "/", scene: "activity" });
  await walker.rest();
  await walker.failsThenRetries(async () => {
    await page.getByRole("button", { name: new RegExp(t("frame.menu.label"), "u") }).click();
    await page.getByRole("menuitem", { name: t("screen.activity") }).click();
  });
  await expect(page.getByRole("table")).toBeVisible();
});
