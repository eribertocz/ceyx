/**
 * What the screens of Administration and of one's own activity take from the composition, besides
 * what the view of folders takes: the areas of the person's capabilities (ADM-3.1), the address of
 * each area, and the clock of the server client, for the ranges of the activity log (NAV-15.6).
 */
import type { FolderPorts } from "../folders/ports";
import type { Area } from "./areas";

/** What the screens of Administration are drawn with. */
export interface AdministrationPorts extends FolderPorts {
  /** The areas of Administration the person's capabilities hold. */
  readonly areas: readonly string[];
  /** The address of `area`. */
  readonly areaHref: (area: Area) => string;
  /** The instant now, in milliseconds since the epoch, from the port of the server client. */
  readonly now: () => number;
}
