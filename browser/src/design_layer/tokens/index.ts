/**
 * The design tokens of the door `design/` (DSG-1, CON-23): the tokens document and the CSS
 * custom properties generated from it, which every component uses by their role names.
 */

import { TOKENS_DOCUMENT } from "./document";
import { stylesheetOf } from "./stylesheet";

export {
  DENSITIES,
  THEMES,
  TOKENS_DOCUMENT,
  type Density,
  type Theme,
  type TokensDocument,
} from "./document";
export { stylesheetOf } from "./stylesheet";
export { customPropertyName } from "./values";

/** The stylesheet of the custom properties of the tokens document of this release. */
export const designTokensStylesheet: string = stylesheetOf(TOKENS_DOCUMENT);
