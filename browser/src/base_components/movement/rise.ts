/**
 * The movements of an offer (UXQ-5.1, NAV-21.17): it rises and grows with its opacity as its light
 * fades in and its icon turns once, and goes the same way back as a picture of itself, so that the page
 * waits for nothing. Another count says so once more, in its words and in its icon.
 */
import {
  EASING_ENTER,
  EASING_EXIT,
  MOVE_DURATION,
  OFFER_RISE,
  OPEN_DURATION,
  TOUCH_DURATION,
} from "../timing";
import { ghostOf, removeAfter } from "./ghost";
import { play, type MovementState } from "./play";

/** The size an offer grows from, of its own. */
const SMALLEST = 0.96;

/** How far the words of another count rise, in CSS px. */
const WORDS_RISE = 6;

/** The state of an offer that is `open` of its way in, from 0 to 1. */
function stateAt(open: number): MovementState {
  const left = 1 - open;
  const scale = 1 - left * (1 - SMALLEST);
  return {
    opacity: open,
    transform: `translateY(${String(left * OFFER_RISE)}px) scale(${String(scale)})`,
  };
}

/** The movement of the offer `element`, for as long as it is in the page. */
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

/** The light behind an offer fades in. */
export function lightMovement(light: HTMLElement): void {
  const enter = { duration: MOVE_DURATION, easing: EASING_ENTER };
  play(light, { from: { opacity: 0 }, to: { opacity: 1 }, ...enter });
}

/** The icon turns half a turn, once for each thing `said`. */
export function turnMovement(icon: HTMLElement, _said: string): { update: (said: string) => void } {
  const turn = (): void => {
    const enter = { duration: MOVE_DURATION, easing: EASING_ENTER };
    play(icon, { from: { transform: "rotate(-180deg)" }, to: { transform: "none" }, ...enter });
  };
  turn();
  return { update: turn };
}

/** The words of another count, `said`, fade and rise in the place of those before. */
export function wordsMovement(
  words: HTMLElement,
  _said: string,
): { update: (said: string) => void } {
  return {
    update: () => {
      play(words, {
        from: { opacity: 0, transform: `translateY(${String(WORDS_RISE)}px)` },
        to: { opacity: 1, transform: "none" },
        duration: MOVE_DURATION,
        easing: EASING_ENTER,
      });
    },
  };
}
