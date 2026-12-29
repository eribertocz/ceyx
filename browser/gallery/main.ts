/**
 * The entry of the gallery: it puts the design layer on the document as the Shell does, waits for the
 * typeface, and draws the sheets for the person its address asks for (`address.ts`).
 */
import { mount } from "svelte";

import { designStylesheet, typefaceReady } from "../src/design_layer";
import { galleryAddress } from "./address";
import Gallery from "./Gallery.svelte";

const { theme, language, density, isStill, ...rest } = galleryAddress(location.search, {
  language: navigator.language,
  prefersDark: matchMedia("(prefers-color-scheme: dark)").matches,
  prefersMoreContrast: matchMedia("(prefers-contrast: more)").matches,
});

const sheet = new CSSStyleSheet();
sheet.replaceSync(designStylesheet());
document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet];

const root = document.documentElement;
root.lang = language;
root.dataset["theme"] = theme;
root.dataset["density"] = density;
if (isStill) {
  root.dataset["motion"] = "reduced";
}
document.title = "Ceyx";

await typefaceReady(document);
mount(Gallery, {
  target: document.body,
  props: {
    address: { theme, language, density, isStill, ...rest },
    query: location.search,
    onOpen: (query) => location.assign(`${location.pathname}${query}`),
  },
});
