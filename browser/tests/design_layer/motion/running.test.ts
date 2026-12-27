// @vitest-environment jsdom
// What moves on a page (UXQ-5.2, UXQ-5.3): the movements that end, and not the marks of waiting; and
// what waits until nothing moves any more, whatever starts meanwhile, or until the person presses.
import { afterEach, describe, expect, test, vi } from "vitest";

import { movementsOf, onceStill } from "../../../src/design_layer";

/** A movement of a page, which the test ends. */
interface Movement {
  playState: string;
  readonly effect: { readonly getComputedTiming: () => { endTime: number } };
  readonly finished: Promise<void>;
  /** Ends it. */
  readonly end: () => void;
}

/** A movement that lasts `endTime` milliseconds. */
function movement(endTime = 200): Movement {
  let resolve = (): void => undefined;
  const finished = new Promise<void>((done) => {
    resolve = done;
  });
  const made: Movement = {
    playState: "running",
    effect: { getComputedTiming: () => ({ endTime }) },
    finished,
    end: () => {
      made.playState = "finished";
      resolve();
    },
  };
  return made;
}

/** Puts `moving` on the page. */
function put(...moving: Movement[]): void {
  Object.assign(document, { getAnimations: () => moving });
}

/** What waits in the queue of microtasks is done. */
function settle(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve));
}

afterEach(() => {
  Reflect.deleteProperty(document, "getAnimations");
});

describe("what moves on a page (UXQ-5.3)", () => {
  test("uxq_5_3_a_mark_of_waiting_and_what_ended_do_not_move", () => {
    const ended = movement();
    ended.end();
    const running = movement();
    put(movement(Infinity), ended, running);
    expect(movementsOf(document)).toEqual([running]);
  });

  test("uxq_5_3_a_page_that_animates_nothing_does_not_move", () => {
    expect(movementsOf({})).toEqual([]);
  });
});

describe("what waits until nothing moves (UXQ-5.2)", () => {
  test("uxq_5_2_with_nothing_moving_it_is_done_at_once", () => {
    const act = vi.fn<() => void>();
    onceStill(document, act)();
    expect(act).toHaveBeenCalledOnce();
  });

  test("uxq_5_2_a_movement_that_started_meanwhile_is_waited_for_too", async () => {
    const [screen, mark] = [movement(), movement()];
    const act = vi.fn<() => void>();
    put(screen);
    onceStill(document, act);
    put(screen, mark);
    screen.end();
    await settle();
    expect(act).not.toHaveBeenCalled();
    mark.end();
    await settle();
    expect(act).toHaveBeenCalledOnce();
  });

  test("uxq_5_2_a_press_ends_the_wait_and_it_is_done_once", async () => {
    const running = movement();
    const act = vi.fn<() => void>();
    put(running);
    onceStill(document, act);
    dispatchEvent(new Event("keydown"));
    expect(act).toHaveBeenCalledOnce();
    running.end();
    await settle();
    expect(act).toHaveBeenCalledOnce();
  });

  test("uxq_5_2_cancelled_it_is_never_done", async () => {
    const running = movement();
    const act = vi.fn<() => void>();
    put(running);
    onceStill(document, act)();
    running.end();
    await settle();
    expect(act).not.toHaveBeenCalled();
  });
});
