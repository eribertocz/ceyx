/**
 * What slides from its old place to the new one (UXQ-5.1): the mark of the chosen item in tabs and
 * segmented controls, and the content when the bar at the side expands or contracts, or when a line
 * over it comes or goes. And the
 * content of another screen, which fades and rises 8 px while the bars stay.
 */
import { EASING_ENTER, EASING_MOVE, OPEN_DURATION, RISE } from "../timing";
import { play } from "./play";

/** Where something is in the window. */
export type Place = Pick<DOMRect, "left" | "top" | "width" | "height">;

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
  play(content, {
    from: { opacity: 0, transform: `translateY(${String(RISE)}px)` },
    to: { opacity: 1, transform: "none" },
    duration: OPEN_DURATION,
    easing: EASING_ENTER,
  });
}
