/**
 * Where the focus goes when a dialog of a row closes (NAV-15.4, DSG-5.8): back to the menu button
 * of the row, or, when the row left its list, to the heading of the list: that of the area for a
 * person, that of the section for a personal folder.
 */
import { focusAfterRemoval } from "../../base_components";

/** Where the focus goes when `element`, about to leave, holds it; none without an element. */
export function focusBeside(element: Element | null | undefined): HTMLElement | null {
  return element instanceof Element ? focusAfterRemoval(element) : null;
}

/** Gives the focus to the menu button of the row `key` in `area`, or to the heading of its list. */
export function focusRow(area: HTMLElement | undefined, key: string): void {
  const button = area?.querySelector<HTMLElement>(
    `[data-row="${CSS.escape(key)}"] [aria-haspopup='menu']`,
  );
  const heading = key.startsWith("folder ")
    ? area?.querySelector("h3")
    : area?.closest("section")?.querySelector("h2");
  heading?.setAttribute("tabindex", "-1");
  (button ?? heading)?.focus();
}
