/**
 * The rows a List with columns draws (DSG-10.3): only those in view, and a margin, through
 * `@tanstack/virtual-core`, whose door is this module (technology 9.2). Every row has the height
 * of a row of the density (`--row`, DSG-5.4); the rows not drawn are the room above and below the
 * drawn ones, so that the scroll bar and the counts stay true.
 */
import {
  Virtualizer,
  elementScroll,
  observeElementOffset,
  observeElementRect,
} from "@tanstack/virtual-core";

import { TOKENS_DOCUMENT } from "../design_layer";

/** The rows drawn beyond the edges of the view, on each side. */
const MARGIN_ROWS = 4;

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

/** The height of a comfortable row in CSS px, from the tokens document, for a page not drawn. */
function comfortableRow(): number {
  const measure = TOKENS_DOCUMENT.row.comfortable.$value;
  return typeof measure === "object" ? measure.value : Number.parseFloat(measure);
}

/** The height of a row of the density on `element`, in CSS px. */
function rowHeightOn(element: Element): number {
  const height = Number.parseFloat(getComputedStyle(element).getPropertyValue("--row"));
  return Number.isFinite(height) && height > 0 ? height : comfortableRow();
}

/** The rows in view of a list that scrolls, and the room around them. */
export class RowWindow {
  /** The rows drawn, in order. */
  drawn = $state<readonly DrawnRow[]>([]);
  /** The room above and below them. */
  room = $state<Room>({ before: 0, after: 0 });

  #virtualizer: Virtualizer<HTMLElement, HTMLElement> | undefined;

  /**
   * Follow the scrolling of `element`, a list of `count` rows under one row of headers that stays
   * in view; the returned function stops it. While the page has not drawn it, the view is taken
   * to hold `rowsInView` rows.
   */
  attach(element: HTMLElement, count: number, rowsInView: number): () => void {
    const height = rowHeightOn(element);
    const viewHeight = height * (rowsInView + 1);
    const virtualizer = new Virtualizer<HTMLElement, HTMLElement>({
      count,
      getScrollElement: () => element,
      estimateSize: () => height,
      overscan: MARGIN_ROWS,
      scrollMargin: height,
      initialRect: { width: 0, height: viewHeight },
      scrollToFn: elementScroll,
      observeElementRect: (instance, report) =>
        observeElementRect(instance, (rect) => {
          report(rect.height > 0 ? rect : { width: rect.width, height: viewHeight });
        }),
      observeElementOffset,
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
    const margin = virtualizer.options.scrollMargin;
    this.room = {
      before: first === undefined ? 0 : first.start - margin,
      after: last === undefined ? 0 : virtualizer.getTotalSize() - (last.end - margin),
    };
  }
}
