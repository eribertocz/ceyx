// Mounts the page made only for the tests in a real browser (TST-2.5 kinds 9 to 11) into the
// element `page` of `index.html`. At `/` it is the counter of `TestPage.svelte`. At
// `/?fixture=<name>` it is that fixture of `fixtures.ts`, drawn with the base components over the
// stylesheet of the design layer, in the theme the browser's appearance gives, the language of
// its locale, and the density of `&density=<density>` (comfortable when absent). At
// `/?fixture=frame` it is the frame of the Shell (`frame.ts`), which holds its own landmarks; at
// `/?fixture=signin` the Sign-in screen (`signin.ts`); at `/?fixture=application&at=<address>` the
// application at that address (`application.ts`).
import { mount } from "svelte";

import { DENSITIES, designStylesheet, themeOf, type Density } from "../../../src/design_layer";
import { catalogOf } from "../../../src/texts";
import { mountApplication } from "./application";
import { FIXTURES, isFixtureName } from "./fixtures";
import Frame from "./Frame.svelte";
import { mountFrame } from "./frame";
import { mountSignIn } from "./signin";
import TestPage from "./TestPage.svelte";

/** The density the address asks for. */
function densityOf(parameters: URLSearchParams): Density {
  const asked = parameters.get("density");
  return DENSITIES.find((density) => density === asked) ?? "comfortable";
}

/** Draw the fixture `name` on `target`, with the design layer on the root of the document. */
function mountFixture(target: HTMLElement, name: keyof typeof FIXTURES, density: Density): void {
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
  root.dataset["density"] = density;
  const language = navigator.language.startsWith("es") ? "es" : "en";
  root.lang = language;
  mount(Frame, { target, props: { fixture: FIXTURES[name], catalog: catalogOf(language) } });
}

const target = document.getElementById("page");
const parameters = new URLSearchParams(location.search);
const fixture = parameters.get("fixture");
if (target !== null) {
  if (fixture === "frame") {
    mountFrame(target, parameters);
  } else if (fixture === "application") {
    mountApplication(target, parameters);
  } else if (fixture === "signin") {
    mountSignIn(target, parameters);
  } else if (fixture !== null && isFixtureName(fixture)) {
    mountFixture(target, fixture, densityOf(parameters));
  } else {
    mount(TestPage, { target, props: { label: "counter" } });
  }
}
