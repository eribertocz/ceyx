/**
 * The open folder (NAV-18.1 to NAV-18.3, NAV-16.3): the folders directly in it, from those known, first
 * and by name; then its entries from `GET /entries` with `folder`, in pages, in the order `name` (the
 * default) or `changed`. The place of an entry draws its row first, above the list, and the list does
 * not repeat it. What another person changed is read beside it, and shown when the person asks
 * (NAV-21.17).
 */
import type { Identifier } from "../../contracts";
import type { EntryDocument, FolderDocument } from "../../server_client/calls/index";
import { type LibraryItem, entryItem, folderItem, nothingToDo } from "./items";
import type { KnownFolders } from "./known";
import { PAGE_SIZE, PagedList, readUpTo } from "./paged.svelte";
import type { FolderPorts } from "./ports";
import { foldersKnownIn } from "./tree";
import type { ReadPart } from "./watch";

/** The order of the entries of a folder (CON-64.5). */
export type EntryOrder = "name" | "changed";

/** The part of the open folder that is shown, read again (NAV-21.17). */
export interface FolderPart extends ReadPart {
  /** The order it was read in. */
  readonly order: EntryOrder;
  /** Every folder directly in it. */
  readonly folders: readonly FolderDocument[];
  /** As many of its entries as were shown, or a page. */
  readonly entries: readonly EntryDocument[];
  /** The cursor of the entries after them. */
  readonly after: string | undefined;
}

/** The rows of a folder: the entry `placed`, if any, then `folders`, then the other `entries`. */
function rowsOf(
  placed: EntryDocument | undefined,
  folders: readonly FolderDocument[],
  entries: readonly EntryDocument[],
): readonly LibraryItem[] {
  const others = entries.filter((entry) => entry.id.text !== placed?.id.text);
  // The entry placed as it is now, when it is among those read.
  const now = entries.find((entry) => entry.id.text === placed?.id.text) ?? placed;
  return [
    ...(now === undefined ? [] : [entryItem(now)]),
    ...folders.map(folderItem),
    ...others.map(entryItem),
  ];
}

/** The open folder of the screen of folders. */
export class FolderListing {
  /** The order of the entries. */
  order: EntryOrder = $state("name");
  /** The entries of the open folder, read in pages. */
  readonly entries: PagedList<EntryDocument>;
  /** The folders directly in the open folder; none while they are not known. */
  readonly folders: readonly FolderDocument[] | undefined = $derived.by(() =>
    this.#folder === undefined
      ? this.#known.drawn?.roots
      : foldersKnownIn(this.#known.tree, this.#folder),
  );
  /** The rows of the list: the placed entry first, then the folders, then the entries. */
  readonly rows: readonly LibraryItem[] = $derived.by(() => {
    if (this.folders === undefined && this.#known.failure === undefined) {
      // The folders come first: a row over those shown would move them (UXQ-1.2).
      return [];
    }
    return rowsOf(this.#placed, this.folders ?? [], this.entries.items);
  });

  /** Told each time the first page of the entries was read again. */
  onRead: () => void = nothingToDo;

  readonly #ports: FolderPorts;
  readonly #folder: Identifier | undefined;
  readonly #known: KnownFolders;
  readonly #placed: EntryDocument | undefined;

  /** The listing of `folder`, or of the top, among `known`, with the place of `placed` if any. */
  constructor(
    ports: FolderPorts,
    folder: Identifier | undefined,
    known: KnownFolders,
    placed?: EntryDocument,
  ) {
    this.#ports = ports;
    this.#folder = folder;
    this.#known = known;
    this.#placed = placed;
    this.entries = new PagedList((after) => this.#readEntries(after));
  }

  /** The open folder; none at the top. */
  get folder(): Identifier | undefined {
    return this.#folder;
  }

  /** The entry whose place is shown, if any. */
  get placed(): EntryDocument | undefined {
    return this.#placed;
  }

  /** Whether what the list shows first is still being read. */
  get isLoading(): boolean {
    const hasEntries = this.#folder !== undefined && this.entries.state === "loading";
    return hasEntries || (this.folders === undefined && this.#known.failure === undefined);
  }

  /** Reads the first page of the entries again; the top has none. */
  async load(): Promise<void> {
    if (this.#folder !== undefined) {
      await this.entries.load();
      this.onRead();
    }
  }

  /** Sorts the entries by `order`, reading their first page again; no step of the history. */
  async sort(order: EntryOrder): Promise<void> {
    if (order === this.order) {
      return;
    }
    this.order = order;
    await this.load();
  }

  /**
   * Reads again the part of the folder that is shown, beside the list (NAV-21.17): its folders and as
   * many of its entries; none when it is refused, or at the top.
   */
  async readPart(): Promise<FolderPart | undefined> {
    const folder = this.#folder;
    if (folder === undefined) {
      return undefined;
    }
    const order = this.order;
    const library = this.#ports.calls.library();
    const shown = Math.max(PAGE_SIZE, this.entries.items.length);
    const [level, entries] = await Promise.all([
      readUpTo(Infinity, (page) => library.folders({ parent: folder, ...page }, "auto")),
      readUpTo(shown, (page) => library.entries({ folder, order, ...page }, "auto")),
    ]);
    return level === undefined || entries === undefined
      ? undefined
      : {
          order,
          folders: level.items,
          entries: entries.items,
          after: entries.after,
          items: rowsOf(this.#placed, level.items, entries.items),
          hasMore: entries.after !== undefined,
        };
  }

  /** Whether `part` still holds all that is shown: neither a sort nor "Load more" came after it. */
  holdsShown(part: FolderPart): boolean {
    const isWhole = part.after === undefined || part.entries.length >= this.entries.items.length;
    return part.order === this.order && isWhole;
  }

  /** Shows `part`, read beside the list. */
  show(part: FolderPart): void {
    if (this.#folder !== undefined) {
      this.#known.keepLevel(this.#folder, part.folders);
      this.entries.replace(part.entries, part.after);
    }
  }

  /** Reads the page of entries after `after`. */
  #readEntries(after: string | undefined) {
    const folder = this.#folder;
    return this.#ports.calls.library().entries(
      {
        ...(folder === undefined ? {} : { folder }),
        order: this.order,
        limit: PAGE_SIZE,
        ...(after === undefined ? {} : { after }),
      },
      "act",
    );
  }
}
