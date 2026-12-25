/// <reference lib="esnext.disposable" />
/**
 * The scrolling of each long list and each movement keep 60 frames per second on a phone, and a
 * long list keeps at most 200 rows in the page (UXQ-5.3, UXQ-6.2, PRF-1.1; excellence.md test
 * case 17).
 */
import { expect, test, type Locator, type Page } from "@playwright/test";

import { figuresOf } from "./figures";
import { withFixedWork } from "./fixed_work";
import { judge, tellWhatBroke } from "./judge";
import { opened, settled, slowed, traced } from "./phone";
import { LISTS, MOVEMENTS, type LongList, type Movement } from "./screens";
import { SIGNED_OUT } from "./server";
import {
  framesOf,
  inRefreshes,
  lateFrames,
  movedOf,
  together,
  type Frames,
  type Moved,
} from "./trace";

/** The items of a long list. */
const ITEMS = 10_000;

/** How long a list is scrolled, in milliseconds. */
const SCROLLED = 5_000;

/** How fast, in CSS px a second: three windows of a phone each second. */
const SPEED = 2_400;

/** Reads every page of the list `list` of `page`, as someone who presses "Load more" does. */
async function whole(page: Page, list: Locator): Promise<void> {
  const more = list.locator("xpath=following::*[@data-component='load-more'][1]//button");
  while (await more.isVisible()) {
    await more.click();
    await settled(page);
  }
  await expect(list).toHaveAttribute("aria-rowcount", String(ITEMS));
}

/** The figures of `frames`, drawn in `lasted` milliseconds. */
function smoothness(
  frames: Frames,
  lasted: number,
): { late_frames: number; longest_frame: number } {
  return { late_frames: lateFrames(frames, lasted), longest_frame: inRefreshes(frames.longest) };
}

/** Scrolls the list `list` of `page` as far as a phone does in the time: its frames and its rows. */
async function scrolled(
  page: Page,
  { address, place }: LongList,
): Promise<{ readonly frames: Frames; readonly rows: number }> {
  await opened(page, address);
  const list = page.locator("[data-component='list-with-columns']").nth(place);
  await whole(page, list);
  const session = await slowed(page);
  // The page scrolls, and the list with it.
  await list.evaluate((element) => {
    element.scrollIntoView({ block: "start" });
  });
  await settled(page);
  const from = await page.evaluate(() => scrollY);
  const { width, height } = page.viewportSize() ?? { width: 0, height: 0 };
  const events = await traced(page, 0, () =>
    session.send("Input.synthesizeScrollGesture", {
      x: width / 2,
      y: height / 2,
      yDistance: -(SPEED * SCROLLED) / 1_000,
      speed: SPEED,
      // A finger leaves the window of a phone before 5 seconds of one movement: a wheel does not.
      gestureSourceType: "mouse",
    }),
  );
  const to = await page.evaluate(() => scrollY);
  expect(to - from, "the list was scrolled").toBeGreaterThan(SPEED);
  return { frames: framesOf(events), rows: await list.getByRole("row").count() };
}

/**
 * How many times each movement is made, each on the screen opened anew: one has some 12 frames, so
 * that in fewer times a few late ones, which differ from one run to the next, would fail a night.
 */
const TIMES = 20;

/** How long a movement is watched after what starts it, in milliseconds. */
const WATCHED = 1_000;

/** What was drawn of `movement` in `page`, each time it was made. */
async function moved(page: Page, movement: Movement): Promise<Moved> {
  const { width, address, moves, isSignedOut = false, before, start } = movement;
  if (width !== undefined) {
    await page.setViewportSize({ width, height: 844 });
  }
  if (isSignedOut) {
    await page.setExtraHTTPHeaders({ [SIGNED_OUT]: "1" });
  }
  await slowed(page);
  const all: Moved[] = [];
  for (let time = 0; time < TIMES; time += 1) {
    await opened(page, address);
    await before?.(page);
    await settled(page);
    // The first time in a document, Playwright brings its own script, 20 ms of work: before the
    // movement, or it would take a frame of it, which no person loses.
    await page.waitForFunction(() => true);
    const events = await traced(page, WATCHED, async () => {
      await start(page);
      await page.waitForFunction(() => true);
    });
    const one = movedOf(events, moves);
    if (one === undefined) {
      throw new Error(`nothing moved: ${movement.name}`);
    }
    all.push(one);
  }
  return together(all);
}

tellWhatBroke();

for (const list of LISTS) {
  test(`uxq_5_3_uxq_6_2_a_list_of_10_000_items_scrolls_smoothly: ${list.name}`, async ({
    page,
  }) => {
    const { measured, fixedWork } = await withFixedWork(page, () => scrolled(page, list));
    const { frames, rows } = measured;
    judge(figuresOf("scroll", list.name, { ...smoothness(frames, SCROLLED), rows }), {
      fixedWork,
    });
  });
}

for (const movement of MOVEMENTS) {
  test(`uxq_5_3_a_movement_is_smooth: ${movement.name}`, async ({ page }) => {
    const { measured, fixedWork } = await withFixedWork(page, () => moved(page, movement));
    judge(figuresOf("movement", movement.name, smoothness(measured.frames, measured.lasted)), {
      fixedWork,
    });
  });
}
