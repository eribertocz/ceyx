/**
 * What a thing that left the page leaves behind while it goes (UXQ-5.1, UXQ-5.2): a picture of it,
 * drawn over the page and out of reach of the pointer, the keyboard and a screen reader, so that
 * the act is done at once and only its picture moves.
 */

/** What tells a picture from a thing of the page. */
export const GHOST_ATTRIBUTE = "data-leaving";

/** The attributes that make an element something of the page, which its picture is not. */
const OF_THE_PAGE = [
  "id",
  "for",
  "name",
  "role",
  "href",
  "autofocus",
  "tabindex",
  "data-component",
  "data-key",
  "data-state",
  "data-scope",
  "data-part",
];

/** Takes from `copy` what makes it something of the page, and gives it the value of `original`. */
function quiet(copy: Element, original: Element | undefined): void {
  for (const attribute of [...copy.getAttributeNames()]) {
    if (OF_THE_PAGE.includes(attribute) || attribute.startsWith("aria-")) {
      copy.removeAttribute(attribute);
    }
  }
  if (copy instanceof HTMLInputElement && original instanceof HTMLInputElement) {
    copy.value = original.value;
    copy.checked = original.checked;
  }
}

/** A picture of `element`, not yet in the page. */
export function ghostOf(element: HTMLElement): HTMLElement {
  const ghost = element.cloneNode(true);
  if (!(ghost instanceof HTMLElement)) {
    return element;
  }
  const originals = [element, ...element.querySelectorAll("*")];
  [ghost, ...ghost.querySelectorAll("*")].forEach((copy, index) => {
    quiet(copy, originals[index]);
  });
  ghost.setAttribute(GHOST_ATTRIBUTE, "");
  ghost.setAttribute("aria-hidden", "true");
  ghost.inert = true;
  return ghost;
}

/** Removes `ghost` once `movement` ends, or at once when nothing moves. */
export function removeAfter(ghost: HTMLElement, movement: Animation | undefined): void {
  const remove = (): void => {
    ghost.remove();
  };
  if (movement === undefined) {
    remove();
    return;
  }
  movement.addEventListener("finish", remove);
  movement.addEventListener("cancel", remove);
}
