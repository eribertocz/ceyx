/**
 * How the longest task of a screen is read from the presses of its controls (PRF-8.5, PRF-3.26), and
 * what is told of the presses over a bound. A
 * runner that is late for a few milliseconds while the processor is held back stretches one press
 * to twice its time, with the same work in it, and each time another one. What the application does is
 * there each time, so each control has the middle one of its presses; and one that is far too long
 * fails by itself, so that what is slow only once is not lost whatever its size.
 */
import type { Press } from "./trace";

/** The task of a single press, in milliseconds, over which it counts whatever the others took. */
const TOO_LONG_ONCE = 100;

/** The longest task of a control by its presses, `own`, in milliseconds. */
function ofControl(own: readonly Press[]): number {
  const tasks = own.map((press) => press.longestTask).sort((one, other) => one - other);
  const worst = tasks.at(-1) ?? 0;
  return worst > TOO_LONG_ONCE ? worst : (tasks[Math.floor(tasks.length / 2)] ?? 0);
}

/** The longest task of a screen, that of its worst control, by the presses of each of `controls`. */
export function longestTaskOf(controls: readonly (readonly Press[])[]): number {
  return Math.max(0, ...controls.map(ofControl));
}

/** The lines of the report for the presses of `controls` answered after `bound`: what was done. */
export function answeredLate(controls: readonly (readonly Press[])[], bound: number): string[] {
  return controls
    .flat()
    .filter((press) => press.answered > bound)
    .map((press) => `answered after ${press.answered.toFixed(1)} ms: ${press.until}`);
}

/** The lines of the report for the presses of `controls` with a task over `bound`: what it did. */
export function overBound(controls: readonly (readonly Press[])[], bound: number): string[] {
  return controls
    .flat()
    .filter((press) => press.longestTask > bound)
    .map((press) => `a task of ${press.longestTask.toFixed(1)} ms: ${press.within}`);
}
