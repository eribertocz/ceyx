/// <reference lib="esnext.disposable" />
/** The end of each measurement: its lines printed, and its test failed when a verdict does. */
import { expect } from "@playwright/test";

import { openDefects, verdictOf, type Figure, type Verdict } from "./verdict";

/** What a measurement is judged with, besides its figures. */
interface Beside {
  /** The time of the fixed work around it, in milliseconds. */
  readonly fixedWork?: number;
  /** Verdicts given already. */
  readonly others?: readonly Verdict[];
}

/** Prints what was measured, and fails the test for each figure and verdict that does not pass. */
export function judge(figures: readonly Figure[], { fixedWork, others = [] }: Beside = {}): void {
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
