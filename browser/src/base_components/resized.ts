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
