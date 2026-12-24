/**
 * The screens the frame holds and the screen each address names, as the router reads it (NAV-1.7,
 * NAV-16.1, NAV-15.1): Home is `/`, Search `/?search=<text>` (NAV-21.4), Preferences `/preferences`, Folders `/folders`, the Trash bin
 * `/trash`, Administration `/admin` and one's own activity `/activity`; any other address names
 * the notice screen "Not found" (NAV-1.3), and so does one of a screen the person's capabilities
 * do not hold (NAV-1.2). It also follows the addresses the router shows (NAV-1.7, NAV-16.1).
 */
import { afterPaint } from "../../base_components";
import { type Area, firstArea, shownArea } from "../../administration/areas/areas";
import {
  type Address,
  type AddressReads,
  type Router,
  addressOf,
  linkPressOf,
  routedHref,
  shownAt,
} from "../../router";
import type { Capabilities, ServerCalls } from "../../server_client/calls/index";
import type { LiveRootProperties } from "../preferences/live.svelte";

/** The screens drawn inside the frame. */
export const FRAMED_SCREENS = [
  "home",
  "search",
  "preferences",
  "folders",
  "trash",
  "administration",
  "activity",
] as const;

/** A screen drawn inside the frame. */
export type FramedScreen = (typeof FRAMED_SCREENS)[number];

/** What an address names in the frame: a screen, or the notice screen "Not found". */
export type PathScreen = FramedScreen | "not-found";

/** The screen the address of `path` and `query` names. */
export function screenOf(path: string, query = ""): PathScreen {
  return addressOf(path, query).screen;
}

/** The search text of `address`, when it is Search (NAV-21.4). */
export function searchOf(address: Address): string | undefined {
  return address.screen === "search" ? address.text : undefined;
}

/**
 * The area of Administration `address` opens for a person whose capabilities hold `areas`: the one
 * it names, or the first they may see at `/admin`; none when they may see none of that name, which
 * is "Not found" (NAV-15.1).
 */
export function areaOf(address: Address, areas: readonly string[] | undefined): Area | undefined {
  if (address.screen !== "administration") {
    return undefined;
  }
  if (areas === undefined) {
    return address.area;
  }
  return address.area === undefined ? firstArea(areas) : shownArea(address.area, areas);
}

/** The reads of an address (NAV-16.1), through `calls` and the person's `capabilities`. */
export function addressReads(calls: ServerCalls, capabilities: Capabilities): AddressReads {
  const library = calls.library();
  return {
    folder: (id, signal) => library.folder(id, "act", signal),
    entry: (id, signal) => library.entry(id, "act", signal),
    may: async () => {
      const called = await capabilities.ask("auto");
      return called.kind === "document" ? { kind: "document", value: called.value.may } : called;
    },
  };
}

/** Where an address shown goes: the page, its router and what it reads. */
export interface Following {
  readonly target: HTMLElement;
  readonly router: Router;
  readonly reads: AddressReads;
  readonly properties: LiveRootProperties;
}

/** What [`followAddresses`] gives: the reading of the address again, and what stops it. */
export interface Followed {
  readonly again: () => void;
  readonly stop: () => void;
}

/**
 * Follows the addresses of the router in the properties of the root: each one shown is read for
 * what it shows, a later address replacing a read still running, and what the one before it showed
 * stays until then; and a press on a link of the
 * page to an address of a screen opens it without loading the page (NAV-1.7), once the page has
 * shown that the link was pressed (UXQ-1.3). A link to a part of
 * the page shown is left to the browser, and the part of another page is told to the root, which
 * goes there once it is drawn (NAV-16.2).
 */
export function followAddresses({ target, router, reads, properties }: Following): Followed {
  let running: AbortController | undefined;
  let stopOpening: () => void = () => undefined;
  const again = (): void => {
    running?.abort();
    const current = new AbortController();
    running = current;
    void shownAt(router.address, reads, current.signal).then((shown) => {
      if (!current.signal.aborted) {
        properties.shown = shown;
      }
    });
  };
  const stopListening = router.listen(() => {
    const { path, query } = router.location;
    properties.path = path;
    properties.query = query;
    properties.fragment = "";
    again();
  });
  const pressed = (event: MouseEvent): void => {
    const press = linkPressOf(event);
    const href = routedHref(press, location.origin);
    const fragment = press.link?.href.hash ?? "";
    const { path, query } = router.location;
    if (href === undefined || (fragment !== "" && href === path + query)) {
      return;
    }
    event.preventDefault();
    stopOpening();
    stopOpening = afterPaint(() => {
      router.open(href);
      properties.fragment = fragment;
    });
  };
  target.addEventListener("click", pressed);
  again();
  return {
    again,
    stop: () => {
      stopOpening();
      running?.abort();
      stopListening();
      target.removeEventListener("click", pressed);
    },
  };
}
