/// <reference lib="esnext.disposable" />
/** The end of each measurement: its lines printed, and its test failed when a verdict does. */
import { expect } from "@playwright/test";

import { openDefects, verdictOf, type Figure } from "./verdict";

/** Prints what was measured, and fails the test for each of `figures` that does not pass. */
export function judge(figures: readonly Figure[]): void {
  const verdicts = figures.map((figure) => verdictOf(figure, openDefects()));
  for (const verdict of verdicts) {
    console.log(verdict.line);
  }
  const failed = verdicts.filter((verdict) => !verdict.passes).map((verdict) => verdict.line);
  expect(failed).toEqual([]);
}
