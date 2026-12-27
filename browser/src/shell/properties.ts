/**
 * The properties of the root of the Shell (`Root.svelte`), and what the screens of 0.3.0 are drawn
 * with once the person is signed in: the root composes the ports of Folders, the Trash bin,
 * Administration and one's own activity (NAV-15, NAV-18, NAV-20), and the source of Home (NAV-17).
 */
import type { AdministrationPorts, FolderPorts } from "../administration";
import type { FolderNews } from "../administration/folders/news";
import type { Text } from "../base_components";
import type { Identifier } from "../contracts";
import type { Theme } from "../design_layer";
import { hrefOf, placeOfEntry, placeOfFolder, type Shown } from "../router";
import type {
  CapabilitiesDocument,
  InstallationDocument,
  PersonDocument,
  ServerCalls,
} from "../server_client/calls/index";
import type { Catalog } from "../texts";
import type { Announcer, Words } from "./announce";
import type { ListsShown } from "./person_lists.svelte";
import type { PreferencesSource } from "./preferences/source";
import type { ReadOnlyMode } from "./read_only";
import type { ReloadOffer } from "./reload";
import type { Session } from "./session";
import type { SignInValues } from "./signin";

/** What the screens of 0.3.0 use, the same while the page is open. */
export interface SignedIn {
  /** The calls to the server. */
  readonly calls: ServerCalls;
  /** The one polite live region of the screen (NAV-6.9). */
  readonly announcer: Announcer;
  /** The person's favorites and pinned items as the screens show them. */
  readonly lists: ListsShown;
  /** Shows the search of `text` in place of the address shown (NAV-21.4). */
  readonly replaceSearch: (text: string) => void;
  /** Opens the address `href`, as a Link does. */
  readonly open: (href: string) => void;
  /** Reads again what the address shows. */
  readonly again: () => void;
  /** What the event stream says of the folders (CON-14.13). */
  readonly news: FolderNews;
  /** The instant now, from the port of the server client (ENG-4.2). */
  readonly now: () => number;
}

/** What the person's capabilities let them reach (CON-12.2, ADM-3.1). */
export interface Held {
  /** Their actions. */
  readonly may: readonly string[];
  /** The areas of Administration. */
  readonly areas: readonly string[];
}

/** The properties of the root of the Shell. */
export interface RootProperties {
  /** The installation values (CON-43.1). */
  readonly installation: InstallationDocument;
  /** The protocol of the navigation of the document (ADM-8.11). */
  readonly protocol: string;
  /** The theme in use. */
  readonly theme: Theme;
  /** The path of the address. */
  readonly path: string;
  /** The query of the address, with its `?`; none when it has none. */
  readonly query?: string;
  /**
   * What the router read the address shows, once it was read (NAV-16.1); until then, and when
   * absent, the screen is the one the address names.
   */
  readonly shown?: Shown | undefined;
  /** The fragment of the address, with its `#`; none when it has none. */
  readonly fragment?: string;
  /** The catalog of the interface language. */
  readonly catalog: Catalog;
  /** What the screens of 0.3.0 use; without it the frame is that of 0.2.0. */
  readonly signedIn?: SignedIn;
  /** The person's record as last read, once it was. */
  readonly person?: PersonDocument;
  /** What the person's capabilities hold, once they were asked. */
  readonly held?: Held;
  /** What "Sign out" does. */
  readonly onSignOut: () => void;
  /** What the Preferences screen is drawn from, once the person's record can be read. */
  readonly preferences?: PreferencesSource;
  /** The session part whose warning the root draws (SGN-4.7); none is drawn when absent. */
  readonly session?: Session;
  /** The reload offer the root draws when it is shown (ADM-11.2). */
  readonly reload?: ReloadOffer;
  /** Whether the server that answers is read-only, which the frame says (REL-6.3). */
  readonly readOnly?: ReadOnlyMode;
  /**
   * When given, the person is not signed in: the Sign-in screen is drawn in place of the frame,
   * with these values (NAV-1.8, NAV-13).
   */
  readonly signIn?: SignInValues;
}

/** What `capabilities` hold; nothing when they could not be read. */
export function heldOf(capabilities: CapabilitiesDocument | undefined): Held {
  return {
    may: capabilities?.may ?? [],
    areas: capabilities?.administration ?? [],
  };
}

/** What one screen is drawn with, besides what stays the same. */
export interface ScreenValues {
  /** The person. */
  readonly person: PersonDocument;
  /** What their capabilities hold. */
  readonly held: Held;
  /** Told the path of the folder a screen shows, for the top bar (NAV-21.1). */
  readonly showPath: FolderPorts["showPath"];
  /** Their formats (`es-ES`, `en-US`, ...). */
  readonly formats: string;
  /** Whether people sign in with several identity providers (REL-5.8). */
  readonly severalIssuers: boolean;
}

/** The addresses of the places of NAV-16.3. */
const PLACES: FolderPorts["places"] = {
  folder: (folder?: Identifier) =>
    hrefOf(folder === undefined ? { screen: "folders" } : placeOfFolder(folder)),
  entry: (entry) => hrefOf(placeOfEntry(entry) ?? { screen: "folders" }),
  trash: hrefOf({ screen: "trash" }),
};

/** The ports of the screens of Folders and of Administration, for `values`. */
export function screenPorts(signedIn: SignedIn, values: ScreenValues): AdministrationPorts {
  const { announcer } = signedIn;
  return {
    calls: signedIn.calls,
    self: values.person.id,
    lists: () => signedIn.lists.now,
    changePerson: (change) => {
      signedIn.lists.change(change);
    },
    showPath: values.showPath,
    voice: {
      say: (said: Text | Words) => {
        announcer.say(said);
      },
      done: (said: Text) => {
        announcer.notice({ identity: "act", tone: "positive", message: said });
      },
      notice: (notice) => {
        announcer.notice(notice);
      },
      offer: (offer) => {
        announcer.offer(offer);
      },
    },
    places: PLACES,
    open: signedIn.open,
    again: signedIn.again,
    news: signedIn.news,
    may: values.held.may,
    formats: values.formats,
    severalIssuers: values.severalIssuers,
    areas: values.held.areas,
    areaHref: (area) => hrefOf({ screen: "administration", area }),
    now: signedIn.now,
  };
}
