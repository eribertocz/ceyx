/**
 * The text of a search and its address (NAV-17.3, NAV-21.4): what was typed without the spaces at
 * its ends, at most 200 characters long.
 */
import { SEARCH_TEXT_LONGEST, hrefOf } from "../../router";

/** `typed` as a search text: without the spaces at its ends, and none when it is too long. */
export function searchTextOf(typed: string): string | undefined {
  const text = typed.trim();
  return [...text].length > SEARCH_TEXT_LONGEST ? undefined : text;
}

/** The address Enter opens with `typed`, or none when it opens nothing (NAV-17.3). */
export function searchHref(typed: string): string | undefined {
  const text = searchTextOf(typed);
  return text === undefined || text === "" ? undefined : hrefOf({ screen: "search", text });
}
