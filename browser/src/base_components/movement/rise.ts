/**
 * The movement of what floats at the edge and is no act of the person (UXQ-5.1, NAV-21.17): it rises
 * 8 px and fades in, as a dialog does, and goes the same way back as a picture of itself, so that the
 * page waits for nothing.
 */
import { EASING_ENTER, EASING_EXIT, OPEN_DURATION, RISE, TOUCH_DURATION } from "../timing";
import { ghostOf, removeAfter } from "./ghost";
import { play, type MovementState } from "./play";

/** The state of what is `open` of its way in, from 0 to 1. */
function stateAt(open: number): MovementState {
  return { opacity: open, transform: `translateY(${String((1 - open) * RISE)}px)` };
}

/** The movement of `element`, for as long as it is in the page. */
export function riseMovement(element: HTMLElement): { destroy: () => void } {
  const enter = { duration: OPEN_DURATION, easing: EASING_ENTER };
  const opening = play(element, { from: stateAt(0), to: stateAt(1), ...enter });
  const place = element.parentElement;
  return {
    destroy: () => {
      if (opening === undefined || place === null) {
        return;
      }
      // Taken away in the middle of its way, it goes back from where it is (UXQ-5.2).
      const open = opening.effect?.getComputedTiming().progress ?? 1;
      const picture = place.appendChild(ghostOf(element));
      const exit = { duration: TOUCH_DURATION, easing: EASING_EXIT };
      removeAfter(picture, play(picture, { from: stateAt(open), to: stateAt(0), ...exit }));
    },
  };
}
