/**
 * How a movement of the grammar is played (UXQ-5.1): only opacity and transform, or the path of a mark
 * that is drawn (DSG-7.2), for a duration and with an easing of the design layer, from a script, when
 * a movement needs the old place of what moves. Under reduced motion only its opacity changes, for `duration.touch` at most, and a
 * movement that has none is not played (DSG-7.3). A movement never delays the act it shows, and
 * leaves nothing on the element when it ends (UXQ-5.2).
 */
import { motionIsReduced } from "../../design_layer";
import { TOUCH_DURATION } from "../timing";

/** A state of what moves. */
export interface MovementState {
  /** Its opacity. */
  readonly opacity?: number;
  /** Its place and size, as a CSS `transform`. */
  readonly transform?: string;
  /** The form of a mark that is drawn, as the path of its element (DSG-7.2). */
  readonly path?: string;
}

/** A movement: from a state to another, for a time and with an easing. */
export interface MovementPlayed {
  /** Where it starts. */
  readonly from: MovementState;
  /** Where it ends. */
  readonly to: MovementState;
  /** How long it takes, in milliseconds. */
  readonly duration: number;
  /** Its easing, as CSS. */
  readonly easing: string;
  /** How long after now it starts, in milliseconds, where it stays until then; at once if absent. */
  readonly delay?: number;
  /** Whether it stays where it ends, as a layer of its own, until it is cancelled. */
  readonly isHeld?: boolean;
}

/** The frame of `state`, without what reduced motion does not move. */
function frameOf(state: MovementState, isReduced: boolean): Keyframe {
  return {
    ...(state.opacity === undefined ? {} : { opacity: state.opacity }),
    ...(state.transform === undefined || isReduced ? {} : { transform: state.transform }),
    ...(state.path === undefined || isReduced ? {} : { d: `path("${state.path}")` }),
  };
}

/** Plays `movement` on `element`; none where a page animates nothing, or when nothing is left. */
export function play(element: Element, movement: MovementPlayed): Animation | undefined {
  if (typeof element.animate !== "function") {
    return undefined;
  }
  const isReduced = motionIsReduced(element);
  const from = frameOf(movement.from, isReduced);
  if (Object.keys(from).length === 0) {
    return undefined;
  }
  return element.animate([from, frameOf(movement.to, isReduced)], {
    duration: isReduced ? Math.min(movement.duration, TOUCH_DURATION) : movement.duration,
    easing: movement.easing,
    ...(movement.delay === undefined ? {} : { delay: movement.delay, fill: "backwards" }),
    ...(movement.isHeld === true ? { fill: "forwards" } : {}),
  });
}
