// The rows of a long List with columns in a real browser, whose rows have a height (DSG-10.3,
// DSG-11.2): what scrolls is what is drawn, so that a person who scrolls sees every row, also with
// the text of the browser enlarged.
import type { Page } from "@playwright/test";

import { LONG_FOLDERS } from "./scenes";
import { expect, openScene, test } from "./screens";
import { adoptStyle } from "../base_components/gallery";

/** How long the scroll to the end may take where the runner has no graphics, in milliseconds. */
const LONGEST_SCROLL = 240_000;

/** The numbers of the rows wholly in the view under the header of the list, from 1. */
function rowsInView(page: Page): Promise<number[]> {
  return page.evaluate(() => {
    const [head] = document.querySelectorAll("[role='table'] > [role='rowgroup']");
    const top = head?.getBoundingClientRect().bottom ?? 0;
    return [...document.querySelectorAll("[role='row'][aria-rowindex]")]
      .filter((row) => {
        const { top: start, bottom } = row.getBoundingClientRect();
        return start >= top - 1 && bottom <= innerHeight + 1;
      })
      .map((row) => Number(row.getAttribute("aria-rowindex")));
  });
}

/** Scrolls the page to `top`, and waits until every row in view is drawn. */
async function scrollPage(page: Page, top: number): Promise<void> {
  await page.evaluate(async (to) => {
    scrollTo(0, to);
    for (let frame = 0; frame < 10; frame += 1) {
      await new Promise(requestAnimationFrame);
      await new Promise((resolve) => setTimeout(resolve));
    }
  }, top);
}

/** The height of a row, in CSS px. */
function rowHeight(page: Page): Promise<number> {
  return page
    .locator("[role='row'][aria-rowindex]")
    .nth(1)
    .evaluate((row) => row.getBoundingClientRect().height);
}

for (const size of ["100%", "200%"]) {
  test(`dsg_10_3_scrolled_by_one_row_the_next_is_the_first_in_view_with_the_text_at_${size}`, async ({
    page,
  }) => {
    test.slow();
    await openScene(page, "admin-folders-long", 1440);
    await expect(page.getByRole("button", { name: "Folder 0001", exact: true })).toBeVisible();
    await page.evaluate((fontSize) => (document.documentElement.style.fontSize = fontSize), size);
    // The page may still be opening, and starts at its top; and a slow machine draws the rows late.
    let height = 0;
    let first = 0;
    await expect(async () => {
      height = await rowHeight(page);
      await scrollPage(page, height * 20);
      [first = 0] = await rowsInView(page);
      expect(first).toBeGreaterThan(15);
    }).toPass();
    for (const step of [1, 2, 10]) {
      await scrollPage(page, height * (20 + step));
      await expect.poll(async () => (await rowsInView(page))[0]).toBe(first + step);
    }
  });
}

test("dsg_10_3_every_row_of_a_list_of_2000_is_seen_once_by_scrolling_to_its_end", async ({
  page,
}) => {
  test.setTimeout(LONGEST_SCROLL);
  await openScene(page, "admin-folders-long", 1440);
  await expect(page.getByRole("button", { name: "Folder 0001", exact: true })).toBeVisible();
  // A high window, to come to the end in few steps.
  await page.setViewportSize({ width: 1440, height: 3000 });
  // Where the runner has no graphics, WebKit takes half a second to draw the shadow of a panel this
  // high at each step; which rows are seen does not depend on it.
  await adoptStyle(page, ".ceyx-panel { box-shadow: none !important; }");
  const height = await rowHeight(page);
  const seen = new Set<number>();
  let top = 0;
  for (;;) {
    await scrollPage(page, top);
    const rows = await rowsInView(page);
    rows.forEach((row) => seen.add(row));
    expect(await page.locator("[role='row'][aria-rowindex]").count()).toBeLessThan(80);
    const end = await page.evaluate(() => document.documentElement.scrollHeight - innerHeight);
    if (top >= end) {
      break;
    }
    top = Math.min(end, top + height * (rows.length - 1));
  }
  expect(seen.size).toBe(LONG_FOLDERS);
});
