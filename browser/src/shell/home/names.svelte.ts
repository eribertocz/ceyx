/**
 * The names of the folders where the items of Home are (NAV-17.2, NAV-17.3): each folder read
 * once with `GET /folders/{folder}`, however many items it holds. The read starts after the
 * drawing that asked for it, so that drawing changes nothing.
 */
import type { Identifier } from "../../contracts";
import type { ServerCalls } from "../../server_client/calls/index";
import { type HomeItem, homeFolder } from "./items";

/** The names of the folders read so far. */
export class HomeFolderNames {
  readonly #calls: ServerCalls;
  #names: Readonly<Record<string, string>> = $state({});
  readonly #asked = new Set<string>();

  /** The names read through `calls`. */
  constructor(calls: ServerCalls) {
    this.#calls = calls;
  }

  /** The name of the folder `id`, or none while it is read or when it cannot be. */
  of(id: Identifier): string | undefined {
    const known = this.#names[id.text];
    if (known === undefined && !this.#asked.has(id.text)) {
      this.#asked.add(id.text);
      queueMicrotask(() => void this.#read(id));
    }
    return known;
  }

  /** Reads the folder `id` and keeps its name. */
  async #read(id: Identifier): Promise<void> {
    const called = await this.#calls.library().folder(id, "auto");
    if (called.kind === "document") {
      this.#names = { ...this.#names, [id.text]: called.value.name };
    }
  }
}

/**
 * The place of `item` under its name (NAV-17.2, NAV-17.3): the name of its folder from `names`,
 * `top` for an item at the top, or nothing while the name is read.
 */
export function placeText(item: HomeItem, names: HomeFolderNames, top: string): string {
  const folder = homeFolder(item);
  return folder === undefined ? top : (names.of(folder) ?? "");
}
