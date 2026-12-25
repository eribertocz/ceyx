import { describe, expect, test } from "vitest";

import {
  eventsOf,
  framesOf,
  inRefreshes,
  lateFrames,
  movedOf,
  percentile95,
  pressOf,
  together,
  type TraceEvent,
} from "./trace";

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

/** The event `ph` of the animation `local` of `nodeName` at `at` milliseconds. */
function animation(local: string, ph: string, at: number, nodeName = ""): TraceEvent {
  return {
    name: "Animation",
    ph,
    pid: 1,
    tid: 1,
    ts: at * 1_000,
    id2: { local },
    args: { data: { nodeName } },
  };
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
    expect(press).toEqual({ answered: 80, isVisible: true, longestTask: 90, collected: 0 });
  });

  test("prf_3_26_a_task_that_ended_before_the_press_is_not_its_own", () => {
    const press = pressOf([task(0, 90_000), timing(100_000, 20, 7), task(110_000, 5_000)]);
    expect(press?.longestTask).toBe(5);
  });

  test("prf_3_26_a_collection_of_the_garbage_inside_the_press_counts_and_is_named", () => {
    const collection = { ...task(100_500, 373_000), name: "MajorGC" };
    const press = pressOf([timing(100_000, 20, 7), task(100_400, 375_000), collection]);
    expect(press?.longestTask).toBe(375);
    expect(press?.collected).toBe(373);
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
    expect(lateFrames(measured, 299 * (1_000 / 60))).toBeCloseTo(0);
  });

  test("uxq_5_3_prf_1_1_one_in_ten_missed_or_one_of_60_ms_is_not", () => {
    const missing = refreshes(300).filter((_, index) => index % 10 !== 5);
    expect(lateFrames(framesOf(frames(missing)), 5_000)).toBeGreaterThan(5);
    const stopped = refreshes(300).map((at, index) => (index > 150 ? at + 60 : at));
    const measured = framesOf(frames(stopped));
    expect(measured.inTime).toBeGreaterThan(0.95);
    expect(measured.longest).toBeCloseTo(60 + 1_000 / 60);
  });

  test("uxq_5_3_a_movement_is_measured_from_when_it_ran_until_it_ended_and_alone", () => {
    const events = [
      ...frames([0, 60, 100, 116, 133, 150, 260]),
      animation("1", "b", 20, "DIV class='ceyx-menu'"),
      animation("1", "n", 95),
      animation("1", "e", 155),
      animation("2", "b", 95, "BUTTON class='ceyx-presses'"),
      animation("2", "e", 300),
    ];
    const menu = movedOf(events, /ceyx-menu/);
    expect(menu?.lasted).toBe(60);
    expect(menu?.frames).toEqual({ count: 4, inTime: 1, longest: 17 });
    // Two refreshes in a row without a frame, and nothing drawn at all.
    const without = events.filter((event) => event.ts !== 116_000 && event.ts !== 133_000);
    expect(movedOf(without, /ceyx-menu/)?.frames).toEqual({ count: 4, inTime: 0.5, longest: 50 });
    const nothing = events.filter((event) => event.name !== "DrawFrame");
    expect(movedOf(nothing, /ceyx-menu/)?.frames.inTime).toBe(0.25);
    expect(movedOf(events, /ceyx-dialog/)).toBeUndefined();
    // One that ended before it ran is measured from its start.
    const cut = [animation("3", "b", 0, "MAIN"), animation("3", "e", 40), animation("3", "n", 90)];
    expect(movedOf(cut, /MAIN/)?.lasted).toBe(40);
  });

  test("uxq_5_3_a_movement_made_several_times_is_one_with_every_frame", () => {
    const one = { frames: { count: 10, inTime: 1, longest: 17 }, lasted: 170 };
    const other = { frames: { count: 10, inTime: 0.8, longest: 40 }, lasted: 200 };
    const both = together([one, other]);
    expect(both).toEqual({ frames: { count: 20, inTime: 0.9, longest: 40 }, lasted: 370 });
    expect(together([])).toEqual({ frames: { count: 0, inTime: 0, longest: 0 }, lasted: 0 });
  });

  test("uxq_5_3_a_frame_that_was_never_drawn_is_late", () => {
    expect(lateFrames(framesOf([]), 5_000)).toBe(100);
    expect(lateFrames(framesOf(frames(refreshes(151))), 5_000)).toBeCloseTo(50, 0);
  });
});

test("uxq_5_3_the_longest_frame_is_told_in_whole_refreshes_three_pass_and_four_do_not", () => {
  expect([46.1, 49.4, 50.04, 51].map(inRefreshes)).toEqual([50, 50, 50, 50]);
  expect(inRefreshes(17)).toBeCloseTo(1_000 / 60);
  expect(inRefreshes(60)).toBeGreaterThan(50);
});

test("prf_8_5_the_95th_percentile_of_the_presses", () => {
  expect(percentile95(Array.from({ length: 100 }, (_, index) => index + 1))).toBe(95);
  expect(percentile95([])).toBeUndefined();
});

test("prf_8_5_a_trace_is_read_from_its_bytes", () => {
  const bytes = new TextEncoder().encode(JSON.stringify({ traceEvents: [task(1, 2)] }));
  expect(eventsOf(bytes)).toEqual([task(1, 2)]);
});
