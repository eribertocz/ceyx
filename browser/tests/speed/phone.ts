/// <reference lib="esnext.disposable" />
/**
 * An ordinary phone (PRF-2.4): the processor slowed 4 times, from before the application loads,
 * and what is traced of it.
 */
import { expect, type CDPSession, type Page, type Request } from "@playwright/test";

import { CATEGORIES, eventsOf, type TraceEvent } from "./trace";

/** How many times slower the processor is (PRF-8.5). */
const SLOWER = 4;

/** Slows the processor of `page`, and gives the session that did. */
export async function slowed(page: Page): Promise<CDPSession> {
  const session = await page.context().newCDPSession(page);
  await session.send("Emulation.setCPUThrottlingRate", { rate: SLOWER });
  return session;
}

/** The address of the event stream, which stays open. */
const EVENTS = "/api/v1/events";

/** The longest a page that draws nothing waits to be looked at again, in milliseconds. */
const LOOK_EVERY = 100;

/** What each page asked for and was not answered yet. */
const waiting = new WeakMap<Page, Set<Request>>();

/** What `page` asked for and was not answered yet, followed from the first call on. */
function waitingOf(page: Page): Set<Request> {
  const known = waiting.get(page);
  if (known !== undefined) {
    return known;
  }
  const asked = new Set<Request>();
  waiting.set(page, asked);
  page.on("request", (request) => {
    if (new URL(request.url()).pathname !== EVENTS) {
      asked.add(request);
    }
  });
  page.on("requestfinished", (request) => asked.delete(request));
  page.on("requestfailed", (request) => asked.delete(request));
  return asked;
}

/** Opens `address` in `page`, until its screen is drawn and nothing more is asked. */
export async function opened(page: Page, address: string): Promise<void> {
  // What the document that is left asked for is owed to nobody.
  waitingOf(page).clear();
  await page.goto(address);
  await page.getByRole("main").waitFor();
  await settled(page);
}

/** Waits until the main thread of `page` has nothing to do, no part of it waits and none moves. */
async function quiet(page: Page): Promise<void> {
  await page.evaluate(
    (every) =>
      new Promise<void>((resolve) => {
        let looks = 0;
        const look = (): void => {
          // A list is painted before its rows, which are not in sight until those in view are drawn.
          const waits = document.querySelector("[aria-busy=true], [data-drawing]") !== null;
          // The marks of waiting turn without end: they are in what waits.
          const moves = document
            .getAnimations()
            .some(
              (animation) =>
                animation.playState === "running" &&
                animation.effect?.getComputedTiming().endTime !== Infinity,
            );
          looks = waits || moves ? 0 : looks + 1;
          if (looks > 3) {
            resolve();
          } else {
            // A page that draws nothing may never be called idle, so the wait has an end.
            requestIdleCallback(look, { timeout: every });
          }
        };
        requestIdleCallback(look, { timeout: every });
      }),
    LOOK_EVERY,
  );
}

/**
 * Waits until `page` asks for nothing more and has drawn what came. A screen goes on reading
 * after it is drawn, as the tree of 10 000 folders does page by page: a press meanwhile would
 * measure that work too, and another part of it each time.
 */
export async function settled(page: Page): Promise<void> {
  const asked = waitingOf(page);
  const left = async (): Promise<number> => {
    await quiet(page);
    return asked.size;
  };
  await expect.poll(left, { message: "the screen asks for nothing more" }).toBe(0);
}

/** What a page has with `--expose-gc` (`playwright.config.ts`). */
interface Collecting {
  /**
   * Collects all the garbage, and nothing else: `HeapProfiler.collectGarbage` also throws away the code
   * the engine compiled, which the press would then compile again.
   */
  readonly gc: () => void;
}

/** Collects the garbage of `page`, so that what came before does not fall inside what is measured. */
export async function collected(page: Page): Promise<void> {
  await page.evaluate(() => {
    (globalThis as unknown as Collecting).gc();
  });
}

/**
 * The events of the trace of `page` while `act` is done and `lasts` milliseconds after, those of the
 * categories `more` too.
 */
export async function traced(
  page: Page,
  lasts: number,
  act: () => Promise<unknown>,
  more: readonly string[] = [],
): Promise<readonly TraceEvent[]> {
  const browser = page.context().browser();
  if (browser === null) {
    throw new Error("no browser to trace");
  }
  await browser.startTracing(page, { categories: [...CATEGORIES, ...more] });
  await act();
  await page.waitForTimeout(lasts);
  return eventsOf(await browser.stopTracing());
}
