/**
 * Favorites on Home (NAV-17.2, NAV-12.2): the items of `favorites` in the person's order, the
 * first 20 read and shown, and "Load more" for the next 20. An item answered `CYX_LIB_NOT_FOUND` is
 * left out without a count; a read that fails otherwise shows the Error state with "Retry".
 */
import type { Identifier } from "../../contracts";
import type { ServerCalls } from "../../server_client/calls/index";
import { type ShownHomeFailure, leftOut, shownHomeFailure } from "./failure";
import { type HomeItem, readItem } from "./items";

/** How many favorites are shown at a time. */
export const FAVORITES_PAGE = 20;

/** The state of Favorites. */
export type FavoritesState = "loading" | "ready" | "failed";

/** The favorites of Home. */
export class Favorites {
  /** The items read and shown, in the person's order. */
  items: readonly HomeItem[] = $state([]);
  /** Whether they are being read, read or failed. */
  state: FavoritesState = $state("loading");
  /** What the Error state shows. */
  failure: ShownHomeFailure | undefined = $state();
  /** How many of the favorites were asked for so far. */
  asked = $state(0);

  readonly #calls: ServerCalls;
  readonly #ids: () => readonly Identifier[];

  /** The favorites `ids` gives, read through `calls`. */
  constructor(calls: ServerCalls, ids: () => readonly Identifier[]) {
    this.#calls = calls;
    this.#ids = ids;
  }

  /** How many come with "Load more": the next 20, or fewer at the end; none when all are asked. */
  get next(): number {
    return Math.min(FAVORITES_PAGE, Math.max(0, this.#ids().length - this.asked));
  }

  /** Reads the first 20 again. */
  async load(): Promise<void> {
    this.state = "loading";
    this.items = [];
    this.asked = 0;
    await this.#readNext("load");
  }

  /** Reads the next 20 and adds them: how many were added. */
  async more(): Promise<number> {
    return this.#readNext("more");
  }

  /** Reads the next favorites; a failure shows the Error state. */
  async #readNext(why: "load" | "more"): Promise<number> {
    const ids = this.#ids().slice(this.asked, this.asked + FAVORITES_PAGE);
    const reads = await Promise.all(ids.map((id) => readItem(this.#calls, id)));
    const failed = reads.find((called) => called.kind !== "document" && !leftOut(called));
    if (failed !== undefined && failed.kind !== "document") {
      this.failure = shownHomeFailure(failed);
      this.state = why === "load" ? "failed" : this.state;
      return 0;
    }
    const added = reads.flatMap((called) => (called.kind === "document" ? [called.value] : []));
    this.items = [...this.items, ...added];
    this.asked += ids.length;
    this.failure = undefined;
    this.state = "ready";
    return added.length;
  }
}
