/**
 * The form of a List with columns (DSG-10.3): its columns side by side, or, under 640 px and where
 * they do not fit in the list's own room, the first one alone with what the screen puts under it. It
 * is decided here for every list, by the room alone and never by the form it has, so that a list
 * does not go back and forth between the two.
 */
import { focusAfterRemoval } from "./focus/removal";
import { onceDrawnAndResized } from "./resized";

/** How much of the width a column takes, beside the others. */
export type ColumnWidth = "name" | "widest" | "wide" | "normal" | "narrow";

/** The least width of each kind of column, and its part of the room that is left. */
const WIDTHS: Readonly<Record<ColumnWidth, readonly [least: string, part: string]>> = {
  // As the others, but never without room for a name after the square of its kind.
  name: ["calc(var(--space-48) * 4)", "1fr"],
  widest: ["calc(var(--space-48) * 7)", "2fr"],
  wide: ["calc(var(--space-48) * 3)", "2fr"],
  normal: ["calc(var(--space-48) + var(--space-32) + var(--space-8))", "1fr"],
  narrow: ["calc(var(--space-48) + var(--space-32) + var(--space-8))", "0.7fr"],
};

/** What this module asks of a column. */
interface Sized {
  /** How much of the width it takes; `normal` when not given. */
  readonly width?: ColumnWidth;
}

/** The template of a grid of `columns`, each with its part of the width. */
export function columnsTemplate(columns: readonly Sized[]): string {
  return columns
    .map(({ width = "normal" }) => `minmax(${WIDTHS[width][0]}, ${WIDTHS[width][1]})`)
    .join(" ");
}

/** The template of `columns` at their least: that of its kind, or the longest word of its header. */
export function leastTemplate(columns: readonly Sized[]): string {
  return columns
    .map(({ width = "normal" }) => `minmax(${WIDTHS[width][0]}, min-content)`)
    .join(" ");
}

/** What scrolls around `element` in its page: a part of it, or none when it is the page itself. */
function scrollerOf(element: HTMLElement): HTMLElement | undefined {
  for (let around = element.parentElement; around !== null; around = around.parentElement) {
    if (["auto", "scroll"].includes(getComputedStyle(around).overflowY)) {
      return around;
    }
  }
  return undefined;
}

/** Whether the scroll bar around `element` takes its room now, or keeps it behind a dialog. */
function hasScrollBar(element: HTMLElement): boolean {
  const scroller = scrollerOf(element);
  if (scroller !== undefined) {
    const { borderInlineStartWidth, borderInlineEndWidth } = getComputedStyle(scroller);
    const borders =
      Number.parseFloat(borderInlineStartWidth) + Number.parseFloat(borderInlineEndWidth);
    return scroller.offsetWidth - borders > scroller.clientWidth;
  }
  const { body, documentElement } = element.ownerDocument;
  const held = Number.parseFloat(getComputedStyle(body).paddingInlineEnd);
  return held > 0 || innerWidth > documentElement.clientWidth;
}

/** Whether the columns of a list fit in its room. */
export class ColumnsRoom {
  /** Whether they do; so it is said until the list is laid out. */
  fits = $state(true);

  /**
   * Follows `room`, an element as wide as the list that scrolls by itself, and `least`, a copy of the
   * columns at their least width. Neither changes with the form of the list. A form changes the
   * height of the page, and with it the scroll bar: the room is always counted as with the bar,
   * which `room` has, or the bar would come and go with the form for ever. It is measured before the
   * first painting, so that no list is seen in the wrong form.
   */
  follow(room: HTMLElement, least: HTMLElement): () => void {
    return onceDrawnAndResized([room, least], () => {
      const width = hasScrollBar(room) ? room.offsetWidth : room.clientWidth;
      this.fits = width === 0 || least.offsetWidth <= width;
    });
  }
}

/** The controls of a row that take the focus. */
const CONTROLS = "a[href], button:not([disabled]), input:not([disabled])";

/** The focus of a list while it changes its form, which may take away what has it (DSG-5.8). */
export class KeptFocus {
  /** The element that has it, and where it goes when that one leaves. */
  #held: { readonly element: Element; readonly row: Element; readonly isAct: boolean } | undefined;

  /** Keeps what has the focus in `list`, before the form changes. */
  keep(list: HTMLElement | null): void {
    const element = document.activeElement;
    const row = element?.closest("[role='row']") ?? null;
    this.#held =
      element === null || row === null || list?.contains(row) !== true
        ? undefined
        : { element, row, isAct: element.closest(".acts") !== null };
  }

  /** Gives it, when what had it left, to what does the same in its row, else beside it. */
  give(): void {
    const held = this.#held;
    this.#held = undefined;
    if (held === undefined || held.element.isConnected) {
      return;
    }
    const { row, isAct } = held;
    const act = isAct ? row.querySelector<HTMLElement>(`.acts :is(${CONTROLS})`) : null;
    const next = act ?? row.querySelector<HTMLElement>(CONTROLS) ?? focusAfterRemoval(row);
    next?.focus({ preventScroll: true });
  }
}
