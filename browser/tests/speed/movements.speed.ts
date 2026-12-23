/// <reference lib="esnext.disposable" />
/**
 * The scrolling of each long list and each movement keep 60 frames per second on a phone, and a
 * long list keeps at most 200 rows in the page (UXQ-5.3, UXQ-6.2, PRF-1.1; excellence.md test
 * case 17).
 */
import { expect, test, type Locator, type Page } from "@playwright/test";

import { figuresOf } from "./figures";
import { judge } from "./judge";
import { opened, settled, slowed, traced } from "./phone";
import { LISTS, MOVEMENTS } from "./screens";
import { framesOf, lateFrames, type Frames } from "./trace";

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
  await expect(list.getByRole("table")).toHaveAttribute("aria-rowcount", String(ITEMS));
}

/** The figures of `frames`, drawn in `lasted` milliseconds. */
function smoothness(
  frames: Frames,
  lasted: number,
): { late_frames: number; longest_frame: number } {
  return { late_frames: lateFrames(frames, lasted), longest_frame: frames.longest };
}

for (const { name, address, place } of LISTS) {
  test(`uxq_5_3_uxq_6_2_a_list_of_10_000_items_scrolls_smoothly: ${name}`, async ({ page }) => {
    await opened(page, address);
    const list = page.locator("[data-component='list-with-columns']").nth(place);
    await whole(page, list);
    const session = await slowed(page);
    const scroller = list.locator(".scroller");
    await scroller.scrollIntoViewIfNeeded();
    const box = await scroller.boundingBox();
    if (box === null) {
      throw new Error("the list is not drawn");
    }
    const events = await traced(page, 0, () =>
      session.send("Input.synthesizeScrollGesture", {
        x: box.x + box.width / 2,
        y: box.y + box.height / 2,
        yDistance: -(SPEED * SCROLLED) / 1_000,
        speed: SPEED,
        // A finger leaves the window of a phone before 5 seconds of one movement: a wheel does not.
        gestureSourceType: "mouse",
      }),
    );
    const top = await scroller.evaluate((element) => element.scrollTop);
    expect(top, "the list was scrolled").toBeGreaterThan(SPEED);
    const rows = await list.getByRole("row").count();
    const frames = framesOf(events);
    judge(figuresOf("scroll", name, { ...smoothness(frames, SCROLLED), rows }));
  });
}

for (const movement of MOVEMENTS) {
  test(`uxq_5_3_a_movement_is_smooth: ${movement.name}`, async ({ page }) => {
    await slowed(page);
    await opened(page, movement.address);
    await movement.before?.(page);
    await settled(page);
    const events = await traced(page, movement.lasts, () => movement.start(page));
    const frames = framesOf(events);
    judge(figuresOf("movement", movement.name, smoothness(frames, movement.lasts)));
  });
}
