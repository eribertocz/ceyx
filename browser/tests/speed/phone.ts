/// <reference lib="esnext.disposable" />
/**
 * An ordinary phone (PRF-2.4): the processor slowed 4 times, from before the application loads,
 * and what is traced of it.
 */
import type { CDPSession, Page } from "@playwright/test";

import { CATEGORIES, eventsOf, type TraceEvent } from "./trace";

/** How many times slower the processor is (PRF-8.5). */
const SLOWER = 4;

/** Slows the processor of `page`, and gives the session that did. */
export async function slowed(page: Page): Promise<CDPSession> {
  const session = await page.context().newCDPSession(page);
  await session.send("Emulation.setCPUThrottlingRate", { rate: SLOWER });
  return session;
}

/** Opens `address` in `page`, until its screen is drawn and nothing more is asked. */
export async function opened(page: Page, address: string): Promise<void> {
  await page.goto(address);
  await page.getByRole("main").waitFor();
  await settled(page);
}

/** Waits until `page` asks for nothing more and has drawn what came. */
export async function settled(page: Page): Promise<void> {
  // The event stream stays open, so the network is never idle: the main thread is asked instead.
  await page.evaluate(
    () =>
      new Promise<void>((resolve) => {
        let quiet = 0;
        const look = (): void => {
          const busy = document.querySelector("[aria-busy=true]") !== null;
          quiet = busy ? 0 : quiet + 1;
          if (quiet > 3) {
            resolve();
          } else {
            requestIdleCallback(look);
          }
        };
        requestIdleCallback(look);
      }),
  );
}

/** The events of the trace of `page` while `act` is done and `lasts` milliseconds after. */
export async function traced(
  page: Page,
  lasts: number,
  act: () => Promise<unknown>,
): Promise<readonly TraceEvent[]> {
  const browser = page.context().browser();
  if (browser === null) {
    throw new Error("no browser to trace");
  }
  await browser.startTracing(page, { categories: CATEGORIES });
  await act();
  await page.waitForTimeout(lasts);
  return eventsOf(await browser.stopTracing());
}
