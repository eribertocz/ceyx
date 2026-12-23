/// <reference lib="esnext.disposable" />
/** The end of each measurement: its line printed, and its test failed when its verdict does. */
import { expect } from "@playwright/test";

import { openDefects, verdictOf } from "./verdict";

/** Prints what the measurement `name` measured, and fails its test for `problems` (PRF-8.6). */
export function judge(name: string, measured: string, problems: readonly string[]): void {
  const verdict = verdictOf(name, measured, problems, openDefects());
  console.log(verdict.line);
  expect(verdict.failures, verdict.line).toEqual([]);
}
