// When a tooltip shows (DSG-6.1, design system test case 26): after the rest of the pointer and at
// once on the focus; Escape dismisses it; the pointer moved onto it keeps it.
import { describe, expect, test } from "vitest";

import {
  HIDDEN_TOOLTIP,
  isShown,
  nextPresence,
  type TooltipEvent,
} from "../../src/base_components/tooltip";
import { REST_DELAY } from "../../src/base_components/timing";

/** The presence after `events`, from a tooltip whose trigger has neither pointer nor focus. */
function after(...events: readonly TooltipEvent[]) {
  return events.reduce(nextPresence, HIDDEN_TOOLTIP);
}

describe("when a tooltip shows (DSG-6.1)", () => {
  test("dsg_6_1_the_pointer_shows_it_after_delay_rest", () => {
    expect(REST_DELAY).toBe(300);
    expect(isShown(after("enter"))).toBe(false);
    expect(isShown(after("enter", "rest"))).toBe(true);
  });

  test("dsg_6_1_the_focus_shows_it_at_once", () => {
    expect(isShown(after("focus"))).toBe(true);
  });

  test("dsg_6_1_escape_dismisses_it_without_moving_the_pointer", () => {
    expect(isShown(after("enter", "rest", "escape"))).toBe(false);
    expect(isShown(after("focus", "escape"))).toBe(false);
    expect(isShown(after("focus", "escape", "enter", "rest"))).toBe(false);
  });

  test("dsg_6_1_it_stays_until_its_trigger_has_neither_pointer_nor_focus", () => {
    expect(isShown(after("focus", "enter", "rest", "leave"))).toBe(true);
    expect(isShown(after("focus", "enter", "rest", "blur"))).toBe(true);
    expect(isShown(after("focus", "enter", "leave", "blur"))).toBe(false);
  });

  test("dsg_6_1_once_dismissed_it_shows_again_only_after_its_trigger_was_left", () => {
    const dismissed = after("focus", "escape");
    expect(after("focus", "escape", "blur")).toEqual(HIDDEN_TOOLTIP);
    expect(isShown(nextPresence(after("focus", "escape", "blur"), "focus"))).toBe(true);
    expect(dismissed.dismissed).toBe(true);
  });

  test("dsg_6_1_a_rest_that_comes_after_the_pointer_left_shows_nothing", () => {
    expect(isShown(after("enter", "leave", "rest"))).toBe(false);
  });
});
