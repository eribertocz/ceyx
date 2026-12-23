/**
 * The ports of the preview (CIN-3.6): the invented company of the tests of the screens (TST-1.5),
 * whose library, person's record and Administration answer as the server does and keep each act in
 * the memory of the page. Its waits are real and each answer takes the time a near server takes, so
 * that what waits is seen waiting.
 */
import { PINNED, favoritesOf, libraryOf } from "../tests/end-to-end/administration/scenes";
import { entry, errorAnswer, type Library } from "../tests/administration/library";
import { ADMINISTRATOR, applicationPorts } from "../tests/shell/screens/application";
import type { Ports } from "../src/server_client";

/** The address of the preview for a person who signed out. */
export const SIGNED_OUT = "/?signed-out";

/** The time an answer takes, in milliseconds. */
const ANSWER_TIME = 120;

/** The status of an answer to a person who is not signed in. */
const NOT_SIGNED_IN = 401;

/** Resolves after `milliseconds`. */
function wait(milliseconds: number): Promise<void> {
  return new Promise((resolve) => {
    setTimeout(resolve, milliseconds);
  });
}

/** How many dashboards a long folder holds, so that a list and "Load more" are seen at work. */
const LONG_FOLDER = 120;

/** The invented company, with what everyone did and a folder long enough to scroll. */
function company(): Library {
  const library = libraryOf("admin-folders");
  library.records = [...libraryOf("admin-activity").records, ...library.records];
  const may = ["view", "favorites", "organize", "delete", "endorse"];
  for (let index = 1; index <= LONG_FOLDER; index += 1) {
    const number = String(index).padStart(3, "0");
    library.entries.push(entry(`d_store_${number}`, `Sales of store ${number}`, "f_north", may));
  }
  return library;
}

/** The answer of "Sign out": the address the browser goes to. */
function signedOut(): Response {
  const document = { contract: "ceyx.sign_out", contract_version: "1.0.0", address: SIGNED_OUT };
  return new Response(JSON.stringify(document), {
    headers: { "Content-Type": "application/json" },
  });
}

/** The ports of the preview, for a person who signed out when `isSignedOut`. */
export function previewPorts(isSignedOut: boolean): Ports {
  const isSpanish = navigator.language.startsWith("es");
  const server = applicationPorts(company(), {
    ...ADMINISTRATOR,
    installation: {
      name: "Andina Retail",
      language: isSpanish ? "es" : "en",
      locale: isSpanish ? "es-ES" : "en-US",
    },
    person: {
      name: "Mariana Rojas",
      email: "mariana@example.invalid",
      favorites: favoritesOf("home"),
      pinned: PINNED,
      preferences: isSpanish ? { language: "es", formats: "es-ES" } : {},
    },
  });
  return {
    ...server,
    wait,
    fetch: async (url, init) => {
      if (url.endsWith("/signout")) {
        return signedOut();
      }
      await wait(ANSWER_TIME);
      return isSignedOut && url === "/api/v1/me"
        ? errorAnswer("CYX_SIGN_REQUIRED", "not_signed_in", NOT_SIGNED_IN)
        : server.fetch(url, init);
    },
  };
}
