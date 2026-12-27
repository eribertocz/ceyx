/**
 * The open folder watched for what others change (NAV-21.17): when an event names it, the part of it
 * on the screen is read again behind, at most once every 5 seconds, and compared with what is shown.
 * Nothing moves by itself: the difference is an offer, which the person takes or closes.
 */
import type { LibraryItem } from "./items";
import { type Changes, NO_CHANGES, changesBetween } from "./changes";

/** The least time between two readings of the folder, in milliseconds (NAV-21.17). */
export const READ_EVERY = 5_000;

/** The part of a folder read again. */
export interface ReadPart {
  /** Its items, in the order of the folder. */
  readonly items: readonly LibraryItem[];
  /** Whether more items follow them. */
  readonly hasMore: boolean;
}

/** What is offered: what a reading found, or that the folder changed and could not be read. */
export type Offered =
  { readonly kind: "read"; readonly changes: Changes } | { readonly kind: "unread" };

/** The folder a watch looks at. */
export interface Watched<Part extends ReadPart> {
  /** The items shown now. */
  readonly shown: () => readonly LibraryItem[];
  /** Reads again the part of the folder that is shown; none when it is refused. */
  readonly read: () => Promise<Part | undefined>;
  /** Told what is offered, whenever that changes; none when there is nothing to offer. */
  readonly offer: (offered: Offered | undefined) => void;
}

/** The watch of one open folder. */
export class FolderWatch<Part extends ReadPart> {
  readonly #watched: Watched<Part>;
  #part: Part | undefined;
  #offered: Offered | undefined;
  /** The offer the person closed: the same one does not come back. */
  #closed: Offered | undefined;
  #resting: ReturnType<typeof setTimeout> | undefined;
  /** Whether another event came since the last reading began. */
  #isDue = false;
  #isReading = false;
  #isStopped = false;

  /** A watch of the folder `watched`. */
  constructor(watched: Watched<Part>) {
    this.#watched = watched;
  }

  /** An event named the folder. */
  changed(): void {
    this.#isDue = true;
    void this.#readWhenDue();
  }

  /** The list was read again, by an act or a sort of the person: what is left to offer is looked for. */
  renewed(): void {
    const wasOffered = this.#offered !== undefined;
    this.#forget();
    if (wasOffered) {
      this.changed();
    }
  }

  /** The person closed the offer: only another change brings it back. */
  close(): void {
    this.#closed = this.#offered;
    this.#show(undefined);
  }

  /** The part read that the offer shows, taken once; none when the folder could not be read. */
  take(): { readonly part: Part; readonly changes: Changes } | undefined {
    const { changes } = this.#offered?.kind === "read" ? this.#offered : { changes: NO_CHANGES };
    const part = this.#part;
    this.#forget();
    return part === undefined ? undefined : { part, changes };
  }

  /** The folder is no longer open. */
  stop(): void {
    this.#isStopped = true;
    clearTimeout(this.#resting);
    this.#show(undefined);
  }

  /** Forgets what was read, and offers nothing. */
  #forget(): void {
    this.#part = undefined;
    this.#closed = undefined;
    this.#show(undefined);
  }

  /** Reads the folder again when an event asks for it and the last reading rested long enough. */
  async #readWhenDue(): Promise<void> {
    if (!this.#isDue || this.#isReading || this.#resting !== undefined || this.#isStopped) {
      return;
    }
    this.#isDue = false;
    this.#isReading = true;
    this.#resting = setTimeout(() => {
      this.#resting = undefined;
      void this.#readWhenDue();
    }, READ_EVERY);
    const part = await this.#watched.read();
    this.#isReading = false;
    if (!this.#isStopped) {
      this.#part = part;
      this.#compare();
      void this.#readWhenDue();
    }
  }

  /** Offers the difference between what is shown and what was read. */
  #compare(): void {
    if (this.#part === undefined) {
      this.#show({ kind: "unread" });
      return;
    }
    const { items, hasMore } = this.#part;
    const changes = changesBetween(this.#watched.shown(), items, hasMore);
    this.#show(changes.count === 0 ? undefined : { kind: "read", changes });
  }

  /** Offers `offered`, unless it is what is offered already, or what the person closed. */
  #show(offered: Offered | undefined): void {
    const isClosed = offered?.kind === "read" && isSame(offered, this.#closed);
    const next = isClosed ? undefined : offered;
    if (!isSame(next, this.#offered)) {
      this.#offered = next;
      this.#watched.offer(next);
    }
  }
}

/** Whether `one` and `other` offer the same changes. */
function isSame(one: Offered | undefined, other: Offered | undefined): boolean {
  return one?.kind === "read" && other?.kind === "read"
    ? one.changes.state === other.changes.state
    : one?.kind === other?.kind;
}
