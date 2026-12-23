/// <reference lib="esnext.disposable" />
/** The end of each measurement: its lines printed, and its test failed when a verdict does. */
import { expect, test } from "@playwright/test";

import { openDefects, verdictOf, type Figure, type Verdict } from "./verdict";

/** The mark of a test whose figures were judged: one without it broke before. */
const JUDGED = "judged";

/** How much of what a page shows is told, in characters. */
const TOLD = 600;

/**
 * Tells, after each test of the file, what the page showed when a measurement broke before it gave
 * its figures: what was wrong at night on a runner may not come back anywhere else.
 */
export function tellWhatBroke(): void {
  test.afterEach(async ({ page }, info) => {
    const isJudged = info.annotations.some(({ type }) => type === JUDGED);
    if (info.status !== info.expectedStatus && !isJudged) {
      const shown = await page.locator("body").innerText();
      console.log(`  broken at ${page.url()}, which shows: ${shown.slice(0, TOLD)}`);
    }
  });
}

/** What a measurement is judged with, besides its figures. */
interface Beside {
  /** The time of the fixed work around it, in milliseconds. */
  readonly fixedWork?: number;
  /** Verdicts given already. */
  readonly others?: readonly Verdict[];
}

/** Prints what was measured, and fails the test for each figure and verdict that does not pass. */
export function judge(figures: readonly Figure[], { fixedWork, others = [] }: Beside = {}): void {
  test.info().annotations.push({ type: JUDGED });
  if (fixedWork !== undefined) {
    console.log(`  fixed work ${fixedWork.toFixed(1)} ms`);
  }
  const own = figures.map((figure) => verdictOf(figure, openDefects(), fixedWork));
  const verdicts = [...own, ...others];
  for (const verdict of verdicts) {
    console.log(verdict.line);
  }
  const failed = verdicts.filter((verdict) => !verdict.passes).map((verdict) => verdict.line);
  expect(failed).toEqual([]);
}
