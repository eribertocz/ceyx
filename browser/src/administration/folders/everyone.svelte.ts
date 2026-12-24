/**
 * Every folder of the installation, for the area Folders of Administration (NAV-15.3, NAV-21.10):
 * first every page of `GET /admin/personal_folders`, whose order the personal folders of everyone
 * take, then every page of `GET /folders`. The ones on the screen stay until they are read again.
 */
import type { Identifier } from "../../contracts";
import type { FolderDocument } from "../../server_client/calls/index";
import { personalFolderList, readEveryPage } from "../people/listing.svelte";
import type { PersonalFolder } from "../people/person";
import { type ShownFailure, shownFailure } from "./failure";
import type { KnownFolders } from "./known";
import type { FolderPorts } from "./ports";
import {
  type FolderTree,
  NOTHING_READ,
  folderTreeOf,
  readEveryFolder,
  withFoldersOf,
} from "./tree";

/** Every folder of the installation. */
export class EveryonesFolders implements KnownFolders {
  /** The folders, whole once they are read. */
  tree: FolderTree = $state.raw(NOTHING_READ);
  /** What the Error state shows, once a read failed. */
  failure: ShownFailure | undefined = $state.raw();
  /** The personal folders of everyone. */
  personal: readonly PersonalFolder[] = $state.raw([]);

  readonly #ports: FolderPorts;

  /** The folders read through `ports`. */
  constructor(ports: FolderPorts) {
    this.#ports = ports;
  }

  /** Reads them, again when they were read before. */
  async read(): Promise<void> {
    this.failure = undefined;
    const personal = personalFolderList(this.#ports.calls);
    await personal.load();
    await readEveryPage(personal);
    if (personal.failure !== undefined) {
      this.failure = personal.failure;
      return;
    }
    this.personal = personal.items;
    const reading = await readEveryFolder(this.#ports.calls);
    if (reading.kind === "failed") {
      this.failure = shownFailure(reading.failure);
      return;
    }
    const everyone = personal.items.map((each) => each.folder.text);
    this.tree = folderTreeOf(reading.folders, this.#ports.self, everyone);
  }

  /** What a list of those at the top draws: every folder, once they are read. */
  get drawn(): FolderTree | undefined {
    return this.tree.isWhole ? this.tree : undefined;
  }

  /** Keeps `folders`, just read, as every folder directly in `parent`. */
  keepLevel(parent: Identifier, folders: readonly FolderDocument[]): void {
    this.tree = withFoldersOf(this.tree, parent, folders);
  }
}
