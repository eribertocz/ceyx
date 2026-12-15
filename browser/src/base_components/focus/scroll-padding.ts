/**
 * A focused element is never fully covered by a sticky, frozen, pinned or floating area
 * (DSG-5.7): the scroll padding of a scrolling area, on each edge, equals the size of the areas
 * that cover that edge. Such an area is marked with `data-covers` and the edge it covers
 * (`top`, `bottom`, `left` or `right`); the browser then scrolls a focused element clear of it.
 */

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
  /** Its height for the top and bottom edges, its width for the left and right ones. */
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
      areas.push({ edge, size: edge === "top" || edge === "bottom" ? box.height : box.width });
    }
  }
  return areas;
}

/**
 * Keep the scroll padding of `scrolling` equal to the areas under it that cover its edges, now
 * and whenever one of them changes size; returns the function that stops it.
 */
export function keepFocusClear(scrolling: HTMLElement): () => void {
  const apply = (): void => {
    const padding = scrollPaddingOf(coveringAreasOf(scrolling));
    for (const edge of EDGES) {
      scrolling.style.setProperty(`scroll-padding-${edge}`, `${padding[edge]}px`);
    }
  };
  apply();
  const observer = new ResizeObserver(apply);
  for (const element of scrolling.querySelectorAll(`[${COVERS_ATTRIBUTE}]`)) {
    observer.observe(element);
  }
  return () => {
    observer.disconnect();
  };
}
