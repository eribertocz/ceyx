import { describe, expect, test } from "vitest";

import {
  eventsOf,
  framesOf,
  inRefreshes,
  lateFrames,
  movedOf,
  percentile95,
  pressOf,
  scrollOf,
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
    expect(press).toEqual({
      answered: 80,
      isVisible: true,
      longestTask: 90,
      collected: 0,
      within: "",
      until:
        "click at 0 handled from 0 to 0, shown at 30; click at 0 handled from 0 to 0, " +
        "shown at 80; task at -1 for 90; task at 1 for 62; nothing to do for 0",
    });
  });

  test("prf_8_5_what_was_done_until_the_answer_is_told_with_its_waits", () => {
    const click = timing(100_000, 125, 7);
    const times = { timeStamp: 5_000, processingStart: 5_020, processingEnd: 5_031.4 };
    const handled = { ...click, args: { data: { ...click.args?.data, ...times } } };
    const script = {
      ...task(120_000, 11_000),
      name: "FunctionCall",
      args: { data: { functionName: "open" } },
    };
    const press = pressOf([
      task(90_000, 5_000),
      handled,
      task(119_000, 14_000),
      script,
      task(180_000, 40_000),
      task(300_000, 9_000),
      task(150_000, 9_000, 9),
    ]);
    expect(press?.until).toBe(
      "click at 0 handled from 20 to 31, shown at 125; " +
        "task at 19 for 14 (FunctionCall open at 20 for 11); task at 80 for 40; " +
        "nothing to do for 71",
    );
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

  test("prf_3_26_what_the_longest_task_of_a_press_did_is_told_in_its_order", () => {
    const part = (name: string, ts: number, dur: number, data = {}): TraceEvent => {
      return { name, ph: "X", pid: 1, tid: 1, ts, dur, args: { data } };
    };
    const press = pressOf([
      timing(1_000, 30, 7),
      task(2_000, 60_000),
      part("Layout", 40_000, 9_000),
      part("EventDispatch", 3_000, 30_000, { type: "click" }),
      part("FunctionCall", 4_000, 20_000, { functionName: "draw" }),
      part("Paint", 50_000, 400),
      part("Paint", 70_000, 9_000),
      task(70_000, 10_000),
    ]);
    expect(press?.within).toBe(
      "EventDispatch click at 2 for 30, FunctionCall draw at 3 for 20, Layout at 39 for 9",
    );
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

  /** The first turn of the wheel at `at` milliseconds. */
  function wheel(at: number): TraceEvent {
    const name = "RenderWidgetHostImpl::ForwardWheelEvent";
    return { name, ph: "X", pid: 9, tid: 3, ts: at * 1_000 };
  }

  test("uxq_5_3_a_scroll_is_measured_from_the_first_turn_of_the_wheel", () => {
    const turns = [wheel(34), wheel(50)];
    const smooth = scrollOf([...frames([0, 5]), ...turns, ...frames([48, 64, 80])]);
    expect(smooth).toEqual({ count: 3, inTime: 1, longest: 16 });
  });

  test("uxq_5_3_a_scroll_that_begins_late_after_its_wheel_is_late", () => {
    const began = { name: "InputHandlerProxy::HandleGestureScrollBegin", ph: "X", pid: 1, tid: 3 };
    const events = [...frames([0, 5]), wheel(34), { ...began, ts: 130_000 }, ...frames([134, 150])];
    expect(scrollOf(events)).toEqual({ count: 2, inTime: 0.5, longest: 100 });
  });

  test("uxq_5_3_a_trace_without_a_turn_of_the_wheel_measures_no_scroll", () => {
    expect(scrollOf(frames([0, 16, 32]))).toBeUndefined();
  });

  test("uxq_5_3_what_ran_while_a_movement_stopped_is_told", () => {
    const run = (name: string, at: number, dur: number, tid = 1): TraceEvent => {
      return { name, ph: "X", pid: 1, tid, ts: at * 1_000, dur: dur * 1_000 };
    };
    const events = [
      animation("1", "b", 0, "MAIN"),
      animation("1", "e", 200),
      ...frames([16, 32, 132, 148, 164, 180]),
      run("RunTask", 10, 8),
      run("RunTask", 30, 95),
      run("V8.GC_HEAP_ENSURE_SWEEPING_COMPLETED", 31, 60),
      run("V8.GC_MC_SWEEP", 40, 20),
      run("MajorGC", 100, 20),
      run("MajorGC", 150, 5),
      run("MajorGC", 40, 90, 7),
    ];
    const bar = movedOf(events, /MAIN/);
    expect(bar?.frames.longest).toBe(100);
    expect(bar?.stall).toEqual({ longestTask: 95, collected: 79 });
    expect(bar?.collected).toBe(85);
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
    const none = { longestTask: 0, collected: 0 };
    const stall = { longestTask: 30, collected: 0 };
    const smooth = { count: 10, inTime: 1, longest: 17 };
    const one = { frames: smooth, lasted: 170, collected: 5, stall: none };
    const late = { count: 10, inTime: 0.8, longest: 40 };
    const other = { frames: late, lasted: 200, collected: 0, stall };
    const frames = { count: 20, inTime: 0.9, longest: 40 };
    expect(together([one, other])).toEqual({ frames, lasted: 370, collected: 5, stall });
    const nothing = { count: 0, inTime: 0, longest: 0 };
    expect(together([])).toEqual({ frames: nothing, lasted: 0, collected: 0, stall: none });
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
