/**
 * Who has access to each folder of Administration (NAV-21.10): the levels of the folder's
 * `effective` (CON-17.8), read with `GET /folders/{folder}` once for each folder whose row stays in
 * view for `delay.rest`, at most 4 at a time, and kept until that folder or one above it changes.
 * The rows passed by while scrolling are never read.
 */
import { REST_DELAY } from "../../base_components";
import type { FolderDocument, ServerCalls } from "../../server_client/calls/index";
import { type FolderTree, pathTo } from "./tree";

/** The most folders read at the same time. */
const MOST_AT_A_TIME = 4;

/** The grants of a folder, its own and those from above. */
export type EffectiveGrants = NonNullable<FolderDocument["effective"]>;

/** What was read of a folder, and the state of it and of those above it when it was. */
interface Known {
  readonly state: string;
  readonly grants: EffectiveGrants;
}

/** Who has access to the folders of a tree. */
export class FolderAccess {
  #known: Readonly<Record<string, Known>> = $state.raw({});

  readonly #calls: ServerCalls;
  #tree: FolderTree | undefined;
  #rest: ReturnType<typeof setTimeout> | undefined;
  #waiting: readonly FolderDocument[] = [];
  readonly #reading = new Set<string>();

  /** The access read through `calls`. */
  constructor(calls: ServerCalls) {
    this.#calls = calls;
  }

  /** The grants of `folder`; none while they are read, or when they cannot be. */
  of(folder: FolderDocument): EffectiveGrants | undefined {
    return this.#known[folder.id.text]?.grants;
  }

  /** The tree is now `tree`: what a folder that changed, or one under it, had is forgotten. */
  follow(tree: FolderTree): void {
    this.#tree = tree;
    this.#known = Object.fromEntries(
      Object.entries(this.#known).filter(([id, known]) => {
        const folder = tree.byId.get(id);
        return folder !== undefined && this.#stateOf(folder) === known.state;
      }),
    );
  }

  /** The rows in view are those of `folders`: they are read once they rest there. */
  view(folders: readonly FolderDocument[]): void {
    clearTimeout(this.#rest);
    this.#waiting = [];
    this.#rest = setTimeout(() => {
      this.#waiting = folders.filter((folder) => folder.kind === "shared");
      this.#readNext();
    }, REST_DELAY);
  }

  /** The screen is gone: nothing more is read. */
  stop(): void {
    clearTimeout(this.#rest);
    this.#waiting = [];
  }

  /** The state of `folder` and of every folder above it. */
  #stateOf(folder: FolderDocument): string {
    const path = this.#tree === undefined ? [folder] : pathTo(this.#tree, folder.id);
    return path.map((each) => each.identity).join(" ");
  }

  /** Reads those that wait while fewer than 4 are being read. */
  #readNext(): void {
    const next = this.#waiting.find(
      ({ id }) => this.#known[id.text] === undefined && !this.#reading.has(id.text),
    );
    if (next === undefined || this.#reading.size >= MOST_AT_A_TIME) {
      return;
    }
    void this.#read(next);
    this.#readNext();
  }

  /** Reads `folder` and keeps who has access to it; one that cannot be read waits no more. */
  async #read(folder: FolderDocument): Promise<void> {
    const id = folder.id.text;
    const state = this.#stateOf(folder);
    this.#reading.add(id);
    const called = await this.#calls.library().folder(folder.id, "auto");
    this.#reading.delete(id);
    if (called.kind === "document") {
      this.#known = { ...this.#known, [id]: { state, grants: called.value.effective ?? [] } };
    } else {
      this.#waiting = this.#waiting.filter((each) => each.id.text !== id);
    }
    this.#readNext();
  }
}
