/**
 * The page behind a dialog does not scroll (DSG-10.3). The library that draws the dialog also gives the
 * root a property that every element inherits, so the browser works out the look of the whole page
 * again, which costs more than drawing the dialog (PRF-3.26). This one changes the body alone.
 */

/** The dialogs that hold the page still, for each page. */
const holders = new WeakMap<Document, { count: number; readonly release: () => void }>();

/** Whether the browser scrolls a page whose body is still, as on an iPhone: the library knows how. */
export const SCROLLS_ANYWAY: boolean = globalThis.CSS?.supports?.("-webkit-touch-callout", "none");

/** Holds the body of `page` still, with the room of the scroll bar that leaves. */
function hold(page: Document): () => void {
  const { body, documentElement } = page;
  const { overflow, paddingInlineEnd } = body.style;
  const bar = (page.defaultView?.innerWidth ?? 0) - documentElement.clientWidth;
  body.style.overflow = "hidden";
  if (bar > 0 && documentElement.clientWidth > 0) {
    body.style.paddingInlineEnd = `${String(bar)}px`;
  }
  return () => {
    Object.assign(body.style, { overflow, paddingInlineEnd });
  };
}

/** Holds `page` still until the returned function is called, once for each dialog open. */
export function lockScroll(page: Document): () => void {
  const held = holders.get(page) ?? { count: 0, release: hold(page) };
  holders.set(page, held);
  held.count += 1;
  return () => {
    held.count -= 1;
    if (held.count === 0) {
      holders.delete(page);
      held.release();
    }
  };
}
