// The line of a server that is read-only in a real browser (TST-2.5 kind 10, REL-6.3, REL-6.4):
// two servers, one of which becomes read-only (delivery test case 31); the line that stays in
// sight, pushes the content and covers nothing; and what is typed meanwhile.
import { settled } from "../../base_components/gallery";
import { StreamServer, expect, lineOf, openOn, openReadOnly, test } from "./read_only";

/** The most a screen takes to show the line, in milliseconds. */
const SHOWN_WITHIN = 5000;

test("rel_6_4_test_case_31_the_screens_of_one_of_two_servers_show_it_and_it_goes_by_itself", async ({
  context,
  t,
}) => {
  const [failing, healthy] = [new StreamServer(), new StreamServer()];
  const pages = await Promise.all([context.newPage(), context.newPage(), context.newPage()]);
  const [home, people, other] = pages;
  try {
    await openOn(home, failing, "/");
    await openOn(people, failing, "/admin/people");
    await openOn(other, healthy, "/");
    for (const page of pages) {
      await expect(lineOf(page)).toHaveCount(0);
    }
    failing.become(true);
    for (const page of [home, people]) {
      await expect(lineOf(page)).toHaveText(t("frame.read_only"), { timeout: SHOWN_WITHIN });
      const region = page.locator("[aria-live='polite']");
      await expect(region).toHaveCount(1);
      await expect(region).toHaveText(t("frame.read_only"));
    }
    await expect(lineOf(other)).toHaveCount(0);
    failing.become(false);
    for (const page of [home, people]) {
      await expect(lineOf(page)).toHaveCount(0, { timeout: SHOWN_WITHIN });
    }
    await expect(lineOf(other)).toHaveCount(0);
  } finally {
    failing.stop();
    healthy.stop();
  }
});

for (const width of [390, 834, 1440]) {
  test(`rel_6_3_at_${width}_px_the_line_pushes_the_content_and_stays_in_sight_over_none`, async ({
    page,
  }) => {
    const server = new StreamServer();
    try {
      await page.setViewportSize({ width, height: 500 });
      await openOn(page, server, "/admin/people");
      const table = page.getByRole("table").first();
      await expect(table).toBeVisible();
      await settled(page);
      await page.evaluate(() => {
        scrollTo(0, 120);
      });
      const before = await table.boundingBox();
      server.become(true);
      await expect(lineOf(page)).toBeVisible();
      await settled(page);
      const [line, after] = [await lineOf(page).boundingBox(), await table.boundingBox()];
      const pushed = (after?.y ?? 0) - (before?.y ?? 0);
      expect(pushed).toBeGreaterThanOrEqual(line?.height ?? Infinity);
      const top = await page.getByRole("banner").boundingBox();
      expect(Math.round(top?.y ?? 1)).toBe(0);
      expect((line?.y ?? 0) + (line?.height ?? 0)).toBeLessThanOrEqual(
        (top?.y ?? 0) + (top?.height ?? 0),
      );
      await page.evaluate(() => {
        scrollTo(0, document.documentElement.scrollHeight);
      });
      await expect(lineOf(page)).toBeInViewport({ ratio: 1 });
      server.become(false);
      await expect(lineOf(page)).toHaveCount(0);
    } finally {
      server.stop();
    }
  });
}

test("rel_6_3_nothing_typed_is_lost_and_the_focus_stays_where_it_was", async ({ page, t }) => {
  const server = new StreamServer();
  try {
    await openOn(page, server, "/?search=");
    const field = page.getByRole("searchbox", { name: t("frame.search") });
    await field.pressSequentially("mar");
    server.become(true);
    await expect(lineOf(page)).toBeVisible();
    await expect(field).toBeFocused();
    await field.pressSequentially("gin");
    await expect(field).toHaveValue("margin");
  } finally {
    server.stop();
  }
});

test("rel_6_3_the_line_has_no_control_and_is_no_stop_of_the_keyboard", async ({ page }) => {
  await openReadOnly(page, 1440);
  await expect(lineOf(page).locator("button, a, [tabindex]")).toHaveCount(0);
  await expect(lineOf(page).locator("[data-icon='lock']")).toBeVisible();
});
