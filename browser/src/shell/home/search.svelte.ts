/**
 * Search on Home (NAV-17.3, NAV-12.6): Enter with a text of 1 to 200 characters, its spaces at
 * both ends removed, opens `/?search=<text>`; Enter with no text does nothing. On that address
 * the results of `POST /search` (CON-16.5), in the order of the answer, with "Load more" for the
 * next page; the polite live region says `search.count` when a page arrives.
 */
import { SEARCH_TEXT_LONGEST, hrefOf } from "../../router";
import type { EntryDocument, ServerCalls } from "../../server_client/calls/index";
import { type ShownHomeFailure, shownHomeFailure } from "./failure";

/** How many results a page asks for. */
export const RESULTS_PAGE = 50;

/** The address Enter opens with `typed`, or none when it opens nothing (NAV-17.3). */
export function searchHref(typed: string): string | undefined {
  const text = typed.trim();
  const length = [...text].length;
  return length < 1 || length > SEARCH_TEXT_LONGEST
    ? undefined
    : hrefOf({ screen: "home", search: text });
}

/** The state of the results. */
export type ResultsState = "loading" | "ready" | "failed";

/** The results of one search. */
export class SearchResults {
  /** The entries found, in the order of the answer. */
  items: readonly EntryDocument[] = $state([]);
  /** Whether they are being read, read or failed. */
  state: ResultsState = $state("loading");
  /** What the Error state shows. */
  failure: ShownHomeFailure | undefined = $state();
  /** The cursor of the next page. */
  after: string | undefined = $state();

  readonly #calls: ServerCalls;
  readonly #text: string;

  /** The results of `text`, read through `calls`. */
  constructor(calls: ServerCalls, text: string) {
    this.#calls = calls;
    this.#text = text;
  }

  /** The text searched. */
  get text(): string {
    return this.#text;
  }

  /** Reads the first page: how many arrived. */
  async load(): Promise<number> {
    this.state = "loading";
    this.items = [];
    this.after = undefined;
    return this.#read(undefined);
  }

  /** Reads the next page and adds it: how many arrived. */
  async more(): Promise<number> {
    return this.#read(this.after);
  }

  /** Reads the page after `after`. */
  async #read(after: string | undefined): Promise<number> {
    const called = await this.#calls
      .library()
      .search(
        { text: this.#text, limit: RESULTS_PAGE, ...(after === undefined ? {} : { after }) },
        "act",
      );
    if (called.kind !== "document") {
      this.failure = shownHomeFailure(called);
      this.state = after === undefined ? "failed" : this.state;
      return 0;
    }
    this.items = [...this.items, ...called.value.items];
    this.after = called.value.after;
    this.failure = undefined;
    this.state = "ready";
    return called.value.items.length;
  }
}
