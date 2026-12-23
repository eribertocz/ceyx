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

/**
 * Ends once the four weights of the interface typeface can be drawn, for the characters of the
 * interface languages, so that the first drawing is already in it and no text moves when it comes
 * (UXQ-1.2). A face that cannot be loaded is not waited for: the text is then drawn in the next
 * family. A page without a set of faces draws at once.
 */
export async function typefaceReady(page: Document): Promise<void> {
  const { fonts } = page as { readonly fonts?: FontFaceSet };
  const { family, weights } = INTERFACE_TYPEFACE;
  await Promise.allSettled(
    weights.map((weight) => fonts?.load(`${String(weight)} 1rem "${family}"`)),
  );
}
