/// <reference lib="esnext.disposable" />
/**
 * Every press on every screen shows its first visible answer in at most 100 ms, at the 95th
 * percentile, and makes no task on the main thread longer than 50 ms (PRF-8.5, UXQ-1.3,
 * PRF-3.26): on a phone, with the large library. Each press is of a screen just opened.
 */
import { expect, test, type Page } from "@playwright/test";

import { controlOf, controlsOf, type Control } from "./controls";
import { opened, settled, slowed, traced } from "./phone";
import { figuresOf } from "./figures";
import { judge } from "./judge";
import { SCREENS, type Screen } from "./screens";
import { percentile95, pressOf, type Press } from "./trace";

/** How long what a press does is watched once it was answered, in milliseconds. */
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
  // A press may change what the control says the next time, as a mark put and taken away does.
  const { kind } = found[control.number] ?? {};
  expect(kind, "the screen has the same controls each time").toBe(control.kind);
  await controlOf(page, control.number).scrollIntoViewIfNeeded();
  await settled(page);
  // A long list draws its rows anew when it is scrolled: one of the same kind is found again.
  const same = (await controlsOf(page)).find((other) => other.kind === control.kind);
  if (same === undefined) {
    throw new Error(`${control.name} left the page when it was scrolled to`);
  }
  const target = controlOf(page, same.number);
  const events = await traced(page, WATCHED, async () => {
    await target.tap({ noWaitAfter: true });
    // A press may take longer than it is watched: its answer is waited for, however late.
    await page.waitForFunction(() => true);
  });
  const press = pressOf(events);
  if (press === undefined) {
    throw new Error(`the trace holds no press of ${control.name}`);
  }
  return press;
}

/** How many times each control is pressed, each on the screen opened anew. */
const TIMES = 3;

for (const screen of SCREENS) {
  test(`prf_8_5_uxq_1_3_every_press_is_answered_at_once: ${screen.name}`, async ({ page }) => {
    await slowed(page);
    // The first trace of a window also pays for the start of tracing, which no person feels.
    await traced(page, 0, () => Promise.resolve());
    const controls = await reached(page, screen);
    expect(controls.length, "a screen has something to press").toBeGreaterThan(0);
    const presses: Press[] = [];
    for (const control of controls) {
      const own: Press[] = [];
      for (let time = 0; time < TIMES; time += 1) {
        own.push(await pressed(page, screen, control));
      }
      presses.push(...own);
      const answered = own.map((press) => press.answered.toFixed(0)).join(", ");
      const longestTask = Math.max(...own.map((press) => press.longestTask));
      const unanswered = own.filter((press) => !press.isVisible).length;
      const silent = unanswered === 0 ? "" : `, ${String(unanswered)} without a visible answer`;
      console.log(
        `  ${control.name}: ${answered} ms, longest task ${longestTask.toFixed(0)} ms${silent}`,
      );
    }
    judge(
      figuresOf("press", screen.name, {
        answered: percentile95(presses.map((press) => press.answered)) ?? Infinity,
        longest_task: Math.max(...presses.map((press) => press.longestTask)),
        unanswered: presses.filter((press) => !press.isVisible).length,
      }),
    );
  });
}
