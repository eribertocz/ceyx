/**
 * What the event stream says of the library (CON-14.9, CON-14.13): `library_changed` names a folder, and
 * `resync` may be of any. The Shell tells it, and the screens of folders hear it while they are drawn.
 */
import type { Identifier } from "../../contracts";

/** Told the folder an event named; every folder when it named none. */
export type NewsListener = (folder: Identifier | undefined) => void;

/** The news of the folders of the library. */
export class FolderNews {
  readonly #listeners = new Set<NewsListener>();

  /** Something changed in `folder`, or in any folder without one. */
  tell(folder: Identifier | undefined): void {
    for (const listener of this.#listeners) {
      listener(folder);
    }
  }

  /** Tells `listener` what comes from now on; the returned function stops it. */
  hear(listener: NewsListener): () => void {
    this.#listeners.add(listener);
    return () => {
      this.#listeners.delete(listener);
    };
  }
}
