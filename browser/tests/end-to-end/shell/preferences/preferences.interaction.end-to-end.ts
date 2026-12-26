// The Preferences screen in a real browser (ENG-5.7, NAV-14): a change of language applies without
// a reload and "Saved" is announced once (NAV-14.4, DSG-9.2, navigation-preferences test case 4); a
// change the server refuses is undone with an error notice in its card (test case 5); "End session"
// on the phone (NAV-14.5, test case 6); the rows and the index at 390 px and at 1 024 px (NAV-14.3,
// NAV-14.6, test case 7); and the column of at most 760 px (NAV-14.1).
import { catalogOf } from "../../../../src/texts";
import { settled } from "../../base_components/gallery";
import { expect, handleOf, openPreferences, test } from "./preferences";

test.use({ timezoneId: "UTC" });

const SPANISH = catalogOf("es").texts;
const ENGLISH = catalogOf("en").texts;

test("nav_14_4_dsg_9_2_language_changed_to_espanol_without_a_reload_and_saved_announced_once", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  const sent = await openPreferences(page, { language: "en" });
  await page.evaluate(() => {
    Object.assign(window, { notReloaded: true });
  });
  await page
    .getByRole("radiogroup", { name: ENGLISH["preferences.language"] })
    .getByText(SPANISH["language.es"])
    .click();
  const main = page.getByRole("main");
  await expect(main.getByRole("heading", { level: 1 })).toHaveText(SPANISH["screen.preferences"]);
  await expect(page.locator("html")).toHaveAttribute("lang", "es");
  const region = main.locator('[aria-live="polite"]');
  await expect(region).toHaveText(SPANISH["preferences.saved"]);
  await expect(region.getByText(SPANISH["preferences.saved"], { exact: true })).toHaveCount(1);
  await expect(main.locator(".ceyx-head .ceyx-chip")).toHaveText(SPANISH["preferences.saved"]);
  expect(await page.evaluate(() => "notReloaded" in window)).toBe(true);
  expect(sent.changes).toHaveLength(1);
});

test("nav_14_4_a_change_the_server_refuses_is_undone_with_an_error_notice_in_its_card", async ({
  page,
  t,
}) => {
  const sent = await openPreferences(page, { theme: "light" }, "refused");
  const theme = page.getByRole("radiogroup", { name: t("preferences.theme") });
  await theme.getByText(t("preferences.theme.dark")).click();
  const card = page.locator("section").filter({ has: theme });
  await expect(card.getByText(t("error.person_preference_invalid.title"))).toBeVisible();
  await expect(theme.getByRole("radio", { name: t("preferences.theme.light") })).toBeChecked();
  await expect(page.locator("html")).toHaveAttribute("data-theme", /light/u);
  expect(sent.changes).toHaveLength(1);
});

test("nav_14_5_end_session_on_the_phone_leaves_session_ended_and_the_current_row_has_no_button", async ({
  page,
  t,
}) => {
  const sent = await openPreferences(page);
  const sessions = page.locator("section").filter({
    has: page.getByRole("heading", { name: t("preferences.sessions") }),
  });
  const rows = sessions.getByRole("listitem");
  await expect(rows).toHaveCount(3);
  await rows
    .nth(1)
    .getByRole("button", { name: t("preferences.sessions.end") })
    .click();
  await expect(rows.nth(1)).toContainText(t("preferences.sessions.ended"));
  await expect(rows.nth(1).getByRole("button")).toHaveCount(0);
  await expect(rows.nth(0).getByRole("button")).toHaveCount(0);
  await expect(rows.nth(0)).toContainText(t("preferences.sessions.current"));
  expect(sent.ended).toEqual([handleOf("b")]);
});

test("nav_14_3_nav_14_6_at_390_px_each_control_under_its_label_at_full_width_and_no_index", async ({
  page,
  t,
}) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await openPreferences(page);
  await expect(page.getByRole("navigation", { name: t("preferences.sections") })).toHaveCount(0);
  // DSG-10.6 draws each one as a Segmented control or, when its options do not fit (Density in
  // English, both in Spanish), as a Select.
  for (const name of ["preferences.density", "preferences.high_contrast"] as const) {
    const select = page.getByRole("combobox", { name: t(name) });
    const segmented = page.getByRole("radiogroup", { name: t(name) });
    const control = select.or(segmented.locator(".ceyx-segments"));
    const row = page.locator(".row").filter({ has: select.or(segmented) });
    const label = await row.getByText(t(name), { exact: true }).boundingBox();
    const box = await control.boundingBox();
    expect((box?.y ?? 0) > (label?.y ?? 0)).toBe(true);
    expect(box?.width).toBe((await row.boundingBox())?.width);
  }
});

test("nav_14_3_nav_14_6_with_room_the_control_at_the_end_of_its_row_and_the_index_at_the_start", async ({
  page,
  t,
}) => {
  await page.setViewportSize({ width: 1024, height: 800 });
  await openPreferences(page);
  const index = page.getByRole("navigation", { name: t("preferences.sections") });
  await expect(index.getByRole("link")).toHaveText([
    t("preferences.section.language"),
    t("preferences.section.appearance"),
    t("preferences.sessions"),
  ]);
  await expect(index.getByRole("link").first()).toHaveAttribute("aria-current", "true");
  // Beside its control the hint would take more than two lines at 1 024 px, where the bar and the index are.
  await page.setViewportSize({ width: 1440, height: 800 });
  await settled(page);
  const row = page.locator(".row").filter({ hasText: t("preferences.high_contrast") });
  const label = await row
    .getByText(t("preferences.high_contrast"), { exact: true })
    .first()
    .boundingBox();
  const control = await row
    .getByRole("combobox")
    .or(row.locator(".ceyx-segmented .ceyx-segments"))
    .boundingBox();
  expect((control?.x ?? 0) > (label?.x ?? 0) + (label?.width ?? 0)).toBe(true);
  await page.setViewportSize({ width: 1024, height: 800 });
  await settled(page);
  const column = await page.locator(".column").boundingBox();
  expect(((await index.boundingBox())?.x ?? 0) < (column?.x ?? 0)).toBe(true);
  await index.getByRole("link", { name: t("preferences.sessions") }).click();
  await expect(index.getByRole("link", { name: t("preferences.sessions") })).toHaveAttribute(
    "aria-current",
    "true",
  );
});

test("nav_14_1_the_column_is_at_most_760_px_wide", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await openPreferences(page);
  expect((await page.locator(".column").boundingBox())?.width).toBe(760);
});

test("nav_21_15_the_test_case_15_the_arrows_choose_a_theme_that_changes_at_once", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await openPreferences(page, { language: "en" });
  const themes = page.getByRole("radiogroup", { name: ENGLISH["preferences.theme"] });
  const theme = (name: "light" | "dark") =>
    themes.getByRole("radio", { name: ENGLISH[`preferences.theme.${name}`] });
  await theme("light").focus();
  await page.keyboard.press("Space");
  await expect(theme("light")).toBeChecked();
  await expect(page.locator("html")).toHaveAttribute("data-theme", /light$/u);
  await page.keyboard.press("ArrowRight");
  await expect(theme("dark")).toBeFocused();
  await expect(theme("dark")).toBeChecked();
  await expect(page.locator("html")).toHaveAttribute("data-theme", /dark$/u);
});
