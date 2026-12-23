/**
 * Reduced motion (DSG-7.3, DSG-7.5). Motion is reduced when the system asks for it
 * (`prefers-reduced-motion: reduce`) or the person turned it on (`preferences.reduced_motion` =
 * `on`, when the root carries `data-motion="reduced"`). The stylesheet then animates no position,
 * size or shape: no animation runs (skeletons and the progress line are static), a transition
 * may only change opacity, for `duration.touch` (120 ms) at most, scrolling jumps, and view
 * transitions show no animation. The router does not start a view transition with reduced
 * motion (NAV-9.1).
 */

import type { PersonPreferencesReducedMotion } from "../../../generated/contracts/person";

/** The motion of the interface: full, or reduced. */
export type Motion = "full" | "reduced";

/** The motion `preference` (CON-19.6; without one, `system`) gives when the system reduces or not. */
export function motionOf(
  preference: PersonPreferencesReducedMotion | undefined,
  systemReducesMotion: boolean,
): Motion {
  return preference === "on" || systemReducesMotion ? "reduced" : "full";
}

/** The root whose person asked for reduced motion. */
const REDUCED_ROOT = '[data-motion="reduced"]';

/** The parts of a view transition. */
const VIEW_TRANSITION_PARTS = ["group", "image-pair", "old", "new"];

/** The rules of reduced motion under `root`, the selector of a root. */
function rulesUnder(root: string): string {
  const elements = [root, `${root} *`, `${root} *::before`, `${root} *::after`].join(",\n");
  const parts = VIEW_TRANSITION_PARTS.map((part) => `${root}::view-transition-${part}(*)`);
  return [
    `${elements} {\n`,
    "  animation: none !important;\n",
    "  transition-property: opacity !important;\n",
    "  transition-duration: var(--duration-touch) !important;\n",
    "  transition-delay: 0s !important;\n",
    "  scroll-behavior: auto !important;\n",
    "}\n",
    `${parts.join(",\n")} {\n`,
    "  animation: none !important;\n",
    "}\n",
  ].join("");
}

/** The stylesheet of reduced motion: the person's choice, and the setting of their system. */
export const reducedMotionStylesheet: string = [
  rulesUnder(`:root${REDUCED_ROOT}`),
  "@media (prefers-reduced-motion: reduce) {\n",
  rulesUnder(":root"),
  "}\n",
].join("");

/**
 * Whether motion is reduced on the page of `element`, by the person's choice or by their system:
 * what the movements that a script starts ask first (UXQ-5.2).
 */
export function motionIsReduced(element: Element): boolean {
  const page = element.ownerDocument;
  return (
    page.documentElement.dataset["motion"] === "reduced" ||
    page.defaultView?.matchMedia?.("(prefers-reduced-motion: reduce)").matches === true
  );
}
