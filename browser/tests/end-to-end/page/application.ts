// The application on the test page, at `/?fixture=application&at=<address>`: the Shell started as
// the entry of the application starts it, at the address `at` kept in memory, over the invented
// company of the scenes, in the theme the browser's appearance gives and the language of its
// locale. `person=<person>` is `administrator`, the default, or `reader`, whose capabilities hold
// neither Administration nor the Trash bin (NAV-1.2). `issuers=<count>` gives the installation so
// many identity providers (REL-5.8), `read_only=1` a server that says it is read-only (REL-6.4) and
// `development=1` the notice of development (ADM-8.8). A test has another person change the folder
// `<id>` of the library with the event `another-person` of the window, whose detail is `<id>`.
import { startShell } from "../../../src/shell";
import {
  ADMINISTRATOR,
  READER,
  applicationPorts,
  type Answers,
} from "../../shell/screens/application";
import { AnotherPerson } from "../../shell/screens/another_person";
import { issuersOf, modeEvent } from "../../shell/screens/delivery";
import { EventFeed } from "../../shell/screens/feed";
import { PINNED, favoritesOf, libraryOf } from "../administration/scenes";

/** What `feed` says, and the person `person` names, in the language of the locale, as asked. */
function answersOf(parameters: URLSearchParams, feed: EventFeed): Answers {
  const answers = parameters.get("person") === "reader" ? READER : ADMINISTRATOR;
  return {
    ...answers,
    installation: {
      ...issuersOf(Number(parameters.get("issuers") ?? "1")),
      ...(parameters.has("development") ? { development: true } : {}),
    },
    feed,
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
  const library = libraryOf("home");
  const feed = new EventFeed(modeEvent(parameters.has("read_only")));
  const other = new AnotherPerson(library, feed);
  addEventListener("another-person", (event) => {
    if (event instanceof CustomEvent && typeof event.detail === "string") {
      other.addAndRename(event.detail);
    }
  });
  void startShell(document, target, {
    ports: applicationPorts(library, answersOf(parameters, feed)),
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
