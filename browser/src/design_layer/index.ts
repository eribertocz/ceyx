/**
 * Design layer (8.6, number 4): design tokens, typography, number and date format,
 * labels, motion (the door `design/`).
 *
 * It decides the theme a person sees (DSG-1.5, DSG-1.6), the screen width (DSG-5.6), the motion
 * (DSG-7.3), when a flash may start (DSG-7.4) and the language and locale at first sign-in
 * (DSG-4.12); it gives the stylesheet of the tokens, the brand, forced colors, the pointer
 * targets and reduced motion, and self-hosts Inter (DSG-4.1).
 */

export { brandColors, brandStylesheet } from "./appearance/brand";
export { contrastRatio, leastContrast, type PairKind } from "./appearance/contrast";
export { forcedColorsStylesheet } from "./appearance/forced-colors";
export { themeOf, type AppearancePreferences, type SystemAppearance } from "./appearance/theme";
export { absoluteOf, compareDecimals, decimalOf, signOf, type Decimal } from "./format/decimal";
export {
  wholePeriod,
  writeInstant,
  writePeriod,
  writeRange,
  type DateLevel,
  type DateRange,
  type Years,
} from "./format/date";
export {
  PERCENT,
  SHORT_FORMS,
  Writing,
  plainNumber,
  shortFormOf,
  writeNumber,
  type FigurePart,
  type NumberForm,
  type ShortForm,
  type WrittenNumber,
} from "./format/number";
export { initialFormats, initialLanguage, type InterfaceLanguage } from "./language/first-sign-in";
export { densityStylesheet } from "./layout/density";
export { SCREEN_WIDTHS, widthOf, type ScreenWidth } from "./layout/width";
export { mayFlash, needsPauseControl, type Movement } from "./motion/flashing";
export {
  motionIsReduced,
  motionOf,
  reducedMotionStylesheet,
  type Motion,
} from "./motion/reduced-motion";
export { movementsOf, onceStill } from "./motion/running";
export { designStylesheet } from "./stylesheet";
export {
  DENSITIES,
  THEMES,
  TOKENS_DOCUMENT,
  customPropertyName,
  designTokensStylesheet,
  stylesheetOf,
  type Density,
  type Theme,
  type TokensDocument,
} from "./tokens";
export { INTERFACE_TYPEFACE, typefaceReady } from "./typeface/typeface";
