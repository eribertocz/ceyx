/// <reference lib="esnext.disposable" />
/**
 * The controls of a screen, found on it (UXQ-1.3): every press a person can make there, once for
 * each kind. The rows of a list have the same controls, so the first row stands for all.
 */
import type { Locator, Page } from "@playwright/test";

/** The attribute that numbers the controls found. */
const MARK = "data-speed-control";

/** A control of a screen. */
export interface Control {
  /** Its number on the screen, the same each time the screen is opened. */
  readonly number: number;
  /** Its kind, one of each on a screen: rows of a list have controls of the same kinds. */
  readonly kind: string;
  /** Its name in the report. */
  readonly name: string;
}

/**
 * Finds the controls a person can press on `page` now, and numbers them. While a menu or a dialog
 * is open they are its own: it takes the presses.
 */
export function controlsOf(page: Page): Promise<Control[]> {
  return page.evaluate((mark) => {
    /** What a person can press: a hidden radio or checkbox is pressed through its label. */
    const PRESSED = [
      "a[href]",
      "button",
      "label:has(input)",
      "input:not([type=radio], [type=checkbox], [type=file])",
      "select",
      "textarea",
      "[role=menuitem]",
      "[role=treeitem]",
      "[role=checkbox]",
      "[role=combobox]",
      "[role=option]",
    ].join(",");
    const isShown = (element: Element): boolean => {
      const { width, right, bottom } = element.getBoundingClientRect();
      // A link that waits outside the page until it has the focus is no press of a finger.
      const isInPage = right + scrollX > 0 && bottom + scrollY > 0;
      const visible = { visibilityProperty: true, opacityProperty: true };
      return element.checkVisibility(visible) && width > 1 && isInPage;
    };
    for (const marked of document.querySelectorAll(`[${mark}]`)) {
      marked.removeAttribute(mark);
    }
    const layers = [...document.querySelectorAll("[role=menu],[role=dialog],[role=alertdialog]")];
    const layer = layers.filter(isShown).at(-1) ?? document.body;
    const kinds = new Set<string>();
    const found: { number: number; kind: string; name: string }[] = [];
    for (const element of layer.querySelectorAll(PRESSED)) {
      if (!isShown(element) || element.matches(":disabled, [aria-disabled=true]")) {
        continue;
      }
      const row = element.closest("[role=row], [role=treeitem], [data-item], li");
      const text = (element.getAttribute("aria-label") ?? element.textContent ?? "").trim();
      const component = element.closest("[data-component]")?.getAttribute("data-component");
      const place = row === null ? text : [...row.querySelectorAll(PRESSED)].indexOf(element);
      const role = element.getAttribute("role") ?? element.tagName;
      const kind = [component, role, row?.getAttribute("role"), place].join(" ");
      if (kinds.has(kind)) {
        continue;
      }
      kinds.add(kind);
      const number = found.length;
      element.setAttribute(mark, String(number));
      found.push({ number, kind, name: `${component ?? role} "${text.slice(0, 40)}"` });
    }
    return found;
  }, MARK);
}

/** The control numbered `number` on `page`. */
export function controlOf(page: Page, number: number): Locator {
  return page.locator(`[${MARK}="${String(number)}"]`);
}
