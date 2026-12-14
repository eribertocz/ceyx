/**
 * Reduced motion (DSG-7.3, DSG-7.5). Motion is reduced when the system asks for it
 * (`prefers-reduced-motion: reduce`) or the person turned it on (`preferences.reduced_motion` =
 * `on`). The root then carries `data-motion="reduced"`, and its stylesheet animates no position,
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

/** The elements under a root of reduced motion, with their generated content. */
const UNDER_REDUCED = [
  '[data-motion="reduced"]',
  '[data-motion="reduced"] *',
  '[data-motion="reduced"] *::before',
  '[data-motion="reduced"] *::after',
].join(",\n");

/** The parts of a view transition. */
const VIEW_TRANSITION_PARTS = ["group", "image-pair", "old", "new"]
  .map((part) => `:root[data-motion="reduced"]::view-transition-${part}(*)`)
  .join(",\n");

/** The stylesheet of reduced motion. */
export const reducedMotionStylesheet: string = [
  `${UNDER_REDUCED} {\n`,
  "  animation: none !important;\n",
  "  transition-property: opacity !important;\n",
  "  transition-duration: var(--duration-touch) !important;\n",
  "  transition-delay: 0s !important;\n",
  "  scroll-behavior: auto !important;\n",
  "}\n",
  `${VIEW_TRANSITION_PARTS} {\n`,
  "  animation: none !important;\n",
  "}\n",
].join("");
