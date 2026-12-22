// The application on the test page, at `/?fixture=application&at=<address>`: the Shell started as
// the entry of the application starts it, at the address `at` kept in memory, over the invented
// company of the scenes, in the theme the browser's appearance gives and the language of its
// locale. `person=<person>` is `administrator`, the default, or `reader`, whose capabilities hold
// neither Administration nor the Trash bin (NAV-1.2).
import { startShell } from "../../../src/shell";
import {
  ADMINISTRATOR,
  READER,
  applicationPorts,
  type Answers,
} from "../../shell/screens/application";
import { PINNED, favoritesOf, libraryOf } from "../administration/scenes";

/** The person `name` names, in the language of the browser's locale. */
function personOf(name: string | null): Answers {
  const answers = name === "reader" ? READER : ADMINISTRATOR;
  return {
    ...answers,
    person: {
      name: "Mariana Rojas",
      favorites: favoritesOf("home"),
      pinned: PINNED,
      preferences: { language: navigator.language.startsWith("es") ? "es" : "en" },
    },
  };
}

/** Starts the application on `target` at the address `parameters` give. */
export function mountApplication(target: HTMLElement, parameters: URLSearchParams): void {
  const at = new URL(parameters.get("at") ?? "/", location.origin);
  document.body.style.margin = "0";
  void startShell(document, target, {
    ports: applicationPorts(libraryOf("home"), personOf(parameters.get("person"))),
    timeline: [{ entryType: "navigation", nextHopProtocol: "h2" }],
    system: {
      prefersDark: matchMedia("(prefers-color-scheme: dark)").matches,
      prefersMoreContrast: matchMedia("(prefers-contrast: more)").matches,
    },
    path: at.pathname,
    query: at.search,
    fragment: at.hash,
    leave: () => undefined,
  });
}
