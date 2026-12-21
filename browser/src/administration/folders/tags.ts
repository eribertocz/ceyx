/**
 * The tags of an entry in its dialog (NAV-19.4): a tag is added with its spaces at both ends
 * removed, when it is 1 to 50 characters and not already there, whatever the case of its letters
 * (CNV-4). An entry has at most 20 tags; with 20 the field is disabled.
 */

import type { LibraryItem } from "./items";

/** The most tags of an entry (CON-16.2). */
export const MOST_TAGS = 20;

/** The longest tag, in characters. */
export const LONGEST_TAG = 50;

/** Whether `tags` holds `tag`, whatever the case of its letters. */
function holdsTag(tags: readonly string[], tag: string): boolean {
  const wanted = tag.toLocaleLowerCase();
  return tags.some((each) => each.toLocaleLowerCase() === wanted);
}

/** `tags` with `typed` added, its spaces at both ends removed; unchanged when it cannot be. */
export function withTag(tags: readonly string[], typed: string): readonly string[] {
  const tag = typed.trim();
  const length = [...tag].length;
  if (length < 1 || length > LONGEST_TAG || tags.length >= MOST_TAGS || holdsTag(tags, tag)) {
    return tags;
  }
  return [...tags, tag];
}

/** `tags` without `tag`. */
export function withoutTag(tags: readonly string[], tag: string): readonly string[] {
  return tags.filter((each) => each !== tag);
}

/** Whether `tags` is full, so that its field is disabled. */
export function tagsFull(tags: readonly string[]): boolean {
  return tags.length >= MOST_TAGS;
}

/** The tags of `item`: those of an entry, none for a folder. */
export function tagsOf(item: LibraryItem): readonly string[] {
  return item.kind === "entry" ? (item.entry.tags ?? []) : [];
}
