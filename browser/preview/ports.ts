/**
 * The ports of the preview (CIN-3.6): the invented company of the tests of the screens (TST-1.5),
 * whose library, person's record and Administration answer as the server does and keep each act in
 * the memory of the page. Its waits are real and each answer takes the time a near server takes, so
 * that what waits is seen waiting.
 */
import { PINNED, favoritesOf, libraryOf } from "../tests/end-to-end/administration/scenes";
import { entry, errorAnswer, type Library } from "../tests/administration/library";
import { ADMINISTRATOR, applicationPorts } from "../tests/shell/screens/application";
import { issuersOf, modeEvent } from "../tests/shell/screens/delivery";
import { AnotherPerson } from "../tests/shell/screens/another_person";
import { EventFeed } from "../tests/shell/screens/feed";
import type { Ports } from "../src/server_client";
import { OTHERS, atWork } from "./others";

/** The address of the preview for a person who signed out. */
export const SIGNED_OUT = "/?signed-out";

/** The preview of an installation where people sign in with three identity providers (REL-6.1). */
const SEVERAL_ISSUERS = "issuers";

/** The preview of a server that is read-only: it says so, and refuses each act (REL-6.3). */
const READ_ONLY = "read-only";

/** The preview of a slow server, where the logo that says "wait" is seen (IDY-3). */
export const SLOW = "slow";

/** The time a slow server takes to open Ceyx, and to leave it, in milliseconds. */
export const SLOW_TIME = 5000;

/** The preview of an installation without a name or a logo, whose bars have those of Ceyx. */
const NAMELESS = "nameless";

/** How many identity providers the preview of several has. */
const ISSUERS = 3;

/** The status of an act refused by a server that is read-only, and the wait it asks for. */
const UNAVAILABLE = 503;
const READ_ONLY_WAIT = 60;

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

/** Whether `request` asks a server that is read-only to write, which it refuses (ADM-6.6). */
function isRefused(url: string, { method = "GET" }: RequestInit): boolean {
  return method !== "GET" && !url.endsWith("/search");
}

/**
 * The ports of the preview, as `asked`, the query of its address, says: `signed-out` for a person
 * who signed out, `issuers` for several identity providers, `read-only` for a server that is,
 * `nameless` for an installation without a name, `slow` for one that takes a while to open Ceyx, and
 * `others` for another person who works in the folder that opens (NAV-21.17).
 */
export function previewPorts(asked: URLSearchParams): Ports {
  const isSignedOut = asked.has("signed-out");
  const isReadOnly = asked.has(READ_ONLY);
  const library = company();
  const feed = new EventFeed(modeEvent(isReadOnly));
  const heard = asked.has(OTHERS) ? atWork(new AnotherPerson(library, feed)) : undefined;
  const isSpanish = navigator.language.startsWith("es");
  const server = applicationPorts(library, {
    ...ADMINISTRATOR,
    feed,
    installation: {
      ...(asked.has(NAMELESS) ? {} : { name: "Andina Retail" }),
      ...issuersOf(asked.has(SEVERAL_ISSUERS) ? ISSUERS : 1),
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
      heard?.(url);
      await wait(asked.has(SLOW) && url === "/installation" ? SLOW_TIME : ANSWER_TIME);
      if (isReadOnly && isRefused(url, init)) {
        return errorAnswer("CYX_STO_READ_ONLY", "unavailable", UNAVAILABLE, READ_ONLY_WAIT);
      }
      return isSignedOut && url === "/api/v1/me"
        ? errorAnswer("CYX_SIGN_REQUIRED", "not_signed_in", NOT_SIGNED_IN)
        : server.fetch(url, init);
    },
  };
}
