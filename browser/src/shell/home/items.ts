/**
 * The items Home lists (NAV-17.2, NAV-17.3): a favorite read by its `id`, a folder or an entry; no
 * entry `id` starts with `f_` or `p_` (CON-16.10), so such an `id` is read with
 * `GET /folders/{id}` and any other with `GET /entries/{id}`. What each leads to is its place
 * (NAV-16.3). Home is in the Shell and never imports Administration (NAV-15.10).
 */
import type { Identifier } from "../../contracts";
import type { IconName } from "../../icons";
import { hrefOf, placeOfEntry, placeOfFolder } from "../../router";
import type {
  Called,
  EntryDocument,
  FolderDocument,
  ServerCalls,
} from "../../server_client/calls/index";
import type { TextKey } from "../../texts";

/** An item Home shows: a folder or an entry, as read. */
export type HomeItem =
  | { readonly kind: "folder"; readonly folder: FolderDocument }
  | { readonly kind: "entry"; readonly entry: EntryDocument };

/** The starts of the `id` of a shared and of a personal folder (CON-16.10). */
const FOLDER_STARTS = ["f_", "p_"] as const;

/** Whether `id` names a folder. */
export function namesFolder(id: Identifier): boolean {
  return FOLDER_STARTS.some((start) => id.text.startsWith(start));
}

/** Reads the item `id`: a folder or an entry, by the start of its `id`. */
export async function readItem(calls: ServerCalls, id: Identifier): Promise<Called<HomeItem>> {
  if (namesFolder(id)) {
    const called = await calls.library().folder(id, "auto");
    return called.kind === "document"
      ? { kind: "document", value: { kind: "folder", folder: called.value } }
      : called;
  }
  const called = await calls.library().entry(id, "auto");
  return called.kind === "document"
    ? { kind: "document", value: { kind: "entry", entry: called.value } }
    : called;
}

/** What tells `item` from the others. */
export function homeKey(item: HomeItem): string {
  return item.kind === "folder" ? `folder ${item.folder.id.text}` : `entry ${item.entry.id.text}`;
}

/** The name of `item`. */
export function homeName(item: HomeItem): string {
  return item.kind === "folder" ? item.folder.name : item.entry.name;
}

/** The address `item` leads to (NAV-16.3). */
export function homeHref(item: HomeItem): string {
  if (item.kind === "folder") {
    return hrefOf(placeOfFolder(item.folder.id));
  }
  const place = placeOfEntry(item.entry);
  return place === undefined ? hrefOf({ screen: "folders" }) : hrefOf(place);
}

/** The folder `item` is in; none for a folder at the top. */
export function homeFolder(item: HomeItem): Identifier | undefined {
  return item.kind === "folder" ? item.folder.parent : item.entry.folder;
}

/** The icon of the kind of `item` (NAV-16.4). */
export function homeIcon(item: HomeItem): IconName {
  if (item.kind === "entry") {
    return "layout-dashboard";
  }
  return item.folder.kind === "personal" ? "folder-lock" : "folder";
}

/** The text of each kind of entry. */
const ENTRY_KINDS: Readonly<Record<EntryDocument["kind"], TextKey>> = {
  dashboard: "kind.dashboard",
  pattern: "kind.pattern",
  library_panel: "kind.library_panel",
  view: "kind.dashboard",
};

/** The text of the kind of `item` (`kind.*`, NAV-17.3). */
export function homeKind(item: HomeItem): TextKey {
  return item.kind === "folder" ? "kind.folder" : ENTRY_KINDS[item.entry.kind];
}
