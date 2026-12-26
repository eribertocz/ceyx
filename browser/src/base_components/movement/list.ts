/**
 * The movement of a list (UXQ-5.1): an item that enters or leaves fades, and the others slide to
 * their place. The places are kept just before the list changes and compared just after, from
 * where each item is, so that a change in the middle of another one has no jump (UXQ-5.2). An item
 * that left goes away as a picture of itself. Scrolling a list is not a change of it.
 */
import { EASING_MOVE, OPEN_DURATION } from "../timing";
import { ghostOf, removeAfter } from "./ghost";
import { play } from "./play";

/** The attribute that tells the items of a list apart. */
export const KEY_ATTRIBUTE = "data-key";

/** Where an item was, from the corner of its list. */
interface Place {
  readonly element: HTMLElement;
  readonly left: number;
  readonly top: number;
  readonly width: number;
  readonly height: number;
}

/** The way of every movement of a list. */
const WAY = { duration: OPEN_DURATION, easing: EASING_MOVE };

/** The items of `list` and where each one is. */
function placesOf(list: HTMLElement): Map<string, Place> {
  const corner = list.getBoundingClientRect();
  const places = new Map<string, Place>();
  for (const element of list.querySelectorAll<HTMLElement>(`[${KEY_ATTRIBUTE}]`)) {
    const { left, top, width, height } = element.getBoundingClientRect();
    places.set(element.getAttribute(KEY_ATTRIBUTE) ?? "", {
      element,
      left: left - corner.left,
      top: top - corner.top,
      width,
      height,
    });
  }
  return places;
}

/** Shows the item that was at `place` going away in `list`. */
function leave(list: HTMLElement, place: Place): void {
  const ghost = ghostOf(place.element);
  Object.assign(ghost.style, {
    position: "absolute",
    insetInlineStart: `${String(place.left)}px`,
    insetBlockStart: `${String(place.top)}px`,
    inlineSize: `${String(place.width)}px`,
    blockSize: `${String(place.height)}px`,
    pointerEvents: "none",
  });
  list.appendChild(ghost);
  removeAfter(ghost, play(ghost, { from: { opacity: 1 }, to: { opacity: 0 }, ...WAY }));
}

/** Shows `element`, which is new in its list, coming in. */
function enter(element: HTMLElement): void {
  play(element, { from: { opacity: 0 }, to: { opacity: 1 }, ...WAY });
}

/**
 * Stops what moves of `list` itself, the items at `places`: asked for once for them all, as each
 * question makes the browser look at the whole page (PRF-3.26).
 */
function stop(list: HTMLElement, places: Iterable<Place>): void {
  const items = new Set<unknown>(Array.from(places, ({ element }) => element));
  for (const running of list.getAnimations({ subtree: true })) {
    const { effect } = running;
    if (effect !== null && "target" in effect && items.has(effect.target)) {
      running.cancel();
    }
  }
}

/**
 * The movement of one list, whose element places its children (`position: relative`). A list that
 * is not in the page, or has left it, does not move.
 */
export class ListMovement {
  #before: ReadonlyMap<string, Place> | undefined;

  /** The list is about to change: where its items are now is kept. */
  keep(list: HTMLElement | null | undefined): void {
    this.#before =
      list === undefined || list === null || typeof list.animate !== "function"
        ? undefined
        : placesOf(list);
  }

  /** The list changed: what stayed slides, what is new comes in, and what left goes. */
  move(list: HTMLElement | null | undefined): void {
    const before = this.#before;
    this.#before = undefined;
    if (list === undefined || list === null || before === undefined || before.size === 0) {
      return;
    }
    stop(list, before.values());
    const after = placesOf(list);
    for (const [key, place] of after) {
      const old = before.get(key);
      const left = (old?.left ?? place.left) - place.left;
      const top = (old?.top ?? place.top) - place.top;
      if (old === undefined) {
        enter(place.element);
      } else if (left !== 0 || top !== 0) {
        const from = { transform: `translate(${String(left)}px, ${String(top)}px)` };
        play(place.element, { from, to: { transform: "none" }, ...WAY });
      }
    }
    for (const [key, place] of before) {
      if (!after.has(key)) {
        leave(list, place);
      }
    }
  }

  /** The items of `list` whose keys are `keys` were drawn after the list changed: they come in. */
  enter(list: HTMLElement | null, keys: ReadonlySet<string>): void {
    if (typeof list?.animate !== "function") {
      return;
    }
    for (const element of list.querySelectorAll<HTMLElement>(`[${KEY_ATTRIBUTE}]`)) {
      if (keys.has(element.getAttribute(KEY_ATTRIBUTE) ?? "")) {
        enter(element);
      }
    }
  }
}
