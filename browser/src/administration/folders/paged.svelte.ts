/**
 * A list read in pages by a cursor (CON-31, DSG-10.3): its first page when it opens, then the
 * next page each time "Load more" is pressed, never by itself. "Load more" names the size of the
 * page asked, since a cursor gives no total. A failed read keeps what was read and shows the
 * Error state with "Retry" in its own place (NAV-18.5).
 */
import type { Called, Page } from "../../server_client/calls/index";
import { type ShownFailure, shownFailure } from "./failure";

/** How many items a page asks for: the default of the lists (CON-64.4, CON-64.5). */
export const PAGE_SIZE = 50;

/** Reads the page after `after`, or the first without it. */
export type PageRead<T> = (after: string | undefined) => Promise<Called<Page<T>>>;

/** The most items a page may ask for (CON-64.3). */
const LARGEST_PAGE = 200;

/**
 * Reads at least `count` items with `read`, page after page, or all there are: the items and the cursor
 * after them; none when a page is refused.
 */
export async function readUpTo<T>(
  count: number,
  read: (page: { readonly limit: number; readonly after?: string }) => Promise<Called<Page<T>>>,
): Promise<{ readonly items: readonly T[]; readonly after: string | undefined } | undefined> {
  const items: T[] = [];
  let after: string | undefined;
  do {
    const limit = Math.min(LARGEST_PAGE, Math.max(1, count - items.length));
    const called = await read({ limit, ...(after === undefined ? {} : { after }) });
    if (called.kind !== "document") {
      return undefined;
    }
    items.push(...called.value.items);
    after = called.value.after;
  } while (after !== undefined && items.length < count);
  return { items, after };
}

/** The state of a paged list. */
export type PagedState = "loading" | "ready" | "failed";

/** A list read in pages. */
export class PagedList<T> {
  /** The items read, in the order of the answers. */
  items: readonly T[] = $state.raw([]);
  /** Whether it is being read for the first time, read, or failed. */
  state: PagedState = $state("loading");
  /** What the Error state shows, when the last read failed. */
  failure: ShownFailure | undefined = $state.raw();
  /** The cursor of the next page; none on the last page. */
  after: string | undefined = $state();

  readonly #read: PageRead<T>;
  #turn = 0;

  /** A list read with `read`. */
  constructor(read: PageRead<T>) {
    this.#read = read;
  }

  /** Reads the first page again, in the place of what was read. */
  async load(): Promise<void> {
    const turn = ++this.#turn;
    this.state = "loading";
    this.failure = undefined;
    const called = await this.#read(undefined);
    if (turn !== this.#turn) {
      return;
    }
    if (called.kind !== "document") {
      this.items = [];
      this.after = undefined;
      this.failure = shownFailure(called);
      this.state = "failed";
      return;
    }
    this.items = called.value.items;
    this.after = called.value.after;
    this.state = "ready";
  }

  /** Reads the next page and adds it: how many were added, none when it failed. */
  async more(): Promise<number> {
    const turn = this.#turn;
    const called = await this.#read(this.after);
    if (turn !== this.#turn) {
      return 0;
    }
    if (called.kind !== "document") {
      this.failure = shownFailure(called);
      return 0;
    }
    this.items = [...this.items, ...called.value.items];
    this.after = called.value.after;
    this.failure = undefined;
    return called.value.items.length;
  }

  /** Holds `items`, read beside it, with the cursor of what follows them; a read under way is left. */
  replace(items: readonly T[], after: string | undefined): void {
    this.#turn += 1;
    this.items = items;
    this.after = after;
    this.failure = undefined;
    this.state = "ready";
  }

  /** Takes out every item `leaves` holds for (NAV-19.8, NAV-20.3). */
  remove(leaves: (item: T) => boolean): void {
    this.items = this.items.filter((item) => !leaves(item));
  }
}
