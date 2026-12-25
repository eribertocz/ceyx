/**
 * What slides from its old place to the new one (UXQ-5.1): the mark of the chosen item in tabs and
 * segmented controls, and the content when the bar at the side expands or contracts, or when a line
 * over it comes or goes. And the
 * content of another screen, which fades and rises 8 px while the bars stay, as each choice of a
 * screen does, one after another.
 */
import { motionIsReduced } from "../../design_layer";
import { afterDrawn, afterMovement } from "../after_paint.svelte";
import {
  EASING_ENTER,
  EASING_MOVE,
  MOVE_DURATION,
  OPEN_DURATION,
  RISE,
  TOUCH_DURATION,
} from "../timing";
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
 * A screen that asks for a choice starts: its title, the line under it and its choices, in this
 * order, come one after another, each with a fade and a rise of 8 px. Under reduced motion every one
 * is there from the first frame (REL-6.1).
 */
export function choicesArrive(choices: readonly Element[]): void {
  choices.forEach((choice, index) => {
    if (!motionIsReduced(choice)) {
      play(choice, { ...ARRIVAL, duration: MOVE_DURATION, delay: index * CHOICE_STEP });
    }
  });
}

/** The way of a mark from `old`, where it was, to where it is now; none when it has no size. */
function wayOf(mark: Element, old: Place): MovementPlayed | undefined {
  const now = mark.getBoundingClientRect();
  if (now.width === 0 || old.width === 0) {
    return undefined;
  }
  const by = `translate(${String(old.left - now.left)}px, ${String(old.top - now.top)}px)`;
  const size = `scale(${String(old.width / now.width)}, ${String(old.height / now.height)})`;
  return {
    from: { transform: `${by} ${size}` },
    to: { transform: "none" },
    duration: OPEN_DURATION,
    easing: EASING_MOVE,
  };
}

/** The mark slides from `old`, where it was, to where it is now. */
export function slideMark(mark: Element, old: Place): void {
  const way = wayOf(mark, old);
  if (way !== undefined) {
    play(mark, way);
  }
}

/**
 * The mark slides from `old` once what the press opened is drawn: drawing it would take frames of the
 * way (UXQ-5.2, UXQ-5.3). Until then it stays where it was. Where it is now is measured in the frame that
 * draws it, so that the press never lays out the page by itself (PRF-3.26).
 */
export function slideOnceDrawn(mark: HTMLElement, old: Place): void {
  requestAnimationFrame(() => {
    const way = wayOf(mark, old);
    if (way === undefined || typeof mark.animate !== "function" || motionIsReduced(mark)) {
      return;
    }
    mark.style.transform = way.from.transform ?? "";
    afterDrawn(() => {
      mark.style.removeProperty("transform");
      play(mark, way);
    });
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

/** The row of a list that has its surface, for the light that follows it (REL-6.1). */
export interface LitRow {
  /** The list. */
  readonly list: HTMLElement;
  /** The middle of the row from the top of the list, in CSS px. */
  readonly middle: number;
}

/**
 * Puts the light that follows a choice at `height`, in CSS px. It goes there from where it is at
 * this moment (UXQ-5.2), by a transition of `movement.css`, which no script waits for or reads. With
 * `isStill` it is there at once, unless it is still seen as it fades out.
 */
export function putAtHeight(light: HTMLElement, height: number, isStill: boolean): void {
  const isAtOnce = isStill && Number(getComputedStyle(light).opacity) === 0;
  light.toggleAttribute("data-still", isAtOnce);
  light.style.setProperty("--height", `${String(height)}px`);
  if (isAtOnce) {
    // Its new place is taken before it may move again.
    light.getBoundingClientRect();
    light.removeAttribute("data-still");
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

/**
 * The content of another screen comes in. It stays a layer of its own until nothing moves: made part
 * of the page again when it ends, it would be painted whole in the middle of what still moves, such as
 * the mark of the tabs (UXQ-5.3).
 */
export function screenArrives(content: HTMLElement): void {
  const arriving = play(content, ARRIVAL);
  if (arriving === undefined) {
    return;
  }
  content.style.willChange = "opacity, transform";
  const release = (): void => {
    afterMovement(() => {
      content.style.removeProperty("will-change");
    });
  };
  arriving.addEventListener("finish", release);
  arriving.addEventListener("cancel", release);
}
