/// <reference lib="esnext.disposable" />
/**
 * A screen does not grow with time (UXQ-6.2; excellence.md test case 20): after it was opened,
 * used and left 50 times in one window, no element that left the page is held, and the memory is
 * at most 10 % above that after the 5th time.
 */
import { test, type CDPSession, type Page } from "@playwright/test";

import { controlOf, controlsOf } from "./controls";
import { judge } from "./judge";
import { opened, settled } from "./phone";
import { SCREENS } from "./screens";

/** How many times each screen is walked. */
const WALKS = 50;

/** The walk whose memory the last is compared with. */
const FIRST_KEPT = 5;

/** How much the memory may grow. */
const GROWTH = 1.1;

/** The type of a node that is an element (DOM, `Node.ELEMENT_NODE`). */
const ELEMENT = 1;

/** The memory of the page once what nothing holds was let go, in bytes. */
async function memory(session: CDPSession): Promise<number> {
  await session.send("HeapProfiler.collectGarbage");
  const { usedSize } = await session.send("Runtime.getHeapUsage");
  return usedSize;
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
        kept = await memory(session);
      }
    }
    const last = await memory(session);
    const { detachedNodes } = await session.send("DOM.getDetachedDomNodes");
    // An empty text that marks a place in the page is no element.
    const names = detachedNodes
      .filter(({ treeNode }) => treeNode.nodeType === ELEMENT)
      .map(({ treeNode }) => [treeNode.nodeName, ...(treeNode.attributes ?? [])].join(" "));
    const megabytes = (bytes: number): string => `${(bytes / 1e6).toFixed(2)} MB`;
    const measured = `${megabytes(kept)} after 5 walks, ${megabytes(last)} after ${String(WALKS)}`;
    judge(`browser.growth.${screen.name}`, measured, [
      ...(last <= kept * GROWTH ? [] : ["at most 10 % above the 5th walk"]),
      ...names.map((name) => `${name} not held after it left the page`),
    ]);
  });
}
