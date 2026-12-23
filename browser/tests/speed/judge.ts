/// <reference lib="esnext.disposable" />
/** The end of each measurement: its lines printed, and its test failed when a verdict does. */
import { expect } from "@playwright/test";

import { openDefects, verdictOf, type Figure, type Verdict } from "./verdict";

/**
 * Prints what was measured, and fails the test for each of `figures` and of `others`, verdicts
 * given already, that does not pass.
 */
export function judge(figures: readonly Figure[], others: readonly Verdict[] = []): void {
  const own = figures.map((figure) => verdictOf(figure, openDefects()));
  const verdicts = [...own, ...others];
  for (const verdict of verdicts) {
    console.log(verdict.line);
  }
  const failed = verdicts.filter((verdict) => !verdict.passes).map((verdict) => verdict.line);
  expect(failed).toEqual([]);
}
