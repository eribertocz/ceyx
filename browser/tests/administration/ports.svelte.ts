/**
 * The ports the tests give the screens of folders (TST-1.5): the invented library, the person's
 * lists kept in memory with every change recorded, the polite live region recorded in English,
 * the places of the router, and every address opened.
 */
import { FolderNews } from "../../src/administration/folders/news";
import type { Text } from "../../src/base_components";
import { parseIdentifier, type Identifier } from "../../src/contracts";
import type {
  FolderPorts,
  ScreenNotice,
  ScreenOffer,
  WrittenWords,
} from "../../src/administration/folders/ports";
import { hrefOf, placeOfEntry } from "../../src/router";
import { ServerCalls, type PersonChange } from "../../src/server_client/calls/index";
import { catalogOf, formatText } from "../../src/texts";
import { Library, PERSON } from "./library";

/** `text` in English. */
export function english(text: Text): string {
  const [key, values] = typeof text === "string" ? [text, {}] : [text.key, text.arguments];
  const outcome = formatText(catalogOf("en"), key, values);
  return outcome.ok ? outcome.text : key;
}

/** The identifier `text`, which the test writes valid. */
export function id(text: string): Identifier {
  const parsed = parseIdentifier(text);
  if (parsed === undefined) {
    throw new Error(`not an identifier: ${text}`);
  }
  return parsed;
}

/** The ports of a test over `library`, with what the screen said and did. */
export class TestPorts {
  /** What the polite live region said, in English. */
  readonly said: string[] = [];
  /** What the acts did, said and shown (NAV-21.6). */
  readonly done: string[] = [];
  /** The paths of the open folder told, each as its names (NAV-21.1). */
  readonly paths: string[][] = [];
  /** The notices shown. */
  readonly notices: ScreenNotice[] = [];
  /** What the screen offers now (NAV-21.17). */
  offered: ScreenOffer | undefined;
  /** What the event stream says of the folders. */
  readonly news = new FolderNews();
  /** The addresses opened. */
  readonly opened: string[] = [];
  /** The changes of the person's record sent. */
  readonly changes: PersonChange[] = [];
  /** The waits the server client asked. */
  readonly waits: number[] = [];
  /** The person's favorites. */
  favorites: readonly Identifier[] = $state([]);
  /** The person's pinned items. */
  pinned: readonly Identifier[] = $state([]);

  readonly library: Library;
  readonly #may: readonly string[];

  /** The ports over `library`, for a person whose capabilities hold `may`. */
  constructor(
    library: Library,
    may: readonly string[] = ["view", "favorites", "delete", "folders"],
  ) {
    this.library = library;
    this.#may = may;
  }

  /** The ports the screen is drawn with. */
  get ports(): FolderPorts {
    return {
      calls: new ServerCalls(this.library.ports(this.waits)),
      self: PERSON,
      lists: () => ({ favorites: this.favorites, pinned: this.pinned }),
      changePerson: (change) => {
        this.changes.push(change);
        this.favorites = change.favorites ?? this.favorites;
        this.pinned = change.pinned ?? this.pinned;
      },
      voice: {
        say: (said: Text | WrittenWords) => {
          this.said.push(typeof said === "object" && "kind" in said ? said.heading : english(said));
        },
        done: (said) => {
          this.done.push(english(said));
          this.said.push(english(said));
        },
        notice: (notice) => {
          this.notices.push(notice);
        },
        offer: (offer) => {
          this.offered = offer;
        },
      },
      places: {
        folder: (folder) =>
          hrefOf(folder === undefined ? { screen: "folders" } : { screen: "folders", folder }),
        entry: (entry) => {
          const place = placeOfEntry(entry);
          return place === undefined ? "/folders" : hrefOf(place);
        },
        trash: "/trash",
      },
      again: () => {
        this.opened.push("again");
      },
      news: this.news,
      open: (href) => {
        this.opened.push(href);
      },
      may: this.#may,
      showPath: (path) => {
        this.paths.push(
          path.map(({ name }) =>
            typeof name === "object" && "content" in name ? name.content : english(name),
          ),
        );
      },
      severalIssuers: false,
      formats: "en-US",
    };
  }
}
