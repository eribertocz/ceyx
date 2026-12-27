// The design layer on the document of the test page, as the Shell puts it on its own: a style sheet the
// document adopts, which the policy of the server lets it do, and not an element `style` (UXQ-5.6).
import { designStylesheet } from "../../../src/design_layer";

/** Puts the design layer on the document. */
export function adoptDesign(): void {
  const sheet = new CSSStyleSheet();
  sheet.replaceSync(designStylesheet());
  document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet];
}
