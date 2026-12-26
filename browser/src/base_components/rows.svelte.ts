/**
 * The rows a List with columns draws (DSG-10.3): only those in view, and a margin, through
 * `@tanstack/virtual-core`, whose door is this module (technology 9.2). The page scrolls, and the
 * list with it: the view is the window. Every row has one height (DSG-11.2), read from a row of
 * the page; the rows not drawn are the room above and below the drawn ones, so that the scroll bar
 * and the counts stay true.
 */
import { Virtualizer } from "@tanstack/virtual-core";

import { TOKENS_DOCUMENT } from "../design_layer";
import { afterMovement, afterPaint, isAnythingMoving, isLaidOut } from "./after_paint.svelte";
import { whenResized } from "./resized";

/** The rows drawn beyond the edges of the view, on each side. */
const MARGIN_ROWS = 6;

/** The most rows drawn in one task. */
const ROWS_AT_ONCE = 6;

/** The most rows drawn in one task with the rest of a screen that comes in. */
const ROWS_AT_FIRST = 3;

/** The most rows drawn in one task while something moves, so that it takes less than a frame. */
const ROWS_IN_A_FRAME = 2;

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

/** How many rows `rows` holds, from its first to its last. */
function rowCount(rows: RowsInView): number {
  return rows.last - rows.first + 1;
}

/** The first and the last of the rows `drawn`; none when none is. */
function rowsOf(drawn: readonly DrawnRow[]): RowsInView | undefined {
  const [first, last] = [drawn[0], drawn[drawn.length - 1]];
  return first === undefined || last === undefined
    ? undefined
    : { first: first.index, last: last.index };
}

/** Whether the rows `drawn` are all those in `view`. */
function holds(drawn: RowsInView, view: RowsInView | undefined): boolean {
  return view === undefined || (drawn.first <= view.first && drawn.last >= view.last);
}

/**
 * The rows to draw now, of the rows `wanted`: those already drawn and at most `atOnce` more,
 * the ones in view first, so that a long list is drawn in short tasks (PRF-3.26).
 */
export function nextRows(
  drawn: RowsInView | undefined,
  wanted: RowsInView,
  inView: RowsInView | undefined,
  atOnce = ROWS_AT_ONCE,
): RowsInView {
  const start = Math.max(wanted.first, Math.min(inView?.first ?? wanted.first, wanted.last));
  const isKept = drawn !== undefined && drawn.first <= wanted.last && drawn.last >= wanted.first;
  const kept = isKept
    ? { first: Math.max(drawn.first, wanted.first), last: Math.min(drawn.last, wanted.last) }
    : { first: start, last: start - 1 };
  // What was drawn may stand under the view: the rows in view above it come before the ones below.
  const above = Math.min(atOnce, Math.max(0, kept.first - start));
  const below = Math.min(atOnce - above, wanted.last - kept.last);
  const rest = Math.min(atOnce - above - below, kept.first - above - wanted.first);
  return { first: kept.first - above - rest, last: kept.last + below };
}

/** What a list drew until now, which says how many rows come next. */
interface Drawing {
  /** Whether a row was drawn. */
  readonly isStarted: boolean;
  /** Whether the rows in view were drawn once. */
  readonly isDrawn: boolean;
  /** Whether a row in view is still to draw. */
  readonly isViewMissing: boolean;
}

/**
 * How many rows are drawn in one task now. The first one comes alone, as its task also makes the
 * list. Once a list was drawn, a person who scrolls far sees the room of the rows still to draw,
 * so nothing that moves, such as the name of a person that comes late in a row, makes them wait.
 */
function rowsAtOnce({ isStarted, isDrawn, isViewMissing }: Drawing): number {
  if (!isStarted) {
    return 1;
  }
  if (isDrawn && isViewMissing) {
    return ROWS_AT_ONCE;
  }
  if (isAnythingMoving()) {
    return ROWS_IN_A_FRAME;
  }
  return isDrawn ? ROWS_AT_ONCE : ROWS_AT_FIRST;
}

/** The height of a comfortable row in CSS px, from the tokens document, for a page not drawn. */
function comfortableRow(): number {
  const measure = TOKENS_DOCUMENT.row.comfortable.$value;
  return ROOT_SIZE * (typeof measure === "object" ? measure.value : Number.parseFloat(measure));
}

/** The rows in view of a list the page scrolls, and the room around them. */
export class RowWindow {
  /** The rows drawn, in order. */
  drawn = $state.raw<readonly DrawnRow[]>([]);
  /** The room above and below them. */
  room = $state<Room>({ before: 0, after: 0 });
  /** The rows in view; none when the list is out of the window. */
  inView = $state<RowsInView | undefined>();

  /** Whether the rows in view were drawn once: until then what was awaited is not whole. */
  isDrawn = $state(false);
  /** The first rows drawn of those that came at the end of the list, so that they come in. */
  added = $state.raw<RowsInView | undefined>();

  #virtualizer: Virtualizer<HTMLElement, HTMLElement> | undefined;
  /** Whether the page is laid out; else every row is drawn at once. */
  #isLaidOut = false;
  /** Whether the first row may be drawn. */
  #hasBegun = false;
  /** Stops drawing the rows still to draw. */
  #stopGrowing: (() => void) | undefined;

  /**
   * Follow the scrolling of the page under `rows`, the element that holds the `count` rows of a
   * list, each as high as `sample`; the returned function stops it.
   */
  attach(rows: HTMLElement, sample: HTMLElement, count: number): () => void {
    this.#isLaidOut = isLaidOut();
    this.isDrawn = !this.#isLaidOut;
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
        if (this.#hasBegun) {
          this.#read(instance);
        }
      },
    });
    this.#virtualizer = virtualizer;
    const stop = virtualizer._didMount();
    let measured = height();
    const watched = whenResized([sample], () => {
      // The first time it is told, nothing changed: to measure again would draw rows in that frame.
      const now = height();
      if (now !== measured) {
        measured = now;
        virtualizer.measure();
      }
    });
    virtualizer._willUpdate();
    this.#begin(virtualizer);
    return () => {
      watched();
      stop();
      this.#stopGrowing?.();
      this.#virtualizer = undefined;
      this.#hasBegun = false;
      this.drawn = [];
    };
  }

  /** Scrolls the page until the row at `index` is in the middle of the window, so that it is drawn. */
  reveal(index: number): void {
    const rows = this.#virtualizer?.scrollElement;
    const item = this.#virtualizer?.measurementsCache[index];
    if (this.#isLaidOut && rows !== null && rows !== undefined && item !== undefined) {
      const view = rows.ownerDocument.defaultView ?? globalThis.window;
      const top = rows.getBoundingClientRect().top + item.start;
      view.scrollBy({ top: top - (view.innerHeight - item.size) / 2, behavior: "instant" });
    }
  }

  /**
   * The list now has `count` rows. When what changed is only that some came at its end
   * (`isLonger`), they are drawn in a task of their own.
   */
  resize(count: number, isLonger = false): void {
    const virtualizer = this.#virtualizer;
    if (virtualizer === undefined) {
      return;
    }
    virtualizer.setOptions({ ...virtualizer.options, count });
    virtualizer._willUpdate();
    if (!this.#hasBegun) {
      return;
    }
    const drawn = rowsOf(this.drawn);
    if (isLonger && this.#isLaidOut && drawn !== undefined) {
      this.#lengthen(virtualizer, drawn);
    } else {
      this.#read(virtualizer);
    }
  }

  /**
   * Gives the list the room of the rows that came at its end, and draws them once it was painted:
   * to compare its rows with where they were and to draw new ones is long in one task (PRF-3.26).
   */
  #lengthen(virtualizer: Virtualizer<HTMLElement, HTMLElement>, drawn: RowsInView): void {
    const end = virtualizer.measurementsCache[drawn.last]?.end ?? 0;
    this.room = { before: this.room.before, after: virtualizer.getTotalSize() - end };
    this.#stopGrowing?.();
    this.#stopGrowing = afterPaint(() => {
      this.#read(virtualizer);
      const now = rowsOf(this.drawn);
      if (now !== undefined && now.last > drawn.last) {
        this.added = { first: drawn.last + 1, last: now.last };
      }
    });
  }

  /**
   * Draws the first rows, once the list itself was painted with the room of them all: made in one
   * task, the two are long the first time a list is opened (PRF-3.26).
   */
  #begin(virtualizer: Virtualizer<HTMLElement, HTMLElement>): void {
    const begin = (): void => {
      this.#hasBegun = true;
      this.#read(virtualizer);
    };
    if (this.#isLaidOut) {
      this.room = { before: 0, after: virtualizer.getTotalSize() };
      this.#stopGrowing = afterPaint(begin);
    } else {
      begin();
    }
  }

  /** What was drawn until now. */
  #drawing(): Drawing {
    const drawn = rowsOf(this.drawn);
    return {
      isStarted: drawn !== undefined,
      isDrawn: this.isDrawn,
      isViewMissing: drawn === undefined || !holds(drawn, this.inView),
    };
  }

  #read(virtualizer: Virtualizer<HTMLElement, HTMLElement>): void {
    const items = virtualizer.getVirtualItems();
    const first = items[0];
    const last = items[items.length - 1];
    const range = virtualizer.range;
    this.inView = range === null ? undefined : { first: range.startIndex, last: range.endIndex };
    if (first === undefined || last === undefined) {
      this.drawn = [];
      this.room = { before: 0, after: 0 };
      return;
    }
    const wanted = { first: first.index, last: last.index };
    const next = this.#isLaidOut
      ? nextRows(rowsOf(this.drawn), wanted, this.inView, rowsAtOnce(this.#drawing()))
      : wanted;
    if (next.first !== this.drawn[0]?.index || rowCount(next) !== this.drawn.length) {
      // A row that stays keeps its object, so that nothing in it is worked out again.
      const kept = new Map(this.drawn.map((row) => [row.index, row]));
      this.drawn = Array.from({ length: rowCount(next) }, (_, place) => {
        const index = next.first + place;
        return kept.get(index) ?? { index };
      });
    }
    this.room = {
      before: items[next.first - first.index]?.start ?? 0,
      after: virtualizer.getTotalSize() - (items[next.last - first.index]?.end ?? 0),
    };
    this.isDrawn ||= holds(next, this.inView);
    this.#stopGrowing?.();
    this.#stopGrowing =
      rowCount(next) === rowCount(wanted) ? undefined : this.#grow(virtualizer, next);
  }

  /**
   * Draws what is left of the rows once those of `drawn` are painted. Only the margin left, which
   * nobody sees yet, it waits for a movement to end (UXQ-5.3).
   */
  #grow(virtualizer: Virtualizer<HTMLElement, HTMLElement>, drawn: RowsInView): () => void {
    const read = (): void => {
      this.#read(virtualizer);
    };
    let cancel = afterPaint(() => {
      if (holds(drawn, this.inView)) {
        cancel = afterMovement(read);
      } else {
        read();
      }
    });
    return () => {
      cancel();
    };
  }
}
