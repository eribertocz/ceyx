/**
 * Transitions between screens (NAV-9.1, NAV-9.2). Where the browser offers view transitions and
 * motion is full, the element the person acted on grows into the next screen; without that
 * support, or with reduced motion (DSG-7.3), the change is immediate. The durations and easing of
 * a transition are design tokens (DSG-7.1).
 */

import { customPropertyName, type Motion } from "../design_layer";

/** A started view transition: what the router waits on to clear the names it gave. */
export interface StartedTransition {
  /** Settles when the transition has ended, whether it ran or was skipped. */
  readonly finished: Promise<unknown>;
}

/** The document as the router sees it: `startViewTransition` where the browser has it. */
export interface TransitionDocument {
  /** Runs `update` inside a view transition (the View Transitions API). */
  readonly startViewTransition?: (update: () => void) => StartedTransition;
}

/** An element the router can name for a transition: an `HTMLElement` is one. */
export interface NamedElement {
  /** The inline style of the element. */
  readonly style: Pick<CSSStyleDeclaration, "setProperty" | "removeProperty">;
}

/** How the screen changes: in a view transition, or at once. */
export type ScreenChange = "view-transition" | "immediate";

/** The property that pairs the element acted on with the next screen. */
const NAME_PROPERTY = "view-transition-name";

/** The name the element acted on and the next screen share during a transition. */
const SCREEN_NAME = "screen";

/** How the screen changes in `document` with `motion` (NAV-9.1, DSG-7.3). */
export function screenChangeOf(document: TransitionDocument, motion: Motion): ScreenChange {
  return document.startViewTransition !== undefined && motion === "full"
    ? "view-transition"
    : "immediate";
}

/**
 * Changes the screen: `update` draws the next screen and returns its root. In a view transition,
 * `actedOn` (the element the person acted on, when there is one) grows into that root; otherwise
 * `update` runs at once (NAV-9.1).
 */
export function changeScreen(
  document: TransitionDocument,
  motion: Motion,
  actedOn: NamedElement | undefined,
  update: () => NamedElement,
): void {
  if (
    document.startViewTransition === undefined ||
    screenChangeOf(document, motion) === "immediate"
  ) {
    update();
    return;
  }
  actedOn?.style.setProperty(NAME_PROPERTY, SCREEN_NAME);
  let next: NamedElement | undefined;
  const transition = document.startViewTransition(() => {
    actedOn?.style.removeProperty(NAME_PROPERTY);
    next = update();
    if (actedOn !== undefined) {
      next.style.setProperty(NAME_PROPERTY, SCREEN_NAME);
    }
  });
  const clear = (): void => {
    next?.style.removeProperty(NAME_PROPERTY);
  };
  transition.finished.then(clear, clear);
}

/** The parts of a view transition that animate. */
const ANIMATED_PARTS = ["group", "old", "new"]
  .map((part) => `::view-transition-${part}(*)`)
  .join(",\n");

/** The stylesheet of transitions between screens: durations and easing of DSG-7.1 (NAV-9.2). */
export const screenTransitionStylesheet: string = [
  `${ANIMATED_PARTS} {\n`,
  `  animation-duration: var(${customPropertyName(["duration", "move"])});\n`,
  `  animation-timing-function: var(${customPropertyName(["easing", "move"])});\n`,
  "}\n",
].join("");
