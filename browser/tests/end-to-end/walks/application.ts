// The application a walk uses (UXQ-1.1): the Shell started as the entry of the application starts
// it, over an invented company of the scenes (TST-1.5), with the History API of the browser. The
// query of the address gives where it starts and how: `at`, the address of the screen; `scene`, the
// company it reads; `language`, `en`, `es` or `pseudo`, the pseudo-language of TST-2.3; `issuers`,
// how many identity providers; `person=reader` for one who may only read; and `signed-out`,
// `development` and `read-only`, each present or not. What the server does meanwhile, the test says
// through `globalThis.server`.
import { browserHistory, locationOf } from "../../../src/router";
import { browserEnvironment, startShell } from "../../../src/shell";
import { catalogOf } from "../../../src/texts";
import { pseudoCatalog } from "../../../src/texts/pseudo";
import {
  ADMINISTRATOR,
  READER,
  applicationPorts,
  type Answers,
} from "../../shell/screens/application";
import { issuersOf, modeEvent } from "../../shell/screens/delivery";
import { EventFeed } from "../../shell/screens/feed";
import { PINNED, favoritesOf, isScene, libraryOf, type Scene } from "../administration/scenes";
import { SlowServer } from "./server";

const asked = new URLSearchParams(location.search);

/** The company the walk reads. */
function sceneOf(name: string | null): Scene {
  return name !== null && isScene(name) ? name : "admin-folders";
}

/** Writes every text in the pseudo-language, in the place of the English ones. */
function speakPseudo(): void {
  Object.assign(catalogOf("en").texts, pseudoCatalog().texts);
}

/** What the person, their installation and their server answer. */
function answersOf(scene: Scene, language: "en" | "es"): Answers {
  return {
    ...(asked.get("person") === "reader" ? READER : ADMINISTRATOR),
    installation: {
      name: "Andina Retail",
      language,
      ...issuersOf(Number(asked.get("issuers") ?? "1")),
      ...(asked.has("development") ? { development: true } : {}),
    },
    person: {
      name: "Mariana Rojas",
      email: "mariana@example.invalid",
      favorites: favoritesOf(scene),
      pinned: PINNED,
      preferences: { language, formats: language === "es" ? "es-ES" : "en-US" },
    },
    feed: new EventFeed(modeEvent(asked.has("read-only"))),
  };
}

const scene = sceneOf(asked.get("scene"));
const language = asked.get("language") === "es" ? "es" : "en";
if (asked.get("language") === "pseudo") {
  speakPseudo();
}
const server = new SlowServer(applicationPorts(libraryOf(scene), answersOf(scene, language)), {
  isSignedOut: asked.has("signed-out"),
  delay: Number(asked.get("delay") ?? "0"),
});
Object.assign(globalThis, { server });

const at = asked.get("at") ?? "/";
history.replaceState(null, "", at);
const { path, query } = locationOf(at);
void startShell(document, document.body, {
  ...browserEnvironment(),
  path,
  query,
  fragment: new URL(at, location.origin).hash,
  ports: server.ports,
  timeline: [{ entryType: "navigation", nextHopProtocol: "h2" }],
  history: browserHistory(),
  languages: [language],
  leave: (address) => server.left.push(address),
});
