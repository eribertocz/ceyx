// The walk of the notice screen "Not found" (UXQ-1.1, NAV-1.3), and of the way out of it.
import { expect, walk } from "./walker";

walk("not-found", async ({ walker, page, t }) => {
  await walker.open({ at: "/nowhere", delay: 600 });
  await walker.rest();
  await walker.look("an address of nothing");
  await walker.reachEveryControl("an address of nothing");
  await page.getByRole("link", { name: t("notice.go_home") }).click();
  await expect(page.getByRole("heading", { level: 1, name: t("home.question") })).toBeVisible();
});
