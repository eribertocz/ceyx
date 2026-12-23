/**
 * The rows a List with columns draws (DSG-10.3): only those in view, and a margin, through
 * `@tanstack/virtual-core`, whose door is this module (technology 9.2). The page scrolls, and the
 * list with it: the view is the window. Every row has one height (DSG-11.2), read from a row of
 * the page; the rows not drawn are the room above and below the drawn ones, so that the scroll bar
 * and the counts stay true.
 */
import { Virtualizer } from "@tanstack/virtual-core";

import { TOKENS_DOCUMENT } from "../design_layer";

/** The rows drawn beyond the edges of the view, on each side. */
const MARGIN_ROWS = 6;

/** The size of a `rem` in CSS px while the page has drawn nothing. */
const ROOT_SIZE = 16;

/** A row drawn: its index in the list, from 0. */
export interface DrawnRow {
  /** Its index in the list, from 0. */
  readonly index: number;
}

/** The room above the first drawn row and below the last, in CSS px. */
export interface Room {
  /** Above the first drawn row. */
  readonly before: number;
  /** Below the last drawn row. */
  readonly after: number;
}

/** The rows in view, without the margin: the first and the last, by their index. */
export interface RowsInView {
  readonly first: number;
  readonly last: number;
}

/** The height of a comfortable row in CSS px, from the tokens document, for a page not drawn. */
function comfortableRow(): number {
  const measure = TOKENS_DOCUMENT.row.comfortable.$value;
  return ROOT_SIZE * (typeof measure === "object" ? measure.value : Number.parseFloat(measure));
}

/** The rows in view of a list the page scrolls, and the room around them. */
export class RowWindow {
  /** The rows drawn, in order. */
  drawn = $state<readonly DrawnRow[]>([]);
  /** The room above and below them. */
  room = $state<Room>({ before: 0, after: 0 });
  /** The rows in view; none when the list is out of the window. */
  inView = $state<RowsInView | undefined>();

  #virtualizer: Virtualizer<HTMLElement, HTMLElement> | undefined;

  /**
   * Follow the scrolling of the page under `rows`, the element that holds the `count` rows of a
   * list, each as high as `sample`; the returned function stops it.
   */
  attach(rows: HTMLElement, sample: HTMLElement, count: number): () => void {
    const height = (): number => sample.getBoundingClientRect().height || comfortableRow();
    const view = rows.ownerDocument.defaultView ?? globalThis.window;
    const virtualizer = new Virtualizer<HTMLElement, HTMLElement>({
      count,
      getScrollElement: () => rows,
      estimateSize: height,
      overscan: MARGIN_ROWS,
      initialRect: { width: 0, height: view.innerHeight },
      scrollToFn: () => undefined,
      observeElementRect: (_, report) => {
        const measure = (): void => {
          report({ width: view.innerWidth, height: view.innerHeight });
        };
        const resized = (): void => {
          virtualizer.measure();
          measure();
        };
        measure();
        view.addEventListener("resize", resized);
        return () => {
          view.removeEventListener("resize", resized);
        };
      },
      observeElementOffset: (_, report) => {
        const measure = (): void => {
          report(Math.max(0, -rows.getBoundingClientRect().top), false);
        };
        measure();
        view.addEventListener("scroll", measure, { passive: true, capture: true });
        return () => {
          view.removeEventListener("scroll", measure, { capture: true });
        };
      },
      onChange: (instance) => {
        this.#read(instance);
      },
    });
    this.#virtualizer = virtualizer;
    const stop = virtualizer._didMount();
    virtualizer._willUpdate();
    this.#read(virtualizer);
    return () => {
      stop();
      this.#virtualizer = undefined;
    };
  }

  /** The list now has `count` rows. */
  resize(count: number): void {
    const virtualizer = this.#virtualizer;
    if (virtualizer === undefined) {
      return;
    }
    virtualizer.setOptions({ ...virtualizer.options, count });
    virtualizer._willUpdate();
    this.#read(virtualizer);
  }

  #read(virtualizer: Virtualizer<HTMLElement, HTMLElement>): void {
    const items = virtualizer.getVirtualItems();
    const first = items[0];
    const last = items[items.length - 1];
    this.drawn = items.map((item) => ({ index: item.index }));
    this.room = {
      before: first?.start ?? 0,
      after: last === undefined ? 0 : virtualizer.getTotalSize() - last.end,
    };
    const range = virtualizer.range;
    this.inView = range === null ? undefined : { first: range.startIndex, last: range.endIndex };
  }
}
