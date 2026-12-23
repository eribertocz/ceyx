/**
 * Favorites on Home (NAV-17.2, NAV-12.2, NAV-21.5): the items of `favorites` in the person's
 * order, the first 20 read and shown, and "Load more" for the next 20. They follow the list of the
 * person: an item taken out leaves at once, and one that comes back is there again, without
 * reading it twice. An item answered `CYX_LIB_NOT_FOUND` is left out without a count; a read that
 * fails otherwise shows the Error state with "Retry".
 */
import type { Identifier } from "../../contracts";
import type { ServerCalls } from "../../server_client/calls/index";
import { type ShownHomeFailure, leftOut, shownHomeFailure } from "./failure";
import { type HomeItem, readItem } from "./items";

/** How many favorites are shown at a time. */
export const FAVORITES_PAGE = 20;

/** The state of Favorites. */
export type FavoritesState = "loading" | "ready" | "failed";

/** The items read, by their `id`; none for one that is left out. */
type ReadItems = Readonly<Record<string, HomeItem | undefined>>;

/** The favorites of Home. */
export class Favorites {
  /** Whether they are being read, read or failed. */
  state: FavoritesState = $state("loading");
  /** What the Error state shows. */
  failure: ShownHomeFailure | undefined = $state();

  #read: ReadItems = $state.raw({});
  #limit = $state(FAVORITES_PAGE);

  readonly #calls: ServerCalls;
  readonly #ids: () => readonly Identifier[];

  /** The favorites `ids` gives, read through `calls`. */
  constructor(calls: ServerCalls, ids: () => readonly Identifier[]) {
    this.#calls = calls;
    this.#ids = ids;
  }

  /** The items shown, in the person's order. */
  readonly items: readonly HomeItem[] = $derived.by(() =>
    this.#asked().flatMap((id) => {
      const item = this.#read[id.text];
      return item === undefined ? [] : [item];
    }),
  );

  /** How many come with "Load more": the next 20, or fewer at the end; none when all are asked. */
  get next(): number {
    return Math.min(FAVORITES_PAGE, Math.max(0, this.#ids().length - this.#limit));
  }

  /** Reads the first 20 again, over their skeleton. */
  async load(): Promise<void> {
    this.state = "loading";
    this.#read = {};
    this.#limit = FAVORITES_PAGE;
    await this.#readMissing("load");
  }

  /** Reads again what is shown, which stays until the answers arrive. */
  async refresh(): Promise<void> {
    const ids = this.#asked();
    const reads = await this.#readAll(ids);
    if (reads !== undefined) {
      this.#read = reads;
      await this.#readMissing("more");
    }
  }

  /** Reads the next 20 and adds them: how many were added. */
  async more(): Promise<number> {
    const before = this.items.length;
    this.#limit += FAVORITES_PAGE;
    await this.#readMissing("more");
    return this.items.length - before;
  }

  /** The list of the person changed: reads what is in it and was never read. */
  async follow(): Promise<void> {
    if (this.state === "ready") {
      await this.#readMissing("more");
    }
  }

  /** The favorites asked for so far. */
  #asked(): readonly Identifier[] {
    return this.#ids().slice(0, this.#limit);
  }

  /**
   * Reads what was asked for and not read, and then what the list of the person got meanwhile; a
   * failure of the first read shows the Error state.
   */
  async #readMissing(why: "load" | "more"): Promise<void> {
    const missing = this.#missing();
    const reads = await this.#readAll(missing);
    if (reads === undefined) {
      this.state = why === "load" ? "failed" : this.state;
      return;
    }
    this.#read = { ...this.#read, ...reads };
    this.failure = undefined;
    this.state = "ready";
    if (this.#missing().length > 0) {
      await this.#readMissing("more");
    }
  }

  /** The favorites asked for and not read. */
  #missing(): readonly Identifier[] {
    return this.#asked().filter((id) => !Object.hasOwn(this.#read, id.text));
  }

  /** The items `ids` name, read; none when a read failed, with its failure kept. */
  async #readAll(ids: readonly Identifier[]): Promise<ReadItems | undefined> {
    const reads = await Promise.all(
      ids.map(async (id) => [id.text, await readItem(this.#calls, id)] as const),
    );
    const items: Record<string, HomeItem | undefined> = {};
    for (const [id, called] of reads) {
      if (called.kind !== "document" && !leftOut(called)) {
        this.failure = shownHomeFailure(called);
        return undefined;
      }
      items[id] = called.kind === "document" ? called.value : undefined;
    }
    return items;
  }
}
