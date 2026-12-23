/**
 * What Home and Search are drawn from (NAV-17, NAV-21.3, NAV-21.4): the calls to the server, the
 * person's favorites (CON-19.5), the name of the installation, the person's formats, the polite
 * live region and the navigation to an address. The menu and the star of an item are properties of
 * Home of its own, which the composition gives from the view of folders, so that Home never
 * imports Administration (NAV-15.10).
 */
import type { Text } from "../../base_components";
import type { Identifier } from "../../contracts";
import type { ServerCalls } from "../../server_client/calls/index";
import type { Words } from "../announce";

/** What Home and Search are drawn from. */
export interface HomeSource {
  /** The calls to the server. */
  readonly calls: ServerCalls;
  /** The person's favorites now, in their order. */
  readonly favorites: () => readonly Identifier[];
  /** The name of the installation, if it has one. */
  readonly installation: string | undefined;
  /** The person's formats (`es-ES`, `en-US`, ...). */
  readonly formats: string;
  /** Says `said` once in the polite live region (NAV-6.9). */
  readonly say: (said: Text | Words) => void;
  /** Opens the address `href`, as a Link does. */
  readonly open: (href: string) => void;
  /** Shows the search of `text` in place of the address shown, adding no step (NAV-21.4). */
  readonly replace: (text: string) => void;
}

/** What the composition gives Home and Search. */
interface Given {
  readonly signedIn: {
    readonly calls: ServerCalls;
    readonly announcer: { readonly say: HomeSource["say"] };
    readonly open: (href: string) => void;
    readonly replaceSearch: (text: string) => void;
    readonly lists: { readonly now: { readonly favorites: readonly Identifier[] } };
  };
  readonly installation: string | undefined;
  readonly formats: string;
}

/** The source of Home and Search of `given`, whose lists it reads whenever they are asked for. */
export function homeSource(given: Given): HomeSource {
  const { signedIn, installation, formats } = given;
  return {
    calls: signedIn.calls,
    favorites: () => signedIn.lists.now.favorites,
    installation,
    formats,
    say: (said) => {
      signedIn.announcer.say(said);
    },
    open: signedIn.open,
    replace: signedIn.replaceSearch,
  };
}
