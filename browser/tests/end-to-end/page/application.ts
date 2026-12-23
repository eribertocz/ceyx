// The application on the test page, at `/?fixture=application&at=<address>`: the Shell started as
// the entry of the application starts it, at the address `at` kept in memory, over the invented
// company of the scenes, in the theme the browser's appearance gives and the language of its
// locale. `person=<person>` is `administrator`, the default, or `reader`, whose capabilities hold
// neither Administration nor the Trash bin (NAV-1.2). `issuers=<count>` gives the installation so
// many identity providers (REL-5.8), `read_only=1` a server that says it is read-only (REL-6.4) and
// `development=1` the notice of development (ADM-8.8).
import { startShell } from "../../../src/shell";
import {
  ADMINISTRATOR,
  READER,
  applicationPorts,
  type Answers,
} from "../../shell/screens/application";
import { issuersOf, modeEvent } from "../../shell/screens/delivery";
import { PINNED, favoritesOf, libraryOf } from "../administration/scenes";

/** The person `person` names, in the language of the browser's locale, and what the address asks. */
function answersOf(parameters: URLSearchParams): Answers {
  const answers = parameters.get("person") === "reader" ? READER : ADMINISTRATOR;
  return {
    ...answers,
    installation: {
      ...issuersOf(Number(parameters.get("issuers") ?? "1")),
      ...(parameters.has("development") ? { development: true } : {}),
    },
    events: modeEvent(parameters.has("read_only")),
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
    ports: applicationPorts(libraryOf("home"), answersOf(parameters)),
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
