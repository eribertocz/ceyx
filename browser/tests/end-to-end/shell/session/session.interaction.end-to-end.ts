// The session warning in a real browser (ENG-5.7, sign-in test cases 25 to 27): an alert dialog
// that takes the focus, with the time left as text and "Continue", and no popup window (SGN-4.7);
// its text follows the time (NAV-1.6); "Continue" before an idle end asks the capabilities as an
// act and leaves the page as it was (SGN-4.4); before the longest life it goes in the same tab to
// Sign-in with the place, replacing the page (SGN-4.7, SGN-7.3); a warning not answered sends no
// act (SGN-4.8). The server is answered by the test itself.
import { settled } from "../../base_components/gallery";
import { underTheBars } from "../../walks/room";
import { PLACE, type Received, expect, languageOf, openWarning, test } from "./session";

/** The requests for the capabilities that are acts: the Shell asks for them once as it starts. */
function actsOf(received: Received): string[] {
  return received.capabilities.filter((cause) => cause === "act");
}

test("sgn_4_4_sgn_4_7_the_warning_is_an_alert_dialog_that_takes_the_focus_with_continue", async ({
  page,
  context,
  locale,
  t,
}) => {
  const popups: unknown[] = [];
  context.on("page", (opened) => popups.push(opened));
  await openWarning(page, languageOf(locale), 120, "idle");
  const dialog = page.getByRole("alertdialog", {
    name: t("session.ending.minutes", { minutes: { count: 2, shown: "2" } }),
  });
  await expect(dialog).toBeVisible();
  const continueButton = dialog.getByRole("button", { name: t("common.continue") });
  await expect(dialog.getByRole("button")).toHaveCount(1);
  await expect(continueButton).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(dialog).toBeVisible();
  expect(popups).toEqual([]);
  await expect(page.locator("iframe")).toHaveCount(0);
});

test("sgn_4_4_sgn_4_7_continue_before_an_idle_end_asks_the_capabilities_as_an_act_and_closes", async ({
  page,
  locale,
  t,
}) => {
  const received = await openWarning(page, languageOf(locale), 120, "idle");
  const heading = page.locator("main h1");
  const before = await heading.elementHandle();
  await page.getByRole("button", { name: t("common.continue") }).click();
  await expect(page.getByRole("alertdialog")).toHaveCount(0);
  await expect.poll(() => actsOf(received)).toEqual(["act"]);
  expect(new URL(page.url()).pathname + new URL(page.url()).search).toBe(PLACE);
  expect(await heading.evaluate((element, earlier) => element === earlier, before)).toBe(true);
});

test("sgn_4_7_sgn_7_3_continue_before_the_longest_life_goes_to_sign_in_in_the_same_tab", async ({
  page,
  context,
  locale,
  t,
}) => {
  const received = await openWarning(page, languageOf(locale), 120, "longest");
  const entries = await page.evaluate(() => history.length);
  await page.getByRole("button", { name: t("common.continue") }).click();
  await page.waitForURL((url) => url.pathname === "/signin");
  expect(new URL(page.url()).search).toBe(`?place=${encodeURIComponent(PLACE)}`);
  expect(await page.evaluate(() => history.length)).toBe(entries);
  expect(context.pages()).toHaveLength(1);
  expect(actsOf(received)).toEqual([]);
});

test("nav_1_6_the_time_left_follows_the_time_and_stays_at_0", async ({ page, locale, t }) => {
  await page.clock.install();
  const received = await openWarning(page, languageOf(locale), 61, "idle");
  const dialog = page.getByRole("alertdialog");
  await expect(dialog).toHaveAccessibleName(
    t("session.ending.minutes", { minutes: { count: 1, shown: "1" } }),
  );
  await page.clock.runFor(2000);
  await expect(dialog).toHaveAccessibleName(
    t("session.ending.seconds", { seconds: { count: 59, shown: "59" } }),
  );
  await page.clock.runFor(120_000);
  await expect(dialog).toHaveAccessibleName(
    t("session.ending.seconds", { seconds: { count: 0, shown: "0" } }),
  );
  expect(actsOf(received)).toEqual([]);
});

test("sgn_4_7_uxq_1_5_the_warning_stands_over_the_bars_at_every_width", async ({
  page,
  locale,
}) => {
  await openWarning(page, languageOf(locale), 120, "idle");
  for (const width of [390, 640, 800, 1024, 1440]) {
    await page.setViewportSize({ width, height: 900 });
    await settled(page);
    expect(await page.evaluate(underTheBars)).toEqual([]);
  }
});
