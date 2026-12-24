// @vitest-environment jsdom
// Work nobody waits for gives way to a movement (UXQ-5.3): it runs when the movements of the page end,
// at once when nothing moves, and as soon as the person presses something (UXQ-5.2).
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";

import { afterMovement } from "../../src/base_components/after_paint.svelte";

/** A movement of the page, which the test ends. */
class Movement {
  readonly playState = "running";
  readonly effect: { getComputedTiming: () => { endTime: number } };
  readonly finished: Promise<void>;
  end: () => void = () => undefined;
  cancel: () => void = () => undefined;

  /** A movement of `endTime` milliseconds. */
  constructor(endTime = 200) {
    this.effect = { getComputedTiming: () => ({ endTime }) };
    this.finished = new Promise((resolve, reject) => {
      this.end = resolve;
      this.cancel = () => reject(new Error("cancelled"));
    });
  }
}

const moving: Movement[] = [];
const act = vi.fn<() => void>();

/** What waits in the queue of microtasks, and then for a paint, is done. */
async function settle(): Promise<void> {
  await new Promise((resolve) => setTimeout(resolve));
  await new Promise((resolve) => requestAnimationFrame(resolve));
  await new Promise((resolve) => setTimeout(resolve));
}

beforeEach(() => {
  Object.assign(document, { getAnimations: () => moving });
});

afterEach(() => {
  moving.length = 0;
  act.mockReset();
  Reflect.deleteProperty(document, "getAnimations");
});

describe("work that waits for a movement (UXQ-5.3)", () => {
  test("uxq_5_3_with_nothing_moving_it_is_done_at_once", () => {
    afterMovement(act);
    expect(act).toHaveBeenCalledTimes(1);
  });

  test("uxq_5_3_a_mark_of_waiting_which_turns_without_end_holds_nothing", () => {
    moving.push(new Movement(Infinity));
    afterMovement(act);
    expect(act).toHaveBeenCalledTimes(1);
  });

  test("uxq_5_3_it_waits_for_every_movement_one_cancelled_too", async () => {
    const [first, second] = [new Movement(), new Movement()];
    moving.push(first, second);
    afterMovement(act);
    first.cancel();
    await settle();
    expect(act).not.toHaveBeenCalled();
    second.end();
    await settle();
    expect(act).toHaveBeenCalledTimes(1);
  });

  test("uxq_5_2_a_press_ends_the_wait_and_it_is_done_once", async () => {
    const movement = new Movement();
    moving.push(movement);
    afterMovement(act);
    dispatchEvent(new Event("pointerdown"));
    await settle();
    expect(act).toHaveBeenCalledTimes(1);
    movement.end();
    dispatchEvent(new Event("keydown"));
    await settle();
    expect(act).toHaveBeenCalledTimes(1);
  });

  test("uxq_5_3_cancelled_it_is_never_done", async () => {
    const movement = new Movement();
    moving.push(movement);
    const cancel = afterMovement(act);
    cancel();
    movement.end();
    dispatchEvent(new Event("pointerdown"));
    await settle();
    expect(act).not.toHaveBeenCalled();
  });
});
