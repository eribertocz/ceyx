/// <reference lib="esnext.disposable" />
/**
 * A fixed piece of work that is not Ceyx (PRF-8.3), done in a page on the slowed processor: what
 * it takes says how fast the machine is, so that a value is compared with one of a machine as fast.
 * Each defect is kept with the time of this work: whoever changes it must find every value again.
 */
import type { Page } from "@playwright/test";

import { slowed } from "./phone";

/**
 * How many times the work is done; its time is the fastest. Another program may take the processor
 * for a moment, and a median that holds the moment would excuse a slow value with it; a machine
 * that is slow is slow every time.
 */
const RUNS = 40;

/** The objects the work makes, sorts and joins: some tens of milliseconds on a slowed processor. */
const OBJECTS = 20_000;

/** How long the work takes now in a page of its own beside `page`, slowed as it, in milliseconds. */
async function timed(page: Page): Promise<number> {
  const own = await page.context().newPage();
  await slowed(own);
  const times = await own.evaluate(
    ({ runs, objects }) =>
      Array.from({ length: runs }, () => {
        const start = performance.now();
        const made = Array.from({ length: objects }, (_, number) => ({
          name: String((number * 7_919) % objects),
          number,
        }));
        made.sort((one, other) => (one.name < other.name ? -1 : 1));
        const text = made.map(({ name, number }) => `${name}:${String(number)}`).join();
        if (text.length === 0) {
          throw new Error("the work was not done");
        }
        return performance.now() - start;
      }),
    { runs: RUNS, objects: OBJECTS },
  );
  await own.close();
  return Math.min(...times);
}

/**
 * Does `measure`, which measures `page`, between two times of the work, and gives what it gave
 * with the slower of the two: a machine that slowed down in the middle is seen.
 */
export async function withFixedWork<Measured>(
  page: Page,
  measure: () => Promise<Measured>,
): Promise<{ readonly measured: Measured; readonly fixedWork: number }> {
  const before = await timed(page);
  const measured = await measure();
  return { measured, fixedWork: Math.max(before, await timed(page)) };
}
