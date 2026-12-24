/**
 * What Folders keeps for the visit and nowhere else (NAV-12.3, NAV-18.1, NAV-18.2): whether the items
 * are drawn as a list, the default, or as cards, and the folders read so far, so that opening another
 * folder reads none of them again. It lives in the memory of the window, so that a reload shows the
 * list again, and choosing it adds no step to the history (NAV-16.1).
 */
import type { Identifier } from "../../contracts";
import { LibraryTree } from "./library_tree.svelte";
import type { FolderPorts } from "./ports";

/** What the screens of folders keep for the visit. */
export class VisitView {
  /** A list or cards. */
  view: "list" | "cards" = $state("list");

  #folders: LibraryTree | undefined;

  /** The folders of the library, read through the `ports` of the first screen that asks. */
  folders(ports: FolderPorts): LibraryTree {
    this.#folders ??= new LibraryTree(ports.calls, ports.self);
    return this.#folders;
  }

  /** An event named the folder `folder`, or every folder without one (NAV-18.1). */
  changed(folder: Identifier | undefined): void {
    this.#folders?.mark(folder);
  }
}
