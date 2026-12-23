/**
 * Navigation without loading the page, through the History API (NAV-1.7, NAV-16.1). Opening a
 * folder, a place or a search adds a step to the history; a change that is not a navigation, such
 * as sorting a list, choosing list or cards or "Load more", adds none (NAV-8.2), and the router
 * offers `replace` for a change of the address that must add no step.
 */

import { type Address, type ScreenAddress, addressOf, hrefOf } from "./addresses";

/** Where the router stands: the path and the query of the address. */
export interface Location {
  /** The path, from its first `/`. */
  readonly path: string;
  /** The query, with its `?`, or empty. */
  readonly query: string;
}

/** The History API as the router uses it; the browser's is [`browserHistory`]. */
export interface HistoryPort {
  /** The current location. */
  readonly location: () => Location;
  /** Adds a step to the history, at `href` (`history.pushState`). */
  readonly push: (href: string) => void;
  /** Changes the address of the current step to `href` (`history.replaceState`). */
  readonly replace: (href: string) => void;
  /** Calls `listener` when the person moves through the history; returns what stops it. */
  readonly listen: (listener: () => void) => () => void;
}

/** What the router tells: the address of the screen to show. */
export type AddressListener = (address: Address) => void;

/** The location `href` names: its path and its query. */
export function locationOf(href: string): Location {
  const question = href.indexOf("?");
  return question < 0
    ? { path: href, query: "" }
    : { path: href.slice(0, question), query: href.slice(question) };
}

/** The router: the address shown, and the navigation between addresses through `history`. */
export class Router {
  readonly #history: HistoryPort;
  readonly #listeners = new Set<AddressListener>();
  #stop: (() => void) | undefined;

  /** The router over `history`. */
  constructor(history: HistoryPort) {
    this.#history = history;
  }

  /** The current location. */
  get location(): Location {
    return this.#history.location();
  }

  /** What the current address names. */
  get address(): Address {
    const { path, query } = this.#history.location();
    return addressOf(path, query);
  }

  /** Calls `listener` with each address shown from now on; returns what stops it. */
  listen(listener: AddressListener): () => void {
    this.#listeners.add(listener);
    if (this.#stop === undefined) {
      this.#stop = this.#history.listen(() => {
        this.#tell();
      });
    }
    return () => {
      this.#listeners.delete(listener);
      if (this.#listeners.size === 0) {
        this.#stop?.();
        this.#stop = undefined;
      }
    };
  }

  /** Opens `address` with a new step of the history (NAV-16.1). */
  open(address: ScreenAddress | string): void {
    this.#history.push(typeof address === "string" ? address : hrefOf(address));
    this.#tell();
  }

  /** Shows `address` in place of the current step, adding none (NAV-8.2). */
  replace(address: ScreenAddress | string): void {
    this.#history.replace(typeof address === "string" ? address : hrefOf(address));
    this.#tell();
  }

  /** Tells the current address to every listener there is when it is called. */
  #tell(): void {
    const address = this.address;
    const listeners = [...this.#listeners];
    for (const listener of listeners) {
      listener(address);
    }
  }
}

/**
 * A history kept in memory, starting at `start`, that the person cannot move through: for a
 * Shell started without the browser's History API, such as in a test.
 */
export function memoryHistory(start: Location): HistoryPort {
  let current = start;
  return {
    location: () => current,
    push: (href) => {
      current = locationOf(href);
    },
    replace: (href) => {
      current = locationOf(href);
    },
    listen: () => () => undefined,
  };
}

/** The History API of the browser's window. */
export function browserHistory(): HistoryPort {
  return {
    location: () => ({ path: location.pathname, query: location.search }),
    push: (href) => {
      history.pushState(null, "", href);
    },
    replace: (href) => {
      history.replaceState(history.state, "", href);
    },
    listen: (listener) => {
      addEventListener("popstate", listener);
      return () => {
        removeEventListener("popstate", listener);
      };
    },
  };
}
