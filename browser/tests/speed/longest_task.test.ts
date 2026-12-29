// The longest task of a screen, read from the three presses of each control (PRF-8.5, PRF-3.26).
import { describe, expect, test } from "vitest";

import { answeredLate, answeredOf, longestTaskOf, overBound } from "./longest_task";
import type { Press } from "./trace";

/** The bound of the longest task, in milliseconds. */
const BOUND = 50;

/** The presses of a control, with a longest task of each of `tasks`. */
function control(...tasks: number[]): Press[] {
  return tasks.map((longestTask) => ({
    answered: 30,
    isVisible: true,
    longestTask,
    collected: 0,
    within: "Layout at 2 for 9",
    until: "click at 0",
  }));
}

describe("the longest task of a screen", () => {
  test("prf_8_5_one_press_stretched_by_the_machine_passes_and_is_told", () => {
    const controls = [control(20, 22, 21), control(37, 71, 37)];
    expect(longestTaskOf(controls)).toBe(37);
    expect(overBound(controls, BOUND)).toEqual(["a task of 71.0 ms: Layout at 2 for 9"]);
  });

  test("prf_8_5_a_control_that_is_slow_twice_fails_its_screen", () => {
    const controls = [control(20, 22, 21), control(55, 30, 55)];
    expect(longestTaskOf(controls)).toBeGreaterThan(BOUND);
    expect(overBound(controls, BOUND)).toHaveLength(2);
  });

  test("prf_8_5_one_press_far_too_long_fails_its_screen_by_itself", () => {
    expect(longestTaskOf([control(101, 20, 20)])).toBe(101);
    expect(longestTaskOf([control(100, 20, 20)])).toBe(20);
  });

  test("prf_8_5_a_press_answered_late_tells_what_was_done_whatever_its_tasks", () => {
    const [quick, slow] = control(20, 46);
    const late = [quick, { ...slow, answered: 124.8 }] as Press[];
    expect(answeredLate([late, control(20)], 100)).toEqual(["answered after 124.8 ms: click at 0"]);
    expect(answeredLate([control(20, 101)], 100)).toEqual([]);
  });

  test("prf_8_5_a_screen_without_presses_has_no_task", () => {
    expect(longestTaskOf([])).toBe(0);
    expect(overBound([], BOUND)).toEqual([]);
  });
});

describe("the answer of a screen", () => {
  /** The presses of a control answered after each of `times`. */
  const answered = (...times: number[]): Press[] =>
    control(...times.map(() => 20)).map((press, index) => ({
      ...press,
      answered: times[index] ?? 0,
    }));

  test("prf_8_5_a_control_has_the_middle_one_of_its_presses_and_the_screen_its_worst", () => {
    expect(answeredOf([answered(40, 150, 60), answered(90, 80, 85)])).toBe(85);
    expect(answeredOf([answered(40, 41, 42), answered(120, 30, 110)])).toBe(110);
  });

  test("prf_8_5_one_press_answered_after_200_ms_fails_its_screen_by_itself", () => {
    expect(answeredOf([answered(201, 20, 20)])).toBe(201);
    expect(answeredOf([answered(200, 20, 20)])).toBe(20);
    expect(answeredOf([])).toBe(0);
  });
});
