// The walk of Preferences (UXQ-1.1, NAV-14, NAV-21.15): each choice, the sessions, and a change the
// server refuses, whose choice comes back (UXQ-5.5).
import { expect, walk } from "./walker";

walk("preferences", async ({ walker, page, t }) => {
  await walker.open({ at: "/preferences", delay: 600 });
  await walker.rest();
  await expect(page.getByText(t("preferences.sessions.device.phone"))).toBeVisible();
  await walker.look("as they are");
  await walker.reachEveryControl("as they are");
  const theme = page.getByRole("radiogroup", { name: t("preferences.theme") });
  await theme.getByText(t("preferences.theme.dark")).click();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");
  await expect(page.getByText(t("preferences.saved")).first()).toBeVisible();
  await walker.look("in the dark theme");
  await page.getByRole("combobox", { name: t("preferences.formats") }).click();
  await expect(page.getByRole("listbox").first()).toBeVisible();
  await walker.look("the formats to choose");
  await page.keyboard.press("Escape");
  await walker.refuse("PATCH", "error");
  await theme.getByText(t("preferences.theme.light")).click();
  await expect(page.getByText(t("error.sto_unavailable.title")).first()).toBeVisible();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");
  await walker.look("a choice refused");
  const phone = page
    .getByRole("listitem")
    .filter({ hasText: t("preferences.sessions.device.phone") });
  await phone.getByRole("button", { name: t("preferences.sessions.end") }).click();
  await expect(phone.getByText(t("preferences.sessions.ended"))).toBeVisible();
  await walker.look("a session ended");
  await page
    .getByRole("link", { name: t("screen.home"), exact: true })
    .first()
    .click();
  await expect(page.getByRole("heading", { level: 1, name: t("home.question") })).toBeVisible();
});
