/**
 * The column "last published" of a list of items (NAV-18.3, NAV-17.3, NAV-15.5): in 0.3.0 no act
 * publishes (CON-62.5), so every entry shows `folders.never_published`; the date and the name of
 * who published come with `publish`, in 0.4.0. A folder is never published and shows nothing.
 */
import type { TextKey } from "../../texts";
import type { LibraryItem } from "./items";

/** The text of the column "last published" of `item`; none for a folder. */
export function publishedText(item: LibraryItem): TextKey | undefined {
  return item.kind === "folder" ? undefined : "folders.never_published";
}
