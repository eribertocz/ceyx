// Draws the screen made for the tests of the live region (`Harness.svelte`) in the place of the
// test page, over the design layer, in the theme the browser's appearance gives and the language
// of its locale. The test page loads this module itself, so that the page stays as it is.
import { mount } from "svelte";

import { designStylesheet, themeOf } from "../../../../src/design_layer";
import { catalogOf } from "../../../../src/texts";
import Harness from "./Harness.svelte";
import Provider from "./Provider.svelte";

/** Draws the screen of the live region on the element `page`, in the place of what it holds. */
export function mountHarness(): void {
  const target = document.getElementById("page");
  if (target === null) {
    return;
  }
  target.replaceChildren();
  const style = document.createElement("style");
  style.textContent = designStylesheet();
  document.head.append(style);
  const root = document.documentElement;
  root.dataset["theme"] = themeOf(
    { theme: "system" },
    {
      prefersDark: matchMedia("(prefers-color-scheme: dark)").matches,
      prefersMoreContrast: matchMedia("(prefers-contrast: more)").matches,
    },
  );
  root.dataset["density"] = "comfortable";
  const language = navigator.language.startsWith("es") ? "es" : "en";
  root.lang = language;
  mount(Provider, { target, props: { catalog: catalogOf(language), screen: Harness } });
}
