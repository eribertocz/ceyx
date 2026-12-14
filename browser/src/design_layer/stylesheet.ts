/**
 * The stylesheet of the design layer, in the order its parts override each other: the tokens of
 * the four themes and two densities (DSG-1.4), the brand scale in place of the blue scale
 * (CON-43.1), forced colors (DSG-1.7), the pointer targets (DSG-5.4) and reduced motion
 * (DSG-7.3). The same scale gives the same bytes (ENG-4.1).
 */

import { brandStylesheet } from "./appearance/brand";
import { forcedColorsStylesheet } from "./appearance/forced-colors";
import { densityStylesheet } from "./layout/density";
import { reducedMotionStylesheet } from "./motion/reduced-motion";
import { designTokensStylesheet } from "./tokens";

/** The stylesheet of the design layer, with the installation's brand `scale` when it has one. */
export function designStylesheet(scale: readonly string[] = []): string {
  const brand = brandStylesheet(scale);
  return [
    designTokensStylesheet,
    ...(brand === "" ? [] : [brand]),
    forcedColorsStylesheet,
    densityStylesheet,
    reducedMotionStylesheet,
  ].join("\n");
}
