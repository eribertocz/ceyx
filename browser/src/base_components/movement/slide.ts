/**
 * What slides from its old place to the new one (UXQ-5.1): the mark of the chosen item in tabs and
 * segmented controls, and the content when the bar at the side expands or contracts, or when a line
 * over it comes or goes. And the
 * content of another screen, which fades and rises 8 px while the bars stay, as each choice of a
 * screen does, one after another.
 */
import { motionIsReduced } from "../../design_layer";
import { EASING_ENTER, EASING_MOVE, OPEN_DURATION, RISE, TOUCH_DURATION } from "../timing";
import { play, type MovementPlayed } from "./play";

/** What comes in fades and rises 8 px. */
const ARRIVAL: MovementPlayed = {
  from: { opacity: 0, transform: `translateY(${String(RISE)}px)` },
  to: { opacity: 1, transform: "none" },
  duration: OPEN_DURATION,
  easing: EASING_ENTER,
};

/** Where something is in the window. */
export type Place = Pick<DOMRect, "left" | "top" | "width" | "height">;

/** How long after the one before each choice of a screen comes, in milliseconds (UXQ-5.1). */
const CHOICE_STEP = 30;

/**
 * The choices of a screen come one after another: each fades and rises 8 px. Under reduced motion
 * every one is there from the first frame (REL-6.1).
 */
export function choicesArrive(choices: readonly Element[]): void {
  choices.forEach((choice, index) => {
    if (!motionIsReduced(choice)) {
      play(choice, { ...ARRIVAL, delay: index * CHOICE_STEP });
    }
  });
}

/** The mark slides from `old`, where it was, to where it is now. */
export function slideMark(mark: Element, old: Place): void {
  const now = mark.getBoundingClientRect();
  if (now.width === 0 || old.width === 0) {
    return;
  }
  const by = `translate(${String(old.left - now.left)}px, ${String(old.top - now.top)}px)`;
  const size = `scale(${String(old.width / now.width)}, ${String(old.height / now.height)})`;
  play(mark, {
    from: { transform: `${by} ${size}` },
    to: { transform: "none" },
    duration: OPEN_DURATION,
    easing: EASING_MOVE,
  });
}

/** The mark comes back in from `opacity`, that of the one before it, as it fades out (UXQ-5.2). */
export function showMark(mark: Element, opacity: number): void {
  if (opacity < 1) {
    play(mark, {
      from: { opacity },
      to: { opacity: 1 },
      duration: TOUCH_DURATION,
      easing: EASING_ENTER,
    });
  }
}

/** What slides to its new place, and where its edge was in the window. */
export interface Slide {
  readonly element: HTMLElement;
  readonly old: number;
}

/** The edge that says where something is: its start edge sideways, or its top. */
export type SlideEdge = "left" | "top";

/**
 * Each of `slides` slides from where its `edge` was to where it is now, sideways unless the edge is
 * its top: the last to end.
 */
export function slideFrom(
  slides: readonly Slide[],
  edge: SlideEdge = "left",
): Animation | undefined {
  const axis = edge === "left" ? "X" : "Y";
  let sliding: Animation | undefined;
  for (const { element, old } of slides) {
    for (const running of element.getAnimations?.() ?? []) {
      running.cancel();
    }
    const by = old - element.getBoundingClientRect()[edge];
    if (by !== 0) {
      const from = { transform: `translate${axis}(${String(by)}px)` };
      const way = { duration: OPEN_DURATION, easing: EASING_MOVE };
      sliding = play(element, { from, to: { transform: "none" }, ...way });
    }
  }
  return sliding;
}

/** The content of another screen comes in. */
export function screenArrives(content: Element): void {
  play(content, ARRIVAL);
}
