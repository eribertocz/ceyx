/**
 * A focused element is never fully covered by a sticky, frozen, pinned or floating area
 * (DSG-5.7): the scroll padding of a scrolling area, on each edge, equals the size of the areas
 * that cover that edge. Such an area is marked with `data-covers` and the edge it covers
 * (`top`, `bottom`, `left` or `right`); the browser then scrolls a focused element clear of it.
 * Some browsers leave a focused element where it is while most of it shows, even under one of
 * those areas, so an element that receives the focus under one is also scrolled clear of it, the
 * nearest way, within that same scroll padding. So is a field the keyboard of the device comes over.
 */
import { keepFieldOverKeyboard } from "../device_keyboard";
import { whenResized } from "../resized";

/** An edge of a scrolling area. */
export type Edge = "top" | "bottom" | "left" | "right";

/** The edges, in the order of the CSS properties of the scroll padding. */
export const EDGES: readonly Edge[] = ["top", "right", "bottom", "left"];

/** The attribute that marks an area covering an edge of its scrolling area. */
export const COVERS_ATTRIBUTE = "data-covers";

/** An area that covers an edge, and its size across that edge, in CSS px. */
export interface CoveringArea {
  /** The edge it covers. */
  readonly edge: Edge;
  /**
   * Its height for the top and bottom edges, its width for the left and right ones, with the room
   * between it and the edge when it floats.
   */
  readonly size: number;
}

/** The scroll padding of each edge, in CSS px. */
export type ScrollPadding = Readonly<Record<Edge, number>>;

/** Whether `value` names an edge. */
function isEdge(value: string | null): value is Edge {
  return value !== null && (EDGES as readonly string[]).includes(value);
}

/** The scroll padding that keeps a focused element clear of `areas`: their sizes per edge. */
export function scrollPaddingOf(areas: readonly CoveringArea[]): ScrollPadding {
  const padding = { top: 0, right: 0, bottom: 0, left: 0 };
  for (const { edge, size } of areas) {
    padding[edge] += size;
  }
  return padding;
}

/** The areas under `container` that cover one of its edges, with their drawn sizes. */
export function coveringAreasOf(container: ParentNode): readonly CoveringArea[] {
  const areas: CoveringArea[] = [];
  for (const element of container.querySelectorAll(`[${COVERS_ATTRIBUTE}]`)) {
    const edge = element.getAttribute(COVERS_ATTRIBUTE);
    if (isEdge(edge)) {
      const box = element.getBoundingClientRect();
      const size = edge === "top" || edge === "bottom" ? box.height : box.width;
      const room = Number.parseFloat(getComputedStyle(element)[edge]);
      areas.push({ edge, size: size + (Number.isFinite(room) ? room : 0) });
    }
  }
  return areas;
}

/** Whether the rectangles `first` and `second` share some area. */
function overlap(first: DOMRect, second: DOMRect): boolean {
  return (
    first.left < second.right &&
    second.left < first.right &&
    first.top < second.bottom &&
    second.top < first.bottom
  );
}

/** Whether `element` lies, at least in part, under one of the areas under `container`. */
function isCovered(element: Element, container: ParentNode): boolean {
  const box = element.getBoundingClientRect();
  for (const area of container.querySelectorAll(`[${COVERS_ATTRIBUTE}]`)) {
    if (!area.contains(element) && overlap(box, area.getBoundingClientRect())) {
      return true;
    }
  }
  return false;
}

/**
 * Keep the scroll padding of `scrolling` equal to the areas under it that cover its edges, now
 * and whenever one of them changes size, and scroll an element that receives the focus under one
 * of them clear of it; returns the function that stops both.
 */
export function keepFocusClear(scrolling: HTMLElement): () => void {
  const apply = (): void => {
    const padding = scrollPaddingOf(coveringAreasOf(scrolling));
    for (const edge of EDGES) {
      scrolling.style.setProperty(`scroll-padding-${edge}`, `${padding[edge]}px`);
    }
  };
  apply();
  const stop = whenResized(scrolling.querySelectorAll(`[${COVERS_ATTRIBUTE}]`), apply);
  const reveal = (event: FocusEvent): void => {
    const target = event.target;
    if (target instanceof Element && isCovered(target, scrolling)) {
      target.scrollIntoView({ block: "nearest", inline: "nearest" });
    }
  };
  scrolling.addEventListener("focusin", reveal);
  const stopKeyboard = keepFieldOverKeyboard();
  return () => {
    stop();
    stopKeyboard();
    scrolling.removeEventListener("focusin", reveal);
  };
}
