/**
 * What changes size on the page, watched with the `ResizeObserver` of the browser. It is the one
 * place that asks for it: a page without one, which draws nothing, is told of no change.
 */

/** Run `act` whenever one of `elements` changes size; the returned function stops it. */
export function whenResized(elements: Iterable<Element>, act: () => void): () => void {
  if (typeof ResizeObserver === "undefined") {
    return () => undefined;
  }
  const observer = new ResizeObserver(act);
  for (const element of elements) {
    observer.observe(element);
  }
  return () => {
    observer.disconnect();
  };
}

/**
 * Run `act` in the frame that first draws `elements`, before it is painted, and then whenever one of
 * them changes size; the returned function stops it. They are watched once they are laid out: WebKit
 * tells of an element watched before as if it had no size, and again in the same frame, which it
 * calls a loop.
 */
export function onceDrawnAndResized(elements: Iterable<Element>, act: () => void): () => void {
  if (typeof ResizeObserver === "undefined") {
    return () => undefined;
  }
  let stop = (): void => undefined;
  const frame = requestAnimationFrame(() => {
    act();
    stop = whenResized(elements, act);
  });
  return () => {
    cancelAnimationFrame(frame);
    stop();
  };
}
