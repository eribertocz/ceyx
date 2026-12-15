/**
 * Where a Link opens (DSG-10.3): an address of the origin of the page in the same tab, and one of
 * another origin in a new tab, with `rel="noopener noreferrer"`. The link item of the Menu opens
 * as a Link does.
 */

/** What the link of an address of another origin carries, so that the new tab cannot reach back. */
export const OTHER_ORIGIN_RELATION = "noopener noreferrer";

/** Where a link opens: in the same tab, or in a new one that has neither opener nor referrer. */
export type LinkOpening =
  { readonly tab: "same" } | { readonly tab: "new"; readonly rel: typeof OTHER_ORIGIN_RELATION };

/**
 * Where the link to `address` opens on a page of the origin `pageOrigin`. A relative address is of
 * that origin. An address that cannot be read as one is treated as of another origin, so that a
 * page never hands its opener to an address it cannot tell.
 */
export function linkOpening(address: string, pageOrigin: string): LinkOpening {
  const url = URL.parse(address, pageOrigin);
  if (url !== null && url.origin === pageOrigin) {
    return { tab: "same" };
  }
  return { tab: "new", rel: OTHER_ORIGIN_RELATION };
}
