/**
 * What an item leads to in 0.3.0 (NAV-16.3). No dashboard can be opened in 0.3.0 (RDM-4.1): a
 * favorite entry, a pinned entry and a search result lead to the place of the entry,
 * `/folders/<its folder>?item=<id>`; a favorite or pinned folder leads to `/folders/<id>`. Nothing
 * leads to a screen that does not exist.
 */

import type { Identifier } from "../contracts";
import type { ScreenAddress } from "./addresses";

/** What the place of an entry is read from: its `id` and the `id` of its folder. */
export interface PlacedEntry {
  /** The `id` of the entry. */
  readonly id: Identifier;
  /** The `id` of its folder; absent when it has none. */
  readonly folder?: Identifier;
}

/** The place of `entry` (NAV-16.3); none when it is in no folder, since nothing leads there. */
export function placeOfEntry(entry: PlacedEntry): ScreenAddress | undefined {
  return entry.folder === undefined
    ? undefined
    : { screen: "folders", folder: entry.folder, item: entry.id };
}

/** Where the folder `folder` leads: Folders, with it open (NAV-16.3). */
export function placeOfFolder(folder: Identifier): ScreenAddress {
  return { screen: "folders", folder };
}
