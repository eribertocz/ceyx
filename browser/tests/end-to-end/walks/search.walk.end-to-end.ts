// The walk of Search (UXQ-1.1, NAV-21.4): with no text, with results, with none, and failing.
import { expect, walk } from "./walker";

walk("search", async ({ walker, page, t }) => {
  await walker.open({ at: "/?search=", delay: 600 });
  await walker.rest();
  await walker.look("with no text");
  const field = page.getByRole("searchbox", { name: t("frame.search") });
  await field.pressSequentially("bud");
  await expect(page.getByRole("table")).toBeVisible();
  await walker.rest();
  await walker.look("with results");
  await walker.reachEveryControl("with results");
  await field.fill("nothing at all");
  await expect(page.getByText(t("search.empty", { text: "nothing at all" }))).toBeVisible();
  await walker.look("with no result");
  await walker.failsThenRetries(async () => {
    await field.fill("margin");
  }, "POST");
  await expect(page.getByRole("table").getByText("Margin by store")).toBeVisible();
  await expect(field).toHaveValue("margin");
  await page
    .getByRole("table")
    .getByRole("link", { name: /Margin by store/u })
    .click();
  await expect(page.getByRole("heading", { level: 1, name: "Sales" })).toBeVisible();
});
