import { expect, test } from "vitest";

import { type Sent } from "../administration/library";
import { LONG_FOLDER, largeLibrary } from "./data";

/** A small library of the form of the large one. */
const AMOUNTS = { folders: 200, entries: 1_000, listed: 100 };

/** The items of `items` in `folder`, out of the trash bin. */
function inside(items: readonly Sent[], member: string, folder: string): number {
  return items.filter((item) => item[member] === folder && item["trash"] === undefined).length;
}

test("prf_8_5_uxq_5_3_the_library_has_its_items_and_a_folder_of_the_long_list", () => {
  const library = largeLibrary(AMOUNTS);
  expect(library.folders).toHaveLength(AMOUNTS.folders);
  expect(library.entries).toHaveLength(AMOUNTS.entries);
  expect(new Set(library.entries.map((each) => each["id"])).size).toBe(AMOUNTS.entries);
  const listed =
    inside(library.folders, "parent", LONG_FOLDER) + inside(library.entries, "folder", LONG_FOLDER);
  expect(listed).toBe(AMOUNTS.listed);
  expect(library.installation.people).toHaveLength(AMOUNTS.listed);
  expect(library.installation.personalFolders).toHaveLength(AMOUNTS.listed);
  expect(library.records).toHaveLength(AMOUNTS.listed);
  expect(library.entries.some((each) => each["trash"] !== undefined)).toBe(true);
});

test("prf_8_2_the_library_is_the_same_on_every_run", () => {
  const [one, other] = [largeLibrary(AMOUNTS), largeLibrary(AMOUNTS)];
  expect(one.entries).toEqual(other.entries);
  expect(one.records).toEqual(other.records);
});
