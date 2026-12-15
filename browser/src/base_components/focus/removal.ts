/**
 * Where the focus goes when the focused element is removed (DSG-5.8): to its next sibling, else
 * to the previous one, else to the heading of its container. A sibling takes the focus itself
 * when it can, else its first element that can; a heading is given `tabindex="-1"` so that it
 * can take the focus without entering the order of Tab.
 */

/** The elements that can take the focus. */
const FOCUSABLE = [
  "a[href]",
  "button:not([disabled])",
  "input:not([disabled]):not([type='hidden'])",
  "select:not([disabled])",
  "textarea:not([disabled])",
  "[tabindex]:not([tabindex='-1'])",
  "[contenteditable='true']",
].join(", ");

/** The headings a container is named by. */
const HEADING = "h1, h2, h3, h4, h5, h6, [role='heading']";

/** The element of `element` that takes the focus: itself when it can, else its first one. */
function focusableIn(element: Element): HTMLElement | null {
  if (element instanceof HTMLElement && element.matches(FOCUSABLE)) {
    return element;
  }
  return element.querySelector<HTMLElement>(FOCUSABLE);
}

/** The first sibling of `element` in the direction of `next` that has an element to focus. */
function siblingTarget(element: Element, next: boolean): HTMLElement | null {
  let sibling = next ? element.nextElementSibling : element.previousElementSibling;
  while (sibling !== null) {
    const target = focusableIn(sibling);
    if (target !== null) {
      return target;
    }
    sibling = next ? sibling.nextElementSibling : sibling.previousElementSibling;
  }
  return null;
}

/** The heading of the nearest container of `element` that has one outside `element`. */
function containerHeading(element: Element): HTMLElement | null {
  for (let container = element.parentElement; container !== null;) {
    const heading = Array.from(container.querySelectorAll<HTMLElement>(HEADING)).find(
      (candidate) => !element.contains(candidate),
    );
    if (heading !== undefined) {
      return heading;
    }
    container = container.parentElement;
  }
  return null;
}

/**
 * The element that takes the focus when `removed`, the focused element or the one that holds it,
 * is removed; none when the document has nothing to take it. Ask before removing it.
 */
export function focusAfterRemoval(removed: Element): HTMLElement | null {
  const sibling = siblingTarget(removed, true) ?? siblingTarget(removed, false);
  if (sibling !== null) {
    return sibling;
  }
  const heading = containerHeading(removed);
  if (heading !== null && !heading.hasAttribute("tabindex")) {
    heading.setAttribute("tabindex", "-1");
  }
  return heading;
}
