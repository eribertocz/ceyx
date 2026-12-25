/**
 * What the acts of the menu of an item do (NAV-18.4): adding or removing a favorite or a pin
 * sends `PATCH /me` with the whole list changed (CON-19.5) and says what was done in the polite
 * live region; `item.endorse` and `item.endorse.remove` send their act at once and say it; the
 * other items open their dialog (NAV-19).
 */
import type { LibraryItem } from "./items";
import { idOf, nameOf } from "./items";
import { plainAct } from "./acts";
import { failureText } from "./failure";
import { type ItemAct, listChangeOf } from "./menu";
import type { FolderPorts } from "./ports";

/** A dialog of an item (NAV-19). */
export type DialogKind = "rename" | "tags" | "move" | "access" | "delete";

/** The dialog open, with its item. */
export interface OpenDialog {
  /** Which dialog. */
  readonly kind: DialogKind;
  /** Its item, as read. */
  readonly item: LibraryItem;
}

/** What an act of a dialog did, for the screen to show it. */
export type DialogDone =
  | { readonly kind: "rename" | "tags" | "access" | "delete"; readonly item: LibraryItem }
  | { readonly kind: "move"; readonly item: LibraryItem; readonly folder: string };

/** The acts of the menus of a screen. */
export class ItemActions {
  /** The dialog open, if any. */
  dialog: OpenDialog | undefined = $state();

  readonly #ports: FolderPorts;
  readonly #changed: (item: LibraryItem) => void;

  /** The acts of a screen drawn with `ports`, telling `changed` of an item an act changed. */
  constructor(ports: FolderPorts, changed: (item: LibraryItem) => void) {
    this.#ports = ports;
    this.#changed = changed;
  }

  /** Does `act` on `item`. */
  act(item: LibraryItem, act: ItemAct): void {
    switch (act) {
      case "favorite":
      case "unfavorite":
      case "pin":
      case "unpin":
        this.#changeList(item, act);
        return;
      case "endorse":
      case "unendorse":
        void this.#endorse(item, act);
        return;
      default:
        this.dialog = { kind: act, item };
    }
  }

  /**
   * Closes the dialog: the name of its item, whose menu button takes the focus back (NAV-19.1), or
   * nothing when none was open.
   */
  close(): string {
    const name = this.dialog === undefined ? "" : nameOf(this.dialog.item);
    this.dialog = undefined;
    return name;
  }

  /** Adds or removes `item` from a list of the person, and says it. */
  #changeList(item: LibraryItem, act: "favorite" | "unfavorite" | "pin" | "unpin"): void {
    const change = listChangeOf(act, idOf(item), this.#ports.lists());
    this.#ports.changePerson({ [change.list]: change.items });
    this.#ports.voice.done({ key: change.said, arguments: { name: nameOf(item) } });
  }

  /** Marks `item` as reviewed, or removes the mark, and says it; a refusal is a notice. */
  async #endorse(item: LibraryItem, act: "endorse" | "unendorse"): Promise<void> {
    const called = await plainAct(this.#ports.calls, item, act);
    const name = nameOf(item);
    if (called.kind === "document") {
      this.#changed(called.value);
      this.#ports.voice.done({
        key: act === "endorse" ? "item.endorsed" : "item.endorse.removed",
        arguments: { name },
      });
      return;
    }
    this.#ports.voice.notice({
      identity: `endorse ${idOf(item).text}`,
      tone: "negative",
      message: failureText(called),
    });
  }
}
