// When a tooltip shows (DSG-6.1, DSG-10.3, design system test case 26): after `delay.rest`, on
// the focus as on the pointer; Escape dismisses it; the pointer moved onto it keeps it.
import { describe, expect, test } from "vitest";

import { PRESS_DURATION, REST_DELAY } from "../../src/base_components/timing";
import {
  HIDDEN_TOOLTIP,
  isShown,
  nextPresence,
  startsRest,
  type TooltipEvent,
} from "../../src/base_components/tooltip";

/** The presence after `events`, from a tooltip whose trigger has neither pointer nor focus. */
function after(...events: readonly TooltipEvent[]) {
  return events.reduce(nextPresence, HIDDEN_TOOLTIP);
}

describe("when a tooltip shows (DSG-6.1)", () => {
  test("dsg_6_1_the_times_come_from_the_tokens_document", () => {
    expect(REST_DELAY).toBe(300);
    expect(PRESS_DURATION).toBe(120);
  });

  test("dsg_6_1_the_pointer_shows_it_after_delay_rest", () => {
    expect(isShown(after("enter"))).toBe(false);
    expect(isShown(after("enter", "rest"))).toBe(true);
  });

  test("dsg_6_1_the_focus_shows_it_after_delay_rest_as_the_pointer_does", () => {
    expect(isShown(after("focus"))).toBe(false);
    expect(isShown(after("focus", "rest"))).toBe(true);
  });

  test("dsg_6_1_delay_rest_starts_when_the_trigger_is_first_held", () => {
    expect(startsRest(HIDDEN_TOOLTIP, "focus")).toBe(true);
    expect(startsRest(HIDDEN_TOOLTIP, "enter")).toBe(true);
    expect(startsRest(after("focus"), "enter")).toBe(false);
    expect(startsRest(HIDDEN_TOOLTIP, "blur")).toBe(false);
  });

  test("dsg_6_1_escape_dismisses_it_without_moving_the_pointer", () => {
    expect(isShown(after("enter", "rest", "escape"))).toBe(false);
    expect(isShown(after("focus", "rest", "escape"))).toBe(false);
    expect(isShown(after("focus", "rest", "escape", "enter", "rest"))).toBe(false);
  });

  test("dsg_6_1_it_stays_until_its_trigger_has_neither_pointer_nor_focus", () => {
    expect(isShown(after("focus", "enter", "rest", "leave"))).toBe(true);
    expect(isShown(after("focus", "enter", "rest", "blur"))).toBe(true);
    expect(after("focus", "enter", "rest", "leave", "blur")).toEqual(HIDDEN_TOOLTIP);
  });

  test("dsg_6_1_once_dismissed_it_shows_again_only_after_its_trigger_was_left", () => {
    const left = after("focus", "rest", "escape", "blur");
    expect(left).toEqual(HIDDEN_TOOLTIP);
    expect(isShown(["focus" as const, "rest" as const].reduce(nextPresence, left))).toBe(true);
  });

  test("dsg_6_1_a_rest_that_comes_after_the_trigger_was_left_shows_nothing", () => {
    expect(isShown(after("enter", "leave", "rest"))).toBe(false);
  });
});
