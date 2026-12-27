// @vitest-environment jsdom
// A movement that shows what a press opened waits until that is drawn, and never past 100 ms of the
// press (UXQ-5.2, UXQ-5.3).
import { afterEach, beforeEach, expect, test, vi } from "vitest";

import { afterDrawn } from "../../src/base_components/after_paint.svelte";

/** The frames asked and not yet drawn. */
let frames: FrameRequestCallback[] = [];

beforeEach(() => {
  vi.useFakeTimers();
  vi.stubGlobal("requestAnimationFrame", (draw: FrameRequestCallback) => frames.push(draw));
  vi.stubGlobal("cancelAnimationFrame", (frame: number) => {
    frames = frames.filter((_, index) => index !== frame - 1);
  });
});

afterEach(() => {
  frames = [];
  vi.unstubAllGlobals();
  vi.useRealTimers();
});

/** The page draws a frame, and does what waited for it. */
function paint(): void {
  for (const draw of frames.splice(0)) {
    draw(0);
  }
  vi.advanceTimersByTime(1);
}

test("uxq_5_2_it_waits_for_the_answer_and_for_what_the_press_opened", () => {
  const act = vi.fn<() => void>();
  afterDrawn(act);
  paint();
  expect(act).not.toHaveBeenCalled();
  paint();
  expect(act).toHaveBeenCalledTimes(1);
  vi.advanceTimersByTime(1_000);
  expect(act).toHaveBeenCalledTimes(1);
});

test("uxq_5_2_a_page_that_draws_slowly_moves_within_100_ms_and_once", () => {
  const act = vi.fn<() => void>();
  afterDrawn(act);
  vi.advanceTimersByTime(100);
  expect(act).toHaveBeenCalledTimes(1);
  paint();
  paint();
  expect(act).toHaveBeenCalledTimes(1);
});

test("uxq_5_2_cancelled_it_does_nothing", () => {
  const act = vi.fn<() => void>();
  afterDrawn(act)();
  paint();
  vi.advanceTimersByTime(1_000);
  expect(act).not.toHaveBeenCalled();
});
