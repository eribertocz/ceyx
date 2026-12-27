/**
 * The focus after a list showed what another person changed (NAV-21.17): on the first item of those in
 * sight, or on the first of all, once it is brought into sight.
 */
import { afterPaint } from "../../base_components";

/** The most paints a row brought into sight is waited for. */
const PAINTS = 60;

/** The control or the name of the item of `key` in `content` that takes the focus, once drawn. */
function nameIn(content: HTMLElement, key: string): HTMLElement | undefined {
  const item = content.querySelector(`[data-key="${CSS.escape(key)}"]`);
  return item?.querySelector<HTMLElement>("a, [data-item]") ?? undefined;
}

/** Whether `element` is whole in the window, away from the bars that cover its edges. */
function isInSight(element: HTMLElement): boolean {
  const { top, bottom } = element.getBoundingClientRect();
  const padding = getComputedStyle(document.documentElement);
  const start = Number.parseFloat(padding.scrollPaddingTop) || 0;
  const end = Number.parseFloat(padding.scrollPaddingBottom) || 0;
  return top >= start && bottom <= innerHeight - end;
}

/** Resolves after the next paint. */
function nextPaint(): Promise<void> {
  return new Promise((resolve) => {
    afterPaint(resolve);
  });
}

/**
 * Moves the focus to the first item of `keys` in sight in `content`; when none is, to the first of
 * them, which `seek` has the list draw. The list is drawn with them. False when there is none to focus.
 */
export async function focusFirstOf(
  content: HTMLElement,
  keys: readonly string[],
  seek: (key: string) => void,
): Promise<boolean> {
  const [first] = keys;
  if (first === undefined) {
    return false;
  }
  const seen = keys.map((key) => nameIn(content, key)).find((name) => name && isInSight(name));
  if (seen !== undefined) {
    seen.focus({ preventScroll: true });
    return true;
  }
  seek(first);
  for (let paint = 0; paint < PAINTS; paint += 1) {
    const name = nameIn(content, first);
    if (name !== undefined) {
      name.focus();
      return true;
    }
    await nextPaint();
  }
  return false;
}
