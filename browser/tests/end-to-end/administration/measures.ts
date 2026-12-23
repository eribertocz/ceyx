// What the tests of the finish measure in a page as it is drawn (DSG-11, DSG-12): where a text
// starts and ends, the boxes of elements, and the colors and the contrast of what is read.
import type { Locator } from "@playwright/test";

import { contrastRatio } from "../../../src/design_layer/appearance/contrast";

/** A box, in CSS px. */
export interface Box {
  readonly left: number;
  readonly right: number;
  readonly top: number;
  readonly bottom: number;
  readonly width: number;
  readonly height: number;
}

/** The box of each element of `elements`, in their order. */
export function boxesOf(elements: Locator): Promise<Box[]> {
  return elements.evaluateAll((found) =>
    found.map((element) => {
      const { left, right, top, bottom, width, height } = element.getBoundingClientRect();
      return { left, right, top, bottom, width, height };
    }),
  );
}

/** Where the text of each element of `elements` starts and ends; none for one without a text. */
export function textEdges(
  elements: Locator,
): Promise<(readonly [start: number, end: number] | undefined)[]> {
  return elements.evaluateAll((found) =>
    found.map((element) => {
      const walker = document.createTreeWalker(element, NodeFilter.SHOW_TEXT);
      for (let node = walker.nextNode(); node !== null; node = walker.nextNode()) {
        const range = document.createRange();
        range.selectNodeContents(node);
        const box = range.getBoundingClientRect();
        const isRead =
          node.parentElement?.closest("[hidden], [aria-hidden='true'], [role='tooltip']") === null;
        if (isRead && box.width > 1 && (node.textContent ?? "").trim() !== "") {
          return [box.left, box.right] as const;
        }
      }
      return undefined;
    }),
  );
}

/** The value of the CSS property `name` of `element`. */
export function styleOf(element: Locator, name: string): Promise<string> {
  return element.evaluate((found, property) => getComputedStyle(found)[property as "color"], name);
}

/** The color of the custom property `name` in use, written `#rrggbb`. */
export function roleColor(element: Locator, name: string): Promise<string> {
  return element.evaluate(
    (found, property) => getComputedStyle(found).getPropertyValue(`--color-${property}`).trim(),
    name,
  );
}

/** `color`, as `rgb(r, g, b)`, written `#rrggbb`. */
export function hexOf(color: string): string {
  const parts = /^rgb\((\d+), (\d+), (\d+)\)$/u.exec(color);
  if (parts === null) {
    throw new Error(`not an opaque color: ${color}`);
  }
  return `#${parts
    .slice(1)
    .map((part) => Number(part).toString(16).padStart(2, "0"))
    .join("")}`;
}

/** The colors written in the background of `element`: of its gradient, or its one color. */
async function backgroundsOf(element: Locator): Promise<string[]> {
  const image = await styleOf(element, "backgroundImage");
  const ends = image.match(/rgb\([^)]*\)/gu) ?? [];
  return ends.length > 0 ? ends : [await styleOf(element, "backgroundColor")];
}

/** The least contrast of the text of `text` over any color of the background of `behind`. */
export async function contrastOver(text: Locator, behind: Locator): Promise<number> {
  const color = hexOf(await styleOf(text, "color"));
  const ratios = (await backgroundsOf(behind)).map(
    (background) => contrastRatio(color, hexOf(background)) ?? 0,
  );
  return Math.min(...ratios);
}
