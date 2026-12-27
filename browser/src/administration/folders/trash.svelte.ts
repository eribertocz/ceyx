/**
 * The Trash bin (NAV-20): two sections, each in pages with "Load more": the folders, from
 * `GET /folders` with `trash`, and the dashboards and other items, from `GET /entries` with
 * `trash`. A section with no row is absent; with no row in both, the one line `trash.empty`. A
 * recovered folder takes out of the list the entries deleted with it (NAV-20.3).
 */
import type { EntryDocument, FolderDocument, ServerCalls } from "../../server_client/calls/index";
import type { InstantWriter } from "./dates";
import { type LibraryItem, idOf } from "./items";
import { PAGE_SIZE, PagedList } from "./paged.svelte";

/** The two sections of the Trash bin. */
export class TrashLists {
  /** The folders in the trash bin. */
  readonly folders: PagedList<FolderDocument>;
  /** The entries in the trash bin. */
  readonly entries: PagedList<EntryDocument>;

  /** The sections read through `calls`. */
  constructor(calls: ServerCalls) {
    const page = (after: string | undefined) => ({
      trash: true,
      limit: PAGE_SIZE,
      ...(after === undefined ? {} : { after }),
    });
    this.folders = new PagedList((after) => calls.library().folders(page(after), "act"));
    this.entries = new PagedList((after) => calls.library().entries(page(after), "act"));
  }

  /** Reads both sections. */
  async open(): Promise<void> {
    await Promise.all([this.folders.load(), this.entries.load()]);
  }

  /** Whether both sections are read and hold nothing: the one line `trash.empty`. */
  get empty(): boolean {
    return (
      this.folders.state === "ready" &&
      this.entries.state === "ready" &&
      this.folders.items.length === 0 &&
      this.entries.items.length === 0
    );
  }

  /** Takes `item`, recovered, out of the list, with the entries deleted with a folder. */
  recovered(item: LibraryItem): void {
    const gone = idOf(item).text;
    if (item.kind === "folder") {
      this.folders.remove((folder) => folder.id.text === gone);
      this.entries.remove((entry) => entry.trash?.with?.text === gone);
    } else {
      this.entries.remove((entry) => entry.id.text === gone);
    }
  }
}

/** Where an item of the trash bin was (NAV-20.2). */
export type WhereItWas =
  | { readonly kind: "top" }
  | { readonly kind: "folder"; readonly folder: FolderDocument["id"] }
  | { readonly kind: "with"; readonly folder: FolderDocument["id"] };

/** Where `item` was: deleted with a folder, in a folder, or at the top. */
export function whereItWas(item: LibraryItem): WhereItWas {
  const trash = item.kind === "folder" ? item.folder.trash : item.entry.trash;
  if (trash?.with !== undefined) {
    return { kind: "with", folder: trash.with };
  }
  return trash?.from === undefined ? { kind: "top" } : { kind: "folder", folder: trash.from };
}

/** The date `which` of the trash state of `item`, as `write` writes it; nothing for an item not in it. */
export function trashDate(
  item: LibraryItem,
  which: "since" | "until",
  write: InstantWriter,
): string {
  const trash = item.kind === "folder" ? item.folder.trash : item.entry.trash;
  return trash === undefined ? "" : write(trash[which]);
}
