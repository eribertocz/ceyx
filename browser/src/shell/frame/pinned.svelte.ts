/**
 * The pinned items of the bars (NAV-16.4, NAV-2.6): the items of `pinned`, in the person's order,
 * each read by its `id` (a folder for `f_` and `p_`, an entry otherwise, CON-16.10), each a Link
 * with the icon of its kind and its name, to its address (NAV-16.3). While they are read, one
 * skeleton row per item; an item answered `CYX_LIB_NOT_FOUND` is left out without notice; when a
 * read fails otherwise, the list is the one line `frame.pinned.error` with `common.retry`.
 */
import type { Identifier } from "../../contracts";
import type { IconName } from "../../icons";
import type { ServerCalls } from "../../server_client/calls/index";
import { type HomeItem, homeHref, readItem } from "../home";

/** A pinned item as the bars draw it. */
export interface PinnedLink {
  /** What tells it from the others. */
  readonly key: string;
  /** Its name. */
  readonly name: string;
  /** The icon of its kind. */
  readonly icon: IconName;
  /** Its address. */
  readonly href: string;
}

/** The state of the pinned items. */
export type PinnedState =
  | { readonly kind: "loading"; readonly count: number }
  | { readonly kind: "read"; readonly links: readonly PinnedLink[] }
  | { readonly kind: "failed" };

/** The code of an item that does not exist or may not be viewed (CON-13.4). */
const NOT_FOUND_CODE = "CYX_LIB_NOT_FOUND";

/** `item` as a Link of the bars. */
function linkOf(item: HomeItem): PinnedLink {
  if (item.kind === "folder") {
    return {
      key: `folder ${item.folder.id.text}`,
      name: item.folder.name,
      icon: item.folder.kind === "personal" ? "folder-lock" : "folder",
      href: homeHref(item),
    };
  }
  return {
    key: `entry ${item.entry.id.text}`,
    name: item.entry.name,
    icon: "layout-dashboard",
    href: homeHref(item),
  };
}

/** The pinned items of the bars. */
export class PinnedItems {
  /** Their state. */
  state: PinnedState = $state({ kind: "loading", count: 0 });

  readonly #calls: ServerCalls;

  /** The pinned items read through `calls`. */
  constructor(calls: ServerCalls) {
    this.#calls = calls;
  }

  /** Reads `pinned`, in the person's order. */
  async read(pinned: readonly Identifier[]): Promise<void> {
    this.state = { kind: "loading", count: pinned.length };
    const reads = await Promise.all(pinned.map((id) => readItem(this.#calls, id)));
    const failed = reads.some(
      (called) =>
        called.kind !== "document" &&
        !(called.kind === "error" && called.error.error.code === NOT_FOUND_CODE),
    );
    this.state = failed
      ? { kind: "failed" }
      : {
          kind: "read",
          links: reads.flatMap((called) =>
            called.kind === "document" ? [linkOf(called.value)] : [],
          ),
        };
  }
}
