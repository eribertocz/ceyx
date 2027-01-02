/**
 * A page that is laid out, for the tests of the components: `jsdom` gives every box a size of 0, and a
 * panel without a size draws no figure. A panel has the size of the box the test gives, and each part
 * inside it a height of one line.
 */
import type { Box } from "../../../src/engines/panel/size_class";

/** The height of a part of a card, in CSS px. */
const LINE = 24;

/** Gives the panels of the page the size `box`; the returned function takes it back. */
export function layOut(box: Box): () => void {
  const isPanel = (element: HTMLElement): boolean =>
    element.matches("[data-panel-state], [data-panel-state] > .body");
  const sizes = {
    offsetWidth: (element: HTMLElement) => (isPanel(element) ? box.width : 60),
    offsetHeight: (element: HTMLElement) => (isPanel(element) ? box.height : LINE),
    clientWidth: (element: HTMLElement) => (isPanel(element) ? box.width : 60),
    clientHeight: (element: HTMLElement) => (isPanel(element) ? box.height : LINE),
  };
  const before = Object.keys(sizes).map(
    (name) => [name, Object.getOwnPropertyDescriptor(HTMLElement.prototype, name)] as const,
  );
  for (const [name, sizeOf] of Object.entries(sizes)) {
    Object.defineProperty(HTMLElement.prototype, name, {
      configurable: true,
      get(this: HTMLElement) {
        return sizeOf(this);
      },
    });
  }
  return () => {
    for (const [name, descriptor] of before) {
      if (descriptor === undefined) {
        Reflect.deleteProperty(HTMLElement.prototype, name);
      } else {
        Object.defineProperty(HTMLElement.prototype, name, descriptor);
      }
    }
  };
}
