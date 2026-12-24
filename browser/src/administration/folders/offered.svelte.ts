/**
 * What another person changed in the open folder, offered and shown (NAV-21.17): the offer on the
 * screen, and, once it is taken, which items are new or changed, and for how long their light says so.
 */
import { NOTICE_DELAY, type Text } from "../../base_components";
import type { Identifier } from "../../contracts";
import { type ItemChange, type ItemNews, changesBetween } from "./changes";
import { countOf } from "./dates";
import { type LibraryItem, identityOf, keyOf } from "./items";
import type { FolderListing, FolderPart } from "./listing.svelte";
import type { FolderPorts } from "./ports";
import { until } from "./until.svelte";
import { FolderWatch, type Offered } from "./watch";

/** What the screen of an open folder does for its offer. */
export interface OfferedScreen {
  /** The list of the folder open now. */
  readonly listing: () => FolderListing;
  /** Whether an act of the person is under way: what it changes is no news to them. */
  readonly isActing: () => boolean;
  /**
   * The items `keys`, new or changed, are in the list: the focus goes to the first in sight, or to the
   * first of all, for which `seek` brings its row into sight, or to the heading without any.
   */
  readonly shown: (keys: readonly string[], seek: (key: string) => void) => void;
  /** The folder could not be read: what opening it answers now is shown. */
  readonly unread: () => void;
}

/** The changes offered in the open folder, and the ones shown. */
export class ChangesOffered implements ItemNews {
  /** Whether what changed is lit. */
  isTinted = $state(false);
  /** The key of the item to bring into sight, if any. */
  sought: string | undefined = $state();

  readonly #ports: FolderPorts;
  readonly #screen: OfferedScreen;
  readonly #stopHearing: () => void;
  /** The items new or changed since the folder was opened, by their key. */
  #changed: ReadonlyMap<string, ItemChange> = $state.raw(new Map());
  #watch: FolderWatch<FolderPart> | undefined;
  #watched: Identifier | undefined;
  #fading: ReturnType<typeof setTimeout> | undefined;

  /** The changes offered on `screen`, drawn with `ports`. */
  constructor(ports: FolderPorts, screen: OfferedScreen) {
    this.#ports = ports;
    this.#screen = screen;
    this.#stopHearing = ports.news.hear((folder) => {
      if (folder === undefined || folder.text === this.#watched?.text) {
        this.#watch?.changed();
      }
    });
  }

  /** Whether the item of `key` is new or changed. */
  readonly holds = (key: string): boolean => this.#changed.has(key);

  /** What happened to the item of `key`, if anything. */
  readonly changeOf = (key: string): ItemChange | undefined => this.#changed.get(key);

  /** `folder` is open now, or the top without one: what was of the one before it is gone. */
  open(folder: Identifier | undefined): void {
    this.#leave();
    this.#watched = folder;
    if (folder === undefined) {
      return;
    }
    const listing = this.#screen.listing();
    const watch = new FolderWatch<FolderPart>({
      shown: () => listing.rows,
      read: () => this.#read(listing, folder),
      offer: (offered) => this.#offer(offered),
    });
    listing.onRead = () => {
      watch.renewed();
    };
    this.#watch = watch;
  }

  /** The person's own act read the folders of the list again. */
  renewed(): void {
    this.#watch?.renewed();
  }

  /** The screen is gone. */
  stop(): void {
    this.#stopHearing();
    this.#leave();
  }

  /** Leaves the folder open until now. */
  #leave(): void {
    this.#watch?.stop();
    this.#watch = undefined;
    clearTimeout(this.#fading);
    this.#changed = new Map();
    this.isTinted = false;
    this.sought = undefined;
  }

  /**
   * Reads the part shown, once the person is doing nothing; when what is shown changed meanwhile, by
   * their act, it is read once more, or that act would seem another person's.
   */
  async #read(listing: FolderListing, folder: Identifier): Promise<FolderPart | undefined> {
    let part: FolderPart | undefined;
    let before: string;
    do {
      before = stateOf(listing.rows);
      part = await listing.readPart(folder);
      await until(() => !this.#screen.isActing() && !listing.isLoading);
    } while (part !== undefined && before !== stateOf(listing.rows));
    return part;
  }

  /** Shows what is offered, or takes the offer away. */
  #offer(offered: Offered | undefined): void {
    this.#ports.voice.offer(
      offered === undefined
        ? undefined
        : {
            message: this.#messageOf(offered),
            names: offered.kind === "read" ? offered.changes.names : [],
            act: "folders.changed.show",
            onTake: () => void this.#take(),
            onClose: () => this.#watch?.close(),
          },
    );
  }

  /** The line of the offer: the count of the changes, or that the folder changed. */
  #messageOf(offered: Offered): Text {
    return offered.kind === "read"
      ? {
          key: "folders.changed",
          arguments: { count: countOf(offered.changes.count, this.#ports.formats) },
        }
      : "folders.changed.unread";
  }

  /** The offer was taken: the list shows what was read, and its news stand out for a while. */
  async #take(): Promise<void> {
    const listing = this.#screen.listing();
    const taken = this.#watch?.take()?.part;
    const isWhole = taken !== undefined && listing.holdsShown(taken);
    const part = taken === undefined || isWhole ? taken : await listing.readPart(taken.folder);
    if (part === undefined) {
      this.#screen.unread();
      return;
    }
    const { items } = changesBetween(listing.rows, part.items, part.hasMore);
    listing.show(part);
    this.#stand(items);
    this.#screen.shown([...items.keys()], (key) => {
      this.sought = key;
    });
  }

  /** The items of `changes` stand out until `delay.notice` passes; their chips stay. */
  #stand(changes: ReadonlyMap<string, ItemChange>): void {
    this.sought = undefined;
    this.#changed = new Map([...this.#changed, ...changes]);
    this.isTinted = true;
    clearTimeout(this.#fading);
    this.#fading = setTimeout(() => {
      this.isTinted = false;
    }, NOTICE_DELAY);
  }
}

/** What tells `items`, as they are, from other items or other states of them. */
function stateOf(items: readonly LibraryItem[]): string {
  return items.map((item) => `${keyOf(item)} ${identityOf(item)}`).join("\n");
}
