/**
 * What the polite live region says once an act is done (NAV-19.1 to NAV-19.8, NAV-20.3): the
 * text of each act with the name of the item; after a deletion the notice `dialog.deleted` with
 * the Button `dialog.deleted.undo`, which sends the recovery; after a recovery the notice
 * `trash.recovered` with the Link `trash.recovered.show` to its place. A refused recovery is a
 * negative notice with the text of its code.
 */
import type { Text } from "../../base_components";
import type { DialogDone } from "./actions.svelte";
import { plainAct } from "./acts";
import { failureText } from "./failure";
import { type LibraryItem, idOf, nameOf } from "./items";
import type { FolderPorts } from "./ports";

/** What is said once `done` is done; none for a deletion, whose notice says it. */
export function saidAfter(done: DialogDone): Text | undefined {
  const name = nameOf(done.item);
  switch (done.kind) {
    case "rename":
      return { key: "dialog.renamed", arguments: { name } };
    case "tags":
      return { key: "dialog.tags.saved", arguments: { name } };
    case "move":
      return { key: "dialog.moved", arguments: { name, folder: done.folder } };
    case "access":
      return { key: "dialog.access.saved", arguments: { name } };
    case "delete":
      return undefined;
  }
}

/** The address of the place of `item` (NAV-16.3). */
export function placeHref(ports: FolderPorts, item: LibraryItem): string {
  return item.kind === "folder"
    ? ports.places.folder(item.folder.id)
    : ports.places.entry(item.entry);
}

/**
 * Recovers `item` from the trash bin (NAV-20.3): done, `recovered` is told and the notice says so
 * with the Link to its place; refused, a negative notice with the text of the code.
 */
export async function recover(
  ports: FolderPorts,
  item: LibraryItem,
  recovered: (item: LibraryItem) => void,
): Promise<void> {
  const called = await plainAct(ports.calls, item, "recover");
  const identity = `trash ${idOf(item).text}`;
  if (called.kind !== "document") {
    ports.voice.notice({ identity, tone: "negative", message: failureText(called) });
    return;
  }
  recovered(called.value);
  ports.voice.notice({
    identity,
    tone: "positive",
    message: { key: "trash.recovered", arguments: { name: nameOf(called.value) } },
    action: { kind: "link", text: "trash.recovered.show", href: placeHref(ports, called.value) },
  });
}

/** Shows the notice of the deletion of `item`, whose Undo recovers it, once (NAV-19.8). */
export function noticeDeleted(
  ports: FolderPorts,
  item: LibraryItem,
  recovered: (item: LibraryItem) => void,
): void {
  let isUndone = false;
  ports.voice.notice({
    identity: `trash ${idOf(item).text}`,
    tone: "positive",
    message: { key: "dialog.deleted", arguments: { name: nameOf(item) } },
    action: {
      kind: "button",
      text: "dialog.deleted.undo",
      onPress: () => {
        if (!isUndone) {
          isUndone = true;
          void recover(ports, item, recovered);
        }
      },
    },
  });
}
