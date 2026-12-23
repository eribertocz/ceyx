/**
 * What a screen of the frame is drawn from once a person is signed in (NAV-1.1): each screen is a
 * component of its own that takes this one value, so that each is a chunk loaded when it first
 * opens (UXQ-6.3).
 */
import type { AdministrationPorts, Area, PersonLists } from "../../administration";
import type { FolderDocument, EntryDocument } from "../../server_client/calls/index";
import type { PreferencesSource } from "../preferences/source";
import type { SignedIn } from "../properties";
import type { VisitView } from "../../administration/folders/visit.svelte";

/** What a screen is drawn from. */
export interface ScreenContext {
  /** What stays the same while the page is open. */
  readonly signedIn: SignedIn;
  /** The ports of the screens, once the person and what they may do are read. */
  readonly ports: AdministrationPorts | undefined;
  /** The person's favorites and pinned items now. */
  readonly lists: PersonLists;
  /** The person's formats (`es-ES`, `en-US`, ...). */
  readonly formats: string;
  /** The name of the installation, if it has one. */
  readonly installation: string | undefined;
  /** The search text of the address; none on another screen than Search. */
  readonly text: string;
  /** The folder the address read, if any. */
  readonly folder: FolderDocument | undefined;
  /** The entry whose place the address read, if any. */
  readonly entry: EntryDocument | undefined;
  /** The ports and the open area of Administration; none on another screen. */
  readonly administration: { readonly ports: AdministrationPorts; readonly area: Area } | undefined;
  /** What the view of folders keeps for the visit. */
  readonly visit: VisitView;
  /** What Preferences is drawn from, once the person's record can be read. */
  readonly preferences: PreferencesSource | undefined;
}

/** The properties of every screen. */
export interface ScreenProperties {
  /** What it is drawn from. */
  context: ScreenContext;
}
