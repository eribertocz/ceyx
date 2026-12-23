import { describe, expect, test } from "vitest";

import { eventsOf, framesOf, isSmooth, percentile95, pressOf, type TraceEvent } from "./trace";

/** A timing of an input event of the press `interactionId`. */
function timing(ts: number, duration: number, interactionId: number, draws = true): TraceEvent {
  const drawn = draws ? { commitFinishTime: 1 } : {};
  const data = { type: "click", duration, interactionId, ...drawn };
  return { name: "EventTiming", ph: "b", pid: 1, tid: 1, ts, args: { data } };
}

/** A task of the thread `tid` that took `dur` microseconds. */
function task(ts: number, dur: number, tid = 1): TraceEvent {
  return { name: "RunTask", ph: "X", pid: 1, tid, ts, dur };
}

/** A frame drawn at each of `instants`, in milliseconds. */
function frames(instants: readonly number[]): TraceEvent[] {
  return instants.map((at) => ({ name: "DrawFrame", ph: "I", pid: 1, tid: 2, ts: at * 1_000 }));
}

/** `count` frames, one each refresh of the screen. */
function refreshes(count: number): number[] {
  return Array.from({ length: count }, (_, index) => (index * 1_000) / 60);
}

describe("a press in the trace", () => {
  test("prf_8_5_is_answered_by_the_slowest_of_its_events", () => {
    const press = pressOf([
      timing(900, 400, 0),
      timing(1_000, 30, 7),
      timing(1_010, 80, 7),
      task(0, 90_000),
      task(2_000, 62_000),
      task(2_000, 300_000, 9),
    ]);
    expect(press).toEqual({ answered: 80, isVisible: true, longestTask: 90 });
  });

  test("prf_3_26_a_task_that_ended_before_the_press_is_not_its_own", () => {
    const press = pressOf([task(0, 90_000), timing(100_000, 20, 7), task(110_000, 5_000)]);
    expect(press?.longestTask).toBe(5);
  });

  test("uxq_1_3_a_press_that_draws_nothing_has_no_visible_answer", () => {
    expect(pressOf([timing(0, 16, 7, false)])?.isVisible).toBe(false);
    expect(pressOf([timing(0, 16, 0)])).toBeUndefined();
  });
});

describe("the frames of a movement", () => {
  test("uxq_5_3_prf_1_1_one_a_refresh_is_smooth", () => {
    const wavering = refreshes(300).map((at, index) => at + (index % 2) * 0.6);
    const measured = framesOf(frames(wavering));
    expect(measured).toMatchObject({ count: 299, inTime: 1 });
    expect(isSmooth(measured, 299 * (1_000 / 60))).toBe(true);
  });

  test("uxq_5_3_prf_1_1_one_in_ten_missed_or_one_of_60_ms_is_not", () => {
    const missing = refreshes(300).filter((_, index) => index % 10 !== 5);
    expect(framesOf(frames(missing)).inTime).toBeLessThan(0.95);
    const stopped = refreshes(300).map((at, index) => (index > 150 ? at + 60 : at));
    const measured = framesOf(frames(stopped));
    expect(measured.inTime).toBeGreaterThan(0.95);
    expect(isSmooth(measured, 5_000)).toBe(false);
  });

  test("uxq_5_3_a_movement_that_draws_no_frame_is_not_smooth", () => {
    expect(isSmooth(framesOf([]), 5_000)).toBe(false);
  });
});

test("prf_8_5_the_95th_percentile_of_the_presses", () => {
  expect(percentile95(Array.from({ length: 100 }, (_, index) => index + 1))).toBe(95);
  expect(percentile95([])).toBeUndefined();
});

test("prf_8_5_a_trace_is_read_from_its_bytes", () => {
  const bytes = new TextEncoder().encode(JSON.stringify({ traceEvents: [task(1, 2)] }));
  expect(eventsOf(bytes)).toEqual([task(1, 2)]);
});
