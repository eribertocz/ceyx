/**
 * Search (NAV-21.4, NAV-17.3, NAV-12.6): the results of `POST /search` (CON-16.5), in the order of
 * the answer, with "Load more" for the next page. They follow what is typed: from 2 characters a
 * search is sent when no key was pressed for `delay.rest`, or at once with Enter. The answer to an
 * earlier text is never shown, and the results on screen stay until the new ones arrive.
 */
import { REST_DELAY } from "../../base_components";
import type { EntryDocument, ServerCalls } from "../../server_client/calls/index";
import { type ShownHomeFailure, shownHomeFailure } from "../home/failure";
import { searchTextOf } from "./text";

/** How many results a page asks for. */
export const RESULTS_PAGE = 50;

/** From how many characters a search is sent by itself (NAV-21.4). */
const FEWEST_TYPED = 2;

/** The results of one search. */
export interface SearchAnswer {
  /** The text searched. */
  readonly text: string;
  /** The entries found, in the order of the answer. */
  readonly items: readonly EntryDocument[];
  /** The cursor of the next page. */
  readonly after: string | undefined;
  /** What the Error state shows, when the search failed. */
  readonly failure: ShownHomeFailure | undefined;
}

/** What the screen is told of its search. */
export interface SearchListener {
  /** A text is searched: its address takes the place of the one shown. */
  readonly searched: (text: string) => void;
  /** A page arrived: how many results are shown. */
  readonly arrived: (count: number) => void;
}

/** The search of the screen, and what it shows. */
export class Search {
  /** The results shown; none before the first answer, or with no text. */
  answer: SearchAnswer | undefined = $state.raw();
  /** Whether a search is running. */
  isRunning = $state(false);

  readonly #calls: ServerCalls;
  readonly #listener: SearchListener;
  #text = "";
  #rest: ReturnType<typeof setTimeout> | undefined;
  #running: AbortController | undefined;

  /** The search through `calls`, told to `listener`. */
  constructor(calls: ServerCalls, listener: SearchListener) {
    this.#calls = calls;
    this.#listener = listener;
  }

  /** The text last searched. */
  get text(): string {
    return this.#text;
  }

  /** What was typed is `typed`: it is searched once no key is pressed for `delay.rest`. */
  typed(typed: string): void {
    clearTimeout(this.#rest);
    const text = searchTextOf(typed);
    if (text === undefined || text === this.#text) {
      return;
    }
    if (text === "") {
      this.#clear();
      return;
    }
    if ([...text].length >= FEWEST_TYPED) {
      this.#rest = setTimeout(() => {
        this.#tell(text);
      }, REST_DELAY);
    }
  }

  /** Enter was pressed with `typed` in the field: it is searched at once. */
  entered(typed: string): void {
    clearTimeout(this.#rest);
    const text = searchTextOf(typed);
    if (text !== undefined && text !== "" && text !== this.#text) {
      this.#tell(text);
    }
  }

  /** The address holds `text`: it is searched, unless it is the text already shown. */
  open(text: string): void {
    if (text === this.#text) {
      return;
    }
    if (text === "") {
      this.#clear();
      return;
    }
    this.#text = text;
    void this.#read();
  }

  /** Reads the results of the text shown again. */
  again(): void {
    void this.#read();
  }

  /** Reads the next page and adds it: how many arrived. */
  async more(): Promise<number> {
    const { answer } = this;
    if (answer?.after === undefined) {
      return 0;
    }
    return this.#read(answer);
  }

  /** The screen is gone: nothing more is sent. */
  stop(): void {
    clearTimeout(this.#rest);
    this.#running?.abort();
  }

  /** No text is searched any more. */
  #clear(): void {
    this.#running?.abort();
    this.#text = "";
    this.answer = undefined;
    this.isRunning = false;
  }

  /** Searches `text` and tells the screen. */
  #tell(text: string): void {
    this.open(text);
    this.#listener.searched(text);
  }

  /**
   * Reads the first page, or the one after `before`, and adds it: how many arrived. An answer that
   * comes after another search is dropped.
   */
  async #read(before?: SearchAnswer): Promise<number> {
    const text = this.#text;
    this.#running?.abort();
    const current = new AbortController();
    this.#running = current;
    this.isRunning = true;
    const page = before?.after === undefined ? {} : { after: before.after };
    const called = await this.#calls
      .library()
      .search({ text, limit: RESULTS_PAGE, ...page }, "act", current.signal);
    if (current.signal.aborted) {
      return 0;
    }
    this.isRunning = false;
    if (called.kind !== "document") {
      if (before === undefined) {
        this.answer = { text, items: [], after: undefined, failure: shownHomeFailure(called) };
      }
      return 0;
    }
    const items = [...(before?.items ?? []), ...called.value.items];
    this.answer = { text, items, after: called.value.after, failure: undefined };
    this.#listener.arrived(items.length);
    return called.value.items.length;
  }
}
