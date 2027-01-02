/**
 * How the answer and the longest task of a screen are read from the presses of its controls (PRF-8.5,
 * PRF-3.26), and what is told of the presses over a bound. A
 * runner that is late for a few milliseconds while the processor is held back stretches one press
 * to twice its time, with the same work in it, and each time another one. What the application does is
 * there each time, so each control has the middle one of its presses; and one that is far too long
 * fails by itself, so that what is slow only once is not lost whatever its size.
 */
import type { Press } from "./trace";

/** The task of a single press, in milliseconds, over which it counts whatever the others took. */
const TOO_LONG_ONCE = 100;

/** The time of a single press to its answer, in milliseconds, over which it counts by itself. */
const TOO_LATE_ONCE = 200;

/** The middle one of `times`, or the worst when it is over `tooMuch`, in milliseconds. */
function ofControl(times: readonly number[], tooMuch: number): number {
  const sorted = [...times].sort((one, other) => one - other);
  const worst = sorted.at(-1) ?? 0;
  return worst > tooMuch ? worst : (sorted[Math.floor(sorted.length / 2)] ?? 0);
}

/** The longest task of a screen, that of its worst control, by the presses of each of `controls`. */
export function longestTaskOf(controls: readonly (readonly Press[])[]): number {
  const tasks = controls.map((own) => own.map((press) => press.longestTask));
  return Math.max(0, ...tasks.map((times) => ofControl(times, TOO_LONG_ONCE)));
}

/** When a screen answers, as its worst control does, by the presses of each of `controls`. */
export function answeredOf(controls: readonly (readonly Press[])[]): number {
  const answers = controls.map((own) => own.map((press) => press.answered));
  return Math.max(0, ...answers.map((times) => ofControl(times, TOO_LATE_ONCE)));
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
