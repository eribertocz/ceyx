// Starts the application at the address of a scene of 0.3.0 in the place of the test page: the
// Shell as the entry of the application starts it, over the invented library of the scene
// (`scenes.ts`), with the History API of the browser, in the theme the browser's appearance gives
// and the language of its locale. The test page loads this module itself, so that the page stays
// as it is.
import { browserHistory, locationOf } from "../../../src/router";
import { browserEnvironment, startShell } from "../../../src/shell";
import { ADMINISTRATOR, applicationPorts } from "../../shell/screens/application";
import { ADDRESSES, PINNED, favoritesOf, isScene, libraryOf } from "./scenes";

/** Starts the application at the scene `name` on the element `page`, in the place of what it holds. */
export async function mountScene(name: string): Promise<void> {
  const target = document.getElementById("page");
  if (target === null || !isScene(name)) {
    return;
  }
  target.replaceChildren();
  document.body.style.margin = "0";
  history.replaceState(null, "", ADDRESSES[name]);
  const isSpanish = navigator.language.startsWith("es");
  const ports = applicationPorts(libraryOf(name), {
    ...ADMINISTRATOR,
    installation: { name: "Andina Retail" },
    person: {
      name: "Mariana Rojas",
      email: "mariana@example.invalid",
      favorites: favoritesOf(name),
      pinned: PINNED,
      preferences: isSpanish
        ? { language: "es", formats: "es-ES" }
        : { language: "en", formats: "en-US" },
    },
  });
  await startShell(document, target, {
    ...browserEnvironment(),
    ...locationOf(ADDRESSES[name]),
    ports,
    timeline: [{ entryType: "navigation", nextHopProtocol: "h2" }],
    history: browserHistory(),
    leave: () => undefined,
  });
}
