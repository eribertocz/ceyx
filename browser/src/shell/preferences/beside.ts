/**
 * Where the control of a row of Preferences stands (NAV-14.3): beside its label, or under it where the
 * label or its hint would take more than two lines beside it. Each time the row is laid out with
 * the control beside and read, so that where the control is now never counts, and a row does not
 * go back and forth between the two.
 */
import { whenResized } from "../../base_components";

/** The most lines the label or its hint takes beside the control. */
const MOST_LINES = 2;

/** The attribute of a row whose control is under its label. */
const STACKED = "stacked";

/** How many lines the text of `element` takes as it is drawn. */
function linesOf(element: Element): number {
  const text = document.createRange();
  text.selectNodeContents(element);
  const height = text.getBoundingClientRect().height;
  return Math.round(height / Number.parseFloat(getComputedStyle(element).lineHeight));
}

/** Puts the control of `row` where its label and its hint are read best. */
function place(row: HTMLElement): void {
  delete row.dataset[STACKED];
  const texts = [...row.querySelectorAll("[data-part='label'], .hint")];
  if (texts.some((text) => linesOf(text) > MOST_LINES)) {
    row.dataset[STACKED] = "";
  }
}

/**
 * Places the control of `row` now and whenever that may change, until the returned function is
 * called: when `room`, as wide as the row, or the text in it changes size, which the browser tells
 * before it paints; and when a control that no longer fits is drawn as another.
 */
export function followBeside(row: HTMLElement, room: HTMLElement): () => void {
  const again = (): void => {
    place(row);
  };
  const stop = whenResized([room, ...room.children], again);
  const others = new MutationObserver(again);
  others.observe(row, { childList: true });
  return () => {
    stop();
    others.disconnect();
    delete row.dataset[STACKED];
  };
}
