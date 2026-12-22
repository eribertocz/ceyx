// Draws a screen of 0.3.0 (`Harness.svelte`) in the place of the test page, over the design layer,
// in the theme the browser's appearance gives and the language of its locale. The test page loads
// this module itself, so that the page stays as it is.
import { mount } from "svelte";

import { designStylesheet, themeOf } from "../../../src/design_layer";
import { catalogOf } from "../../../src/texts";
import Harness from "./Harness.svelte";
import { isScene } from "./scenes";

/** Draws the scene `name` on the element `page`, in the place of what it holds. */
export function mountScene(name: string): void {
  const target = document.getElementById("page");
  if (target === null || !isScene(name)) {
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
  document.body.style.margin = "0";
  mount(Harness, {
    target,
    props: {
      scene: name,
      catalog: catalogOf(language),
      formats: language === "es" ? "es-ES" : "en-US",
    },
  });
}
