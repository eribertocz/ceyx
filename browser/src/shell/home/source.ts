/**
 * What Home of 0.3.0 is drawn from (NAV-17): the calls to the server, the person's favorites
 * (CON-19.5), the search text of the address, the person's formats, the polite live region and
 * the navigation to an address. The menu of an item is a property of Home of its own, which the
 * composition gives from the view of folders, so that Home never imports Administration
 * (NAV-15.10).
 */
import type { Text } from "../../base_components";
import type { Identifier } from "../../contracts";
import type { ServerCalls } from "../../server_client/calls/index";
import type { Words } from "../announce";

/** What Home of 0.3.0 is drawn from. */
export interface HomeSource {
  /** The calls to the server. */
  readonly calls: ServerCalls;
  /** The person's favorites now, in their order. */
  readonly favorites: () => readonly Identifier[];
  /** The search text of the address, when it names a search (NAV-16.1). */
  readonly search: string | undefined;
  /** The person's formats (`es-ES`, `en-US`, ...). */
  readonly formats: string;
  /** Says `said` once in the polite live region (NAV-6.9). */
  readonly say: (said: Text | Words) => void;
  /** Opens the address `href`, as a Link does. */
  readonly open: (href: string) => void;
}
