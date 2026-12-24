/**
 * Another person at work in the invented library (NAV-21.17, TST-1.5): what they change is in the
 * library at once, and the event stream names the folder it is in.
 */
import { entry, identity, type Library } from "../../administration/library";
import type { EventFeed } from "./feed";

/** Another person at work. */
export class AnotherPerson {
  readonly #library: Library;
  readonly #feed: EventFeed;

  /** Another person who works in `library`, whose changes `feed` says. */
  constructor(library: Library, feed: EventFeed) {
    this.#library = library;
    this.#feed = feed;
  }

  /** Adds a dashboard in the middle of what `folder` shows, and renames the second one. */
  addAndRename(folder: string): void {
    const may = ["view", "favorites", "organize", "delete"];
    const [first, second] = this.#entriesOf(folder);
    if (first !== undefined && second !== undefined) {
      second["name"] = `${String(second["name"])} (2027)`;
      second["identity"] = identity("c7");
      const added = entry("d_added", `${String(first["name"])} bis`, folder, may);
      this.#library.entries.splice(this.#library.entries.indexOf(first) + 1, 0, added);
      this.#feed.changed(folder);
    }
  }

  /** Moves the third entry of `folder` to another place. */
  moveAway(folder: string): void {
    const [, , , moved] = this.#entriesOf(folder);
    this.#library.entries = this.#library.entries.filter((each) => each !== moved);
    this.#feed.changed(folder);
  }

  /** The entries of `folder`, as the list shows them. */
  #entriesOf(folder: string) {
    return this.#library.entries.filter((each) => each["folder"] === folder);
  }
}
