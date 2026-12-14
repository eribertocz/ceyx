/**
 * The interface typeface (DSG-4.1): Inter, self-hosted from the package of the door `design/`
 * (9.8), in the four weights the six sizes of DSG-4.2 use. Each stylesheet of the package
 * declares its faces with their `unicode-range`, so a browser loads only the files of the
 * characters it draws; nothing is loaded from another origin (ENG-7.3).
 */

import "@fontsource/inter/400.css";
import "@fontsource/inter/500.css";
import "@fontsource/inter/600.css";
import "@fontsource/inter/700.css";

/** The interface typeface and the weights loaded with it. */
export const INTERFACE_TYPEFACE = {
  family: "Inter",
  weights: [400, 500, 600, 700],
} as const;
