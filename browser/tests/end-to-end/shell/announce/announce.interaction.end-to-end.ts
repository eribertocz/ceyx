// The live region of a screen in a real browser (TST-2.5 kind 10): a notice that stays at least
// 10 s and never takes the focus (NAV-6.9, navigation test case 37); the focus on the heading of
// the new screen and the change said once (NAV-6.2); an error said once, in place (ERR-5.6, errors
// test case 10); one notice while the connection is lost, and the requests tried again when it
// returns (ERR-5.4, errors test case 22).
import { expect, openHarness, test } from "./announce";

const REGION = '[aria-live="polite"]';

test("nav_6_9_a_notice_is_in_the_polite_live_region_stays_10_s_and_takes_no_focus", async ({
  page,
  context,
  t,
}) => {
  await page.clock.install();
  await openHarness(page);
  const fail = page.locator('[data-action="fail"]');
  await fail.focus();
  await context.setOffline(true);
  await page.clock.fastForward(10_000);
  await expect(page.locator(REGION)).toHaveCount(1);
  await expect(page.locator(REGION).getByText(t("connection.lost"))).toHaveCount(1);
  await expect(page.getByRole("alert")).toHaveCount(0);
  await expect(fail).toBeFocused();
  await context.setOffline(false);
});

test("nav_6_2_after_a_navigation_the_focus_is_on_the_new_heading_said_once", async ({
  page,
  t,
}) => {
  await openHarness(page);
  await page.locator('[data-action="navigate"]').click();
  const heading = page.getByRole("heading", { name: t("screen.preferences") });
  await expect(heading).toBeFocused();
  await expect(page.locator(REGION).getByText(t("screen.preferences"))).toHaveCount(1);
});

test("err_5_6_an_error_is_announced_once_in_place_and_the_focus_stays", async ({ page, t }) => {
  await openHarness(page);
  const fail = page.locator('[data-action="fail"]');
  await fail.click();
  await fail.click();
  await expect(page.locator(REGION).getByText(t("error.act_unavailable.title"))).toHaveCount(1);
  await expect(fail).toBeFocused();
});

test("err_5_4_one_notice_while_lost_and_requests_tried_again_when_it_returns", async ({
  page,
  context,
  t,
}) => {
  await openHarness(page);
  await context.setOffline(true);
  await expect(page.locator(REGION).getByText(t("connection.lost"))).toHaveCount(1);
  await expect(page.getByRole("main")).toHaveAttribute("data-tries", "0");
  await context.setOffline(false);
  await expect(page.locator(REGION).getByText(t("connection.back"))).toHaveCount(1);
  await expect(page.locator(REGION).getByText(t("connection.lost"))).toHaveCount(0);
  await expect(page.getByRole("main")).toHaveAttribute("data-tries", "1");
});
