/// <reference lib="esnext.disposable" />
/**
 * Every press on every screen shows its first visible answer in at most 100 ms, at the 95th
 * percentile, and makes no task on the main thread longer than 50 ms (PRF-8.5, UXQ-1.3,
 * PRF-3.26): on a phone, with the large library. Each press is of a screen just opened.
 */
import { expect, test, type Page } from "@playwright/test";

import { controlOf, controlsOf, type Control } from "./controls";
import { opened, settled, slowed, traced } from "./phone";
import { SCREENS, type Screen } from "./screens";
import { judge } from "./judge";
import { percentile95, pressOf, type Press } from "./trace";

/** The longest first answer, at the 95th percentile, in milliseconds (PRF-8.5). */
const ANSWERED = 100;

/** The longest task of the main thread, in milliseconds (PRF-3.26). */
const LONGEST_TASK = 50;

/** How long after a press what it does is watched, in milliseconds. */
const WATCHED = 600;

/** Opens `screen` in `page` and reaches its state. */
async function reached(page: Page, screen: Screen): Promise<Control[]> {
  await opened(page, screen.address);
  if (screen.reach !== undefined) {
    await screen.reach(page);
    await settled(page);
  }
  return controlsOf(page);
}

/** Presses `control` of `screen`, just opened: what the press cost. */
async function pressed(page: Page, screen: Screen, control: Control): Promise<Press> {
  const found = await reached(page, screen);
  expect(found[control.number], "the screen has the same controls each time").toEqual(control);
  const target = controlOf(page, control.number);
  await target.scrollIntoViewIfNeeded();
  await settled(page);
  const press = pressOf(await traced(page, WATCHED, () => target.tap({ noWaitAfter: true })));
  if (press === undefined) {
    throw new Error(`the trace holds no press of ${control.name}`);
  }
  return press;
}

/** How many times each control is pressed, each on the screen opened anew. */
const TIMES = 3;

/** `value` milliseconds, written. */
function ms(value: number): string {
  return `${value.toFixed(0)} ms`;
}

for (const screen of SCREENS) {
  test(`prf_8_5_uxq_1_3_every_press_is_answered_at_once: ${screen.name}`, async ({ page }) => {
    await slowed(page);
    // The first trace of a window also pays for the start of tracing, which no person feels.
    await traced(page, 0, () => Promise.resolve());
    const controls = await reached(page, screen);
    expect(controls.length, "a screen has something to press").toBeGreaterThan(0);
    const presses: Press[] = [];
    const problems: string[] = [];
    for (const control of controls) {
      const own: Press[] = [];
      for (let time = 0; time < TIMES; time += 1) {
        own.push(await pressed(page, screen, control));
      }
      presses.push(...own);
      const answered = own.map((press) => press.answered.toFixed(0)).join(", ");
      const longestTask = Math.max(...own.map((press) => press.longestTask));
      console.log(`  ${control.name}: ${answered} ms, longest task ${ms(longestTask)}`);
      if (longestTask > LONGEST_TASK) {
        problems.push(`no task over ${ms(LONGEST_TASK)} after ${control.name}`);
      }
      if (own.some((press) => !press.isVisible)) {
        problems.push(`a visible answer to ${control.name}`);
      }
    }
    const answered = percentile95(presses.map((press) => press.answered)) ?? Infinity;
    if (answered > ANSWERED) {
      problems.unshift(`answered in ${ms(ANSWERED)} at the 95th percentile`);
    }
    judge(
      `browser.press.${screen.name}`,
      `${String(presses.length)} presses, p95 ${ms(answered)}`,
      problems,
    );
  });
}
