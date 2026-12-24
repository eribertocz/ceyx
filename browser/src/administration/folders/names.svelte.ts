/**
 * The names of the folders where items are (NAV-17.2, NAV-17.3, NAV-20.2): each folder read once
 * with `GET /folders/{folder}`, however many items it holds; a folder at the top is
 * `folders.top`. A folder that answers `CYX_LIB_NOT_FOUND` is gone (`trash.from_gone`); one whose
 * read fails otherwise shows nothing.
 */
import type { Identifier } from "../../contracts";
import type { ServerCalls } from "../../server_client/calls/index";
import { isNotFound } from "./failure";

/** The name of a folder, as far as it is known. */
export type FolderNaming =
  | { readonly kind: "named"; readonly name: string }
  | { readonly kind: "reading" }
  | { readonly kind: "gone" }
  | { readonly kind: "unknown" };

/** The names of the folders read so far. */
export class FolderNames {
  readonly #calls: ServerCalls;
  #names: Readonly<Record<string, FolderNaming>> = $state.raw({});
  readonly #asked = new Set<string>();

  /** The names read through `calls`. */
  constructor(calls: ServerCalls) {
    this.#calls = calls;
  }

  /** Gives `name` to the folder `id` already known, so that it is not read. */
  know(id: Identifier, name: string): void {
    this.#names = { ...this.#names, [id.text]: { kind: "named", name } };
  }

  /**
   * The name of the folder `id`, read the first time it is asked for. The read starts after the
   * drawing that asked, so that drawing changes nothing.
   */
  of(id: Identifier): FolderNaming {
    const known = this.#names[id.text];
    if (known !== undefined) {
      return known;
    }
    if (!this.#asked.has(id.text)) {
      this.#asked.add(id.text);
      queueMicrotask(() => void this.#readName(id));
    }
    return { kind: "reading" };
  }

  /**
   * The name of the folder `id` as a place is written: `top` without a folder, nothing while it is
   * read or when it cannot be (NAV-17.2, NAV-15.5).
   */
  nameOrTop(id: Identifier | undefined, top: string): string {
    if (id === undefined) {
      return top;
    }
    const naming = this.of(id);
    return naming.kind === "named" ? naming.name : "";
  }

  /** Reads the folder `id` and keeps its name. */
  async #readName(id: Identifier): Promise<void> {
    if (Object.hasOwn(this.#names, id.text)) {
      return;
    }
    const called = await this.#calls.library().folder(id, "auto");
    if (Object.hasOwn(this.#names, id.text)) {
      return;
    }
    if (called.kind === "document") {
      this.#names = { ...this.#names, [id.text]: { kind: "named", name: called.value.name } };
    } else {
      this.#names = {
        ...this.#names,
        [id.text]: { kind: isNotFound(called) ? "gone" : "unknown" },
      };
    }
  }
}
