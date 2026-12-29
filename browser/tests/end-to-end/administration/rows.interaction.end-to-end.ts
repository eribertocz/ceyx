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

/**
 * Scrolls the page to `top`, and waits until every row in view is drawn: from the header of the list,
 * or its first row, to the lower edge of the window, or its last row, with none missing between. No
 * frame more is waited for, as a frame of a high window takes long where there are no graphics.
 */
async function scrollPage(page: Page, top: number): Promise<void> {
  await page.evaluate(async (to) => {
    scrollTo(0, to);
    const numberOf = (row: Element): number => Number(row.getAttribute("aria-rowindex"));
    const isWhole = (): boolean => {
      const rows = [...document.querySelectorAll("[role='row'][aria-rowindex]")];
      const [first] = rows;
      const last = rows.at(-1);
      if (first === undefined || last === undefined) {
        return false;
      }
      const table = last.closest("[role='table']");
      const head = table?.querySelector(":scope > [role='rowgroup']");
      return (
        (numberOf(first) === 1 ||
          first.getBoundingClientRect().top <= (head?.getBoundingClientRect().bottom ?? 0)) &&
        (last.getBoundingClientRect().bottom >= innerHeight ||
          String(numberOf(last)) === table?.getAttribute("aria-rowcount")) &&
        rows.every((row, index) => numberOf(row) === numberOf(first) + index)
      );
    };
    do {
      await new Promise(requestAnimationFrame);
      await new Promise((resolve) => setTimeout(resolve));
    } while (!isWhole());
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

/**
 * How many rows are drawn after a jump down to the row `row`, each `height` px high, each time some
 * are, until those in view are. Those of the place before are not counted: a slow machine may still
 * be drawing the last of them.
 */
function rowsAfterJump(page: Page, row: number, height: number): Promise<number[]> {
  return page.evaluate(
    async ({ target, top }) => {
      const counts = [0];
      const rowsNow = (): Element[] =>
        [...document.querySelectorAll("[role='row'][aria-rowindex]")].filter(
          (drawn) => Number(drawn.getAttribute("aria-rowindex")) > target / 2,
        );
      const observer = new MutationObserver(() => {
        const count = rowsNow().length;
        if (count !== counts.at(-1)) {
          counts.push(count);
        }
      });
      observer.observe(document.body, { childList: true, subtree: true });
      scrollTo(0, top);
      do {
        await new Promise(requestAnimationFrame);
        await new Promise((resolve) => setTimeout(resolve));
      } while (
        counts.length === 1 ||
        (rowsNow().at(-1)?.getBoundingClientRect().bottom ?? 0) < innerHeight
      );
      observer.disconnect();
      return counts;
    },
    { target: row, top: row * height },
  );
}

test("dsg_10_3_uxq_5_3_a_jump_far_down_fills_the_view_at_one_pace_whatever_moves", async ({
  page,
}) => {
  await openScene(page, "admin-folders-long", 1440);
  await expect(page.getByRole("button", { name: "Folder 0001", exact: true })).toBeVisible();
  const height = await rowHeight(page);
  await scrollPage(page, height * 200);
  // Something small moves for the whole test, as the name of a person that comes late does.
  await page.evaluate(() => {
    document.querySelector("h1")?.animate({ opacity: [0.9, 1] }, { duration: 600_000 });
  });
  const counts = await rowsAfterJump(page, 1000, height);
  const steps = counts.slice(1).map((count, index) => count - (counts[index] ?? 0));
  expect(steps.length).toBeGreaterThan(0);
  // All but the last step draw as many rows as when nothing moves.
  expect(new Set(steps.slice(0, -1))).toEqual(new Set([6]));
});

test("prf_3_26_a_list_is_painted_before_its_first_row_and_the_first_row_comes_alone", async ({
  page,
}) => {
  await page.addInitScript(() => {
    const seen: { paint: number; rows: number }[] = [];
    (globalThis as unknown as { seen: typeof seen }).seen = seen;
    let paint = 0;
    const count = (): void => {
      paint += 1;
      requestAnimationFrame(count);
    };
    requestAnimationFrame(count);
    new MutationObserver(() => {
      const table = document.querySelector("[role='table'][aria-rowcount]");
      const rows = table?.querySelectorAll("[role='row'][aria-rowindex]").length ?? 0;
      if (table !== null && table.ariaBusy !== "true" && rows !== seen.at(-1)?.rows) {
        seen.push({ paint, rows });
      }
    }).observe(document, { childList: true, subtree: true });
  });
  await openScene(page, "admin-folders-long", 1440);
  await expect(page.getByRole("button", { name: "Folder 0009", exact: true })).toBeVisible();
  const seen = await page.evaluate(
    () => (globalThis as unknown as { seen: { paint: number; rows: number }[] }).seen,
  );
  const [list, first] = seen;
  expect([list?.rows, first?.rows]).toEqual([0, 1]);
  expect(first?.paint).toBeGreaterThan(list?.paint ?? Infinity);
});

test("dsg_10_3_every_row_of_a_list_of_2000_is_seen_once_by_scrolling_to_its_end", async ({
  page,
}) => {
  test.setTimeout(LONGEST_SCROLL);
  await openScene(page, "admin-folders-long", 1440);
  await expect(page.getByRole("button", { name: "Folder 0001", exact: true })).toBeVisible();
  const isShort = async (): Promise<void> => {
    expect(await page.locator("[role='row'][aria-rowindex]").count()).toBeLessThan(80);
  };
  // Where the runner has no graphics, WebKit takes half a second to draw the shadow of a panel this
  // high at each step; which rows are seen does not depend on it.
  await adoptStyle(page, ".ceyx-panel { box-shadow: none !important; }");
  const height = await rowHeight(page);
  // The most rows are in the page where the window is highest.
  await page.setViewportSize({ width: 1440, height: 3000 });
  await scrollPage(page, height * 1000);
  await isShort();
  // Without graphics a frame costs WebKit as much as the window is high, and a lower one also needs
  // fewer frames to the end of the list, as the rows drawn ahead fill more of it.
  await page.setViewportSize({ width: 1440, height: 1000 });
  const seen = new Set<number>();
  let top = 0;
  for (;;) {
    await scrollPage(page, top);
    const rows = await rowsInView(page);
    rows.forEach((row) => seen.add(row));
    await isShort();
    const end = await page.evaluate(() => document.documentElement.scrollHeight - innerHeight);
    if (top >= end) {
      break;
    }
    top = Math.min(end, top + height * (rows.length - 1));
  }
  expect(seen.size).toBe(LONG_FOLDERS);
});
