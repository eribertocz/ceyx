/**
 * What the screens of folders take from the composition: the calls to the server, the person's
 * favorites and pinned items and their change (CON-19.5), the polite live region of the screen
 * (NAV-6.9), the addresses of the places of NAV-16.3 and the navigation to them, the actions of
 * the person's capabilities (CON-12.2), and the person's formats (DSG-4.12). Administration comes
 * before the Router and the Shell (`architecture/order.toml`), so it never reads them itself.
 */
import type { Identifier } from "../../contracts";
import type { PathFolder, Shown, Text } from "../../base_components";
import type {
  EntryDocument,
  PersonChange,
  PersonIdentity,
  ServerCalls,
} from "../../server_client/calls/index";
import type { FolderNews } from "./news";

/** The one action a notice may carry: a Button that acts, or a Link to a place. */
export type NoticeAction =
  | { readonly kind: "button"; readonly text: Text; readonly onPress: () => void }
  | { readonly kind: "link"; readonly text: Text; readonly href: string };

/** A notice of the polite live region, about one thing. */
export interface ScreenNotice {
  /** What the notice is about; a new notice about it replaces the one shown. */
  readonly identity: string;
  /** Its kind. */
  readonly tone: "positive" | "warning" | "negative";
  /** What happened. */
  readonly message: Text;
  /** Its one action, if any. */
  readonly action?: NoticeAction;
}

/** Words already written, such as what "Load more" added (DSG-10.3). */
export interface WrittenWords {
  /** That they are written words, not a text of the catalog. */
  readonly kind: "heading";
  /** The words. */
  readonly heading: string;
}

/** The polite live region of the screen (NAV-6.9). */
export interface ScreenVoice {
  /** Says `said` once. */
  readonly say: (said: Text | WrittenWords) => void;
  /** Says and shows what an act just did, `said` (NAV-21.6). */
  readonly done: (said: Text) => void;
  /** Shows `notice`. */
  readonly notice: (notice: ScreenNotice) => void;
  /** Offers `offer`, or nothing more without one (NAV-21.17). */
  readonly offer: (offer: ScreenOffer | undefined) => void;
}

/** What a screen could show now and does not until the person asks (NAV-21.17). */
export interface ScreenOffer {
  /** What is offered, in one line. */
  readonly message: Text;
  /** The names of what it is about, as people wrote them; none when they are not known. */
  readonly names: readonly string[];
  /** The text of the Button that shows it. */
  readonly act: Text;
  /** Shows it. */
  readonly onTake: () => void;
  /** Closes the offer. */
  readonly onClose: () => void;
}

/** The addresses of the places an item leads to (NAV-16.3), and of the Trash bin. */
export interface Places {
  /** Folders with `folder` open, or at the top of the tree without one. */
  readonly folder: (folder?: Identifier) => string;
  /** The place of `entry`: its folder, with its row first (NAV-16.3). */
  readonly entry: (entry: EntryDocument) => string;
  /** The Trash bin (NAV-20). */
  readonly trash: string;
}

/** The person's lists of favorites and of pinned items, in their order (CON-19.5). */
export interface PersonLists {
  /** The favorites. */
  readonly favorites: readonly Identifier[];
  /** The pinned items, 20 at most. */
  readonly pinned: readonly Identifier[];
}

/** What the screens of folders are drawn with. */
export interface FolderPorts {
  /** The calls to the server. */
  readonly calls: ServerCalls;
  /** The person, by the identity of their identity provider: whose personal folder is theirs. */
  readonly self: PersonIdentity;
  /** The person's favorites and pinned items now. */
  readonly lists: () => PersonLists;
  /** Sends a change of the person's record: a whole list changed (`PATCH /me`, CON-19.5). */
  readonly changePerson: (change: PersonChange) => void;
  /** The polite live region of the screen. */
  readonly voice: ScreenVoice;
  /** The addresses of the places. */
  readonly places: Places;
  /** Opens the address `href`, as a Link does: a step of the history (NAV-16.1). */
  readonly open: (href: string) => void;
  /** Reads again what the address shows. */
  readonly again: () => void;
  /** What the event stream says of the folders (CON-14.13). */
  readonly news: Pick<FolderNews, "hear">;
  /** Told the path of the open folder, the folder itself last, for the top bar (NAV-21.1). */
  readonly showPath: (path: readonly PathFolder<Shown>[]) => void;
  /** The actions of the person's capabilities (CON-12.2). */
  readonly may: readonly string[];
  /** The person's formats (`es-ES`, `en-US`, ...), in which dates and counts are written. */
  readonly formats: string;
  /** Whether people sign in with several identity providers, so that whose a person is, is said (REL-6.2). */
  readonly severalIssuers: boolean;
}
