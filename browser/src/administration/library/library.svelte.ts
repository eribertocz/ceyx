/**
 * The area Library of Administration (NAV-15.5, ADM-3.8): every entry, from `GET /entries` with
 * the rights of `library_admin`, or the trash bin of everyone, from `GET /entries` with `trash`,
 * in pages with "Load more".
 */
import type { Identifier } from "../../contracts";
import type { EntryDocument, ServerCalls } from "../../server_client/calls/index";
import { PAGE_SIZE, PagedList } from "../folders/paged.svelte";

/** What the Segmented control `admin.library.show` chooses. */
export type LibraryShown = "all" | "trash";

/** The list of the area Library for `shown`, read through `calls`. */
export function libraryList(calls: ServerCalls, shown: LibraryShown): PagedList<EntryDocument> {
  return new PagedList((after) =>
    calls.library().entries(
      {
        ...(shown === "trash" ? { trash: true } : {}),
        limit: PAGE_SIZE,
        ...(after === undefined ? {} : { after }),
      },
      "act",
    ),
  );
}

/** The folder of `entry`, or the one it came from in the trash bin; none for an entry of none. */
export function folderOfEntry(entry: EntryDocument): Identifier | undefined {
  return entry.trash?.from ?? entry.folder;
}

/** The menu of `entry` (NAV-15.5): its folder in Folders, and, in the trash bin, recover. */
export function libraryActs(
  entry: EntryDocument,
  shown: LibraryShown,
  folderHref: (folder: Identifier) => string,
) {
  const folder = folderOfEntry(entry);
  return [
    ...(folder === undefined
      ? []
      : [
          {
            href: folderHref(folder),
            text: "admin.library.open_folder" as const,
            icon: "folder" as const,
          },
        ]),
    ...(shown === "trash"
      ? [{ value: "recover", text: "admin.library.recover" as const, icon: "undo-2" as const }]
      : []),
  ];
}
