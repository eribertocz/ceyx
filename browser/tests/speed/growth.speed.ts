/// <reference lib="esnext.disposable" />
/**
 * A screen does not grow with time (UXQ-6.2; excellence.md test case 20): after it was opened,
 * used and left 50 times in one window, no element that left the page is held, and the memory,
 * without the code the engine compiled, is at most 10 % above that after the 5th time. The whole
 * memory after the 50th is a record.
 */
import { test, type CDPSession, type Page } from "@playwright/test";

import { controlOf, controlsOf } from "./controls";
import { figuresOf } from "./figures";
import { heapOf, type Memory } from "./heap";
import { judge } from "./judge";
import { opened, settled } from "./phone";
import { measuredLine, memoryRecord, publishedRecords, recordVerdict } from "./records";
import { SCREENS } from "./screens";

/** How many times each screen is walked. */
const WALKS = 50;

/** The walk whose memory the last is compared with. */
const FIRST_KEPT = 5;

/** The type of a node that is an element (DOM, `Node.ELEMENT_NODE`). */
const ELEMENT = 1;

/**
 * How many times what nothing holds is let go before the memory is read. For about a second after
 * a screen is left its last work still holds it; the value no longer moves from the fourth on.
 */
const COLLECTIONS = 5;

/** The time between two of them, in milliseconds. */
const APART = 300;

/** The memory of `page` once what nothing holds was let go. */
async function memory(page: Page, session: CDPSession): Promise<Memory> {
  for (let collection = 0; collection < COLLECTIONS; collection += 1) {
    await page.waitForTimeout(APART);
    await session.send("HeapProfiler.collectGarbage");
  }
  return heapOf(session);
}

/** Goes to `address` inside the application, as a link of it does: the window stays. */
async function gone(page: Page, address: string): Promise<void> {
  await page.evaluate((to) => {
    const link = document.createElement("a");
    link.href = to;
    document.body.append(link);
    link.click();
    link.remove();
  }, address);
  await page.waitForURL((url) => url.pathname + url.search === address);
  await settled(page);
}

/** Uses the screen of `page`: opens each menu it has, and closes it. */
async function used(page: Page): Promise<void> {
  for (const control of await controlsOf(page)) {
    const target = controlOf(page, control.number);
    if ((await target.getAttribute("aria-haspopup").catch(() => null)) !== null) {
      await target.click();
      await page.keyboard.press("Escape");
      await settled(page);
    }
  }
}

/** The screens that are not a state of another. */
const WALKED = SCREENS.filter((screen) => screen.reach === undefined);

for (const screen of WALKED) {
  test(`uxq_6_2_a_screen_does_not_grow_with_time: ${screen.name}`, async ({ page }) => {
    const away = screen.address === "/preferences" ? "/" : "/preferences";
    await opened(page, away);
    const session = await page.context().newCDPSession(page);
    await session.send("HeapProfiler.enable");
    await session.send("DOM.enable");
    let kept = 0;
    for (let walk = 1; walk <= WALKS; walk += 1) {
      await gone(page, screen.address);
      await used(page);
      await gone(page, away);
      if (walk === FIRST_KEPT) {
        kept = (await memory(page, session)).held;
      }
    }
    const last = await memory(page, session);
    const { detachedNodes } = await session.send("DOM.getDetachedDomNodes");
    // An empty text that marks a place in the page is no element, and a `template` never was in
    // it: Svelte reads its markup in one.
    const names = detachedNodes
      .filter(({ treeNode }) => treeNode.nodeType === ELEMENT && treeNode.nodeName !== "TEMPLATE")
      .map(({ treeNode }) => [treeNode.nodeName, ...(treeNode.attributes ?? [])].join(" "));
    for (const name of names) {
      console.log(`  held after it left the page: ${name}`);
    }
    const record = memoryRecord(screen.name);
    console.log(measuredLine(record, last.whole));
    judge(
      figuresOf("growth", screen.name, {
        memory: (last.held / kept) * 100,
        detached: names.length,
      }),
      [recordVerdict(record, last.whole, publishedRecords())],
    );
  });
}
