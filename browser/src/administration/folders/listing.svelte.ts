/**
 * The open folder (NAV-18.1 to NAV-18.3, NAV-16.3): the tree, read whole when the screen opens;
 * the folders directly in the open folder, from the tree, first and by name; then its entries
 * from `GET /entries` with `folder`, in pages, in the order `name` (the default) or `changed`. The
 * place of an entry draws its row first, above the list, and the list does not repeat it.
 */
import type { Identifier } from "../../contracts";
import type { EntryDocument, FolderDocument } from "../../server_client/calls/index";
import { type ShownFailure, shownFailure } from "./failure";
import { personalFolderList, readEveryPage } from "../people/listing.svelte";
import type { PersonalFolder } from "../people/person";
import { type LibraryItem, entryItem, folderItem } from "./items";
import { PAGE_SIZE, PagedList } from "./paged.svelte";
import type { FolderPorts } from "./ports";
import { type FolderTree, childrenOf, folderTreeOf, readEveryFolder } from "./tree";

/** The order of the entries of a folder (CON-64.5). */
export type EntryOrder = "name" | "changed";

/** The state of the tree: being read, read, or failed. */
export type TreeState =
  | { readonly kind: "loading" }
  | { readonly kind: "read"; readonly tree: FolderTree }
  | { readonly kind: "failed"; readonly failure: ShownFailure };

/** The open folder of the screen of folders. */
export class FolderListing {
  /** The tree of every folder the person may view. */
  tree: TreeState = $state.raw({ kind: "loading" });
  /** The personal folders of everyone, in Administration (NAV-15.3). */
  personal: readonly PersonalFolder[] = $state.raw([]);
  /** The order of the entries. */
  order: EntryOrder = $state("name");
  /** The entries of the open folder, read in pages. */
  readonly entries: PagedList<EntryDocument>;

  readonly #ports: FolderPorts;
  readonly #folder: Identifier | undefined;
  readonly #placed: EntryDocument | undefined;

  /** The listing of `folder`, or of the top, with the place of `placed` when given. */
  constructor(ports: FolderPorts, folder: Identifier | undefined, placed?: EntryDocument) {
    this.#ports = ports;
    this.#folder = folder;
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

  /** Reads the tree, then the first page of entries, as the screen opens. */
  async open(): Promise<void> {
    await Promise.all([
      this.readTree(),
      this.#folder === undefined ? undefined : this.entries.load(),
    ]);
  }

  /**
   * Reads every page of the tree again (NAV-18.1, NAV-19.2), with the personal folders of
   * `everyone` when given, by their `id`s (NAV-15.3).
   */
  async readTree(everyone?: readonly string[]): Promise<void> {
    this.#waitForTree();
    const reading = await readEveryFolder(this.#ports.calls);
    this.tree =
      reading.kind === "read"
        ? { kind: "read", tree: folderTreeOf(reading.folders, this.#ports.self, everyone) }
        : { kind: "failed", failure: shownFailure(reading.failure) };
  }

  /**
   * Reads the tree of Administration again (NAV-15.3): first every page of
   * `GET /admin/personal_folders`, whose order the personal folders of everyone take.
   */
  async readTreeOfEveryone(): Promise<void> {
    this.#waitForTree();
    const personal = personalFolderList(this.#ports.calls);
    await personal.load();
    await readEveryPage(personal);
    if (personal.failure !== undefined) {
      this.tree = { kind: "failed", failure: personal.failure };
      return;
    }
    this.personal = personal.items;
    await this.readTree(personal.items.map((each) => each.folder.text));
  }

  /** The tree is being read: the one on screen stays until then. */
  #waitForTree(): void {
    if (this.tree.kind !== "read") {
      this.tree = { kind: "loading" };
    }
  }

  /** Sorts the entries by `order`, reading their first page again; no step of the history. */
  async sort(order: EntryOrder): Promise<void> {
    if (order === this.order) {
      return;
    }
    this.order = order;
    await this.entries.load();
  }

  /** The folders directly in the open folder, from the tree; none while it is not read. */
  get folders(): readonly FolderDocument[] {
    return this.tree.kind === "read" ? childrenOf(this.tree.tree, this.#folder) : [];
  }

  /** The rows of the list: the placed entry first, then the folders, then the entries. */
  get rows(): readonly LibraryItem[] {
    const placed = this.#placed;
    const entries = this.entries.items.filter((entry) => entry.id.text !== placed?.id.text);
    return [
      ...(placed === undefined ? [] : [entryItem(placed)]),
      ...this.folders.map(folderItem),
      ...entries.map(entryItem),
    ];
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
