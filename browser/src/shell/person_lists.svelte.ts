/**
 * The person's favorites and pinned items as the screens show them (CON-19.5, UXQ-5.5): a change
 * is shown at once, before the server answers, and sent; a refusal brings the lists of the record
 * back (NAV-21.5).
 */
import type { PersonLists } from "../administration";
import type { PersonChange, PersonDocument } from "../server_client/calls/index";

/** The lists of a change. */
type ChangedLists = Pick<PersonChange, "favorites" | "pinned">;

/** Whether `held` and `shown` name the same items in the same order. */
function isSame(held: PersonLists["pinned"], shown: PersonLists["pinned"] | undefined): boolean {
  return (
    shown !== undefined && held.map((id) => id.text).join() === shown.map((id) => id.text).join()
  );
}

/** The lists of the person signed in. */
export class ListsShown {
  #held: PersonLists = $state.raw({ favorites: [], pinned: [] });
  #changed: ChangedLists = $state.raw({});

  readonly #send: (change: PersonChange) => void;

  /** The lists whose changes `send` sends to the server. */
  constructor(send: (change: PersonChange) => void) {
    this.#send = send;
  }

  /** The lists now, each with the change not yet answered. */
  readonly now: PersonLists = $derived({
    favorites: this.#changed.favorites ?? this.#held.favorites,
    pinned: this.#changed.pinned ?? this.#held.pinned,
  });

  /** Changes a list: on screen at once, then in the person's record (CON-19.8). */
  change(change: PersonChange): void {
    this.#changed = { ...this.#changed, ...change };
    this.#send(change);
  }

  /** The record is now `person`: a change it holds is no longer one. */
  held(person: PersonDocument): void {
    this.#held = { favorites: person.favorites ?? [], pinned: person.pinned ?? [] };
    const { favorites, pinned } = this.#changed;
    this.#changed = {
      ...(favorites === undefined || isSame(this.#held.favorites, favorites) ? {} : { favorites }),
      ...(pinned === undefined || isSame(this.#held.pinned, pinned) ? {} : { pinned }),
    };
  }

  /** The server refused `change`: whether it held a list, which is again that of the record. */
  refused(change: PersonChange): boolean {
    const { favorites, pinned } = change;
    if (favorites === undefined && pinned === undefined) {
      return false;
    }
    this.#changed = {
      ...(favorites === undefined && this.#changed.favorites !== undefined
        ? { favorites: this.#changed.favorites }
        : {}),
      ...(pinned === undefined && this.#changed.pinned !== undefined
        ? { pinned: this.#changed.pinned }
        : {}),
    };
    return true;
  }
}
