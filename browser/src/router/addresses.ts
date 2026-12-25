/**
 * The addresses of the screens (NAV-1.7, NAV-16.1): what an address names, and the address of
 * each screen. `<folder>` and `<entry>` are the `id` of the item and `<text>` the search text, each
 * percent-encoded as RFC 3986 says. An address that names no screen names the notice screen "Not
 * found" (NAV-1.3, NAV-1.7).
 */

import { type Identifier, parseIdentifier } from "../contracts";

/** The areas of Administration, each at `/admin/<area>` (NAV-15.3 to NAV-15.8). */
export const ADMINISTRATION_AREAS = ["folders", "people", "library", "activity", "health"] as const;

/** An area of Administration. */
export type AdministrationArea = (typeof ADMINISTRATION_AREAS)[number];

/** The longest search text, in characters (NAV-17.3). */
export const SEARCH_TEXT_LONGEST = 200;

/** What an address names: one screen, with what its address holds. */
export type Address =
  | { readonly screen: "home" }
  | { readonly screen: "search"; readonly text: string }
  | { readonly screen: "preferences" }
  | { readonly screen: "folders"; readonly folder?: Identifier; readonly item?: Identifier }
  | { readonly screen: "trash" }
  | { readonly screen: "administration"; readonly area?: AdministrationArea }
  | { readonly screen: "activity" }
  | { readonly screen: "not-found" };

/** An address that names a screen of its own: every address but that of "Not found". */
export type ScreenAddress = Exclude<Address, { readonly screen: "not-found" }>;

/** The address that names the notice screen "Not found". */
const NOT_FOUND: Address = { screen: "not-found" };

/** The separator of the segments of a path. */
const SEPARATOR = "/";

/** The space a search text neither starts nor ends with (NAV-16.1). */
const SPACE = " ";

/** The parameter of the search text (NAV-17.3, NAV-21.4). */
const SEARCH_PARAMETER = "search";

/** The parameter of the entry whose place Folders shows (NAV-16.3). */
const ITEM_PARAMETER = "item";

/** The parameters of a query, decoded, by name; `undefined` when one is not percent-encoded. */
function parametersOf(query: string): ReadonlyMap<string, string> | undefined {
  const parameters = new Map<string, string>();
  const text = query.startsWith("?") ? query.slice(1) : query;
  for (const pair of text === "" ? [] : text.split("&")) {
    const equals = pair.indexOf("=");
    const name = decoded(equals < 0 ? pair : pair.slice(0, equals));
    const value = decoded(equals < 0 ? "" : pair.slice(equals + 1));
    if (name === undefined || value === undefined) {
      return undefined;
    }
    if (!parameters.has(name)) {
      parameters.set(name, value);
    }
  }
  return parameters;
}

/** `text` with its percent-encoding undone, or `undefined` when it is not valid. */
function decoded(text: string): string | undefined {
  try {
    return decodeURIComponent(text);
  } catch {
    return undefined;
  }
}

/** The search text, none yet or at most 200 characters with no space at either end (NAV-21.4). */
function searchTextOf(value: string | undefined): string | undefined {
  if (value === undefined) {
    return undefined;
  }
  const length = [...value].length;
  const spaced = value.startsWith(SPACE) || value.endsWith(SPACE);
  return !spaced && length <= SEARCH_TEXT_LONGEST ? value : undefined;
}

/** The identifier in `segment`, decoded; `undefined` when it is not one. */
function identifierIn(segment: string): Identifier | undefined {
  const text = decoded(segment);
  return text === undefined ? undefined : parseIdentifier(text);
}

/** The area named `segment`, if it is one. */
function areaIn(segment: string): AdministrationArea | undefined {
  const text = decoded(segment);
  return ADMINISTRATION_AREAS.find((area) => area === text);
}

/** What `/folders/…` names, with `rest` the segments after `folders`. */
function foldersAddress(rest: readonly string[], parameters: ReadonlyMap<string, string>): Address {
  const [segment, ...more] = rest;
  if (segment === undefined) {
    return { screen: "folders" };
  }
  const folder = more.length === 0 ? identifierIn(segment) : undefined;
  if (folder === undefined) {
    return NOT_FOUND;
  }
  const itemText = parameters.get(ITEM_PARAMETER);
  if (itemText === undefined) {
    return { screen: "folders", folder };
  }
  const item = identifierIn(itemText);
  return item === undefined ? NOT_FOUND : { screen: "folders", folder, item };
}

/** What `/admin/…` names, with `rest` the segments after `admin`. */
function administrationAddress(rest: readonly string[]): Address {
  if (rest.length === 0) {
    return { screen: "administration" };
  }
  const area = rest.length === 1 && rest[0] !== undefined ? areaIn(rest[0]) : undefined;
  return area === undefined ? NOT_FOUND : { screen: "administration", area };
}

/** What a path of one segment names, with the parameters of its query. */
function singleAddress(segment: string, parameters: ReadonlyMap<string, string>): Address {
  switch (segment) {
    case "": {
      const text = searchTextOf(parameters.get(SEARCH_PARAMETER));
      return text === undefined ? { screen: "home" } : { screen: "search", text };
    }
    case "preferences":
      return { screen: "preferences" };
    case "trash":
      return { screen: "trash" };
    case "activity":
      return { screen: "activity" };
    default:
      return NOT_FOUND;
  }
}

/**
 * What the address of `path` (from its first `/`) and `query` (with or without its `?`) names
 * (NAV-1.7, NAV-16.1). A parameter a screen does not read is left aside. Search is `/` with the
 * parameter `search`, which holds no text yet or its text (NAV-21.4); one of more than 200
 * characters or with a space at either end names Home (NAV-17.3).
 */
export function addressOf(path: string, query = ""): Address {
  const parameters = parametersOf(query);
  if (parameters === undefined || !path.startsWith(SEPARATOR)) {
    return NOT_FOUND;
  }
  const [first = "", ...rest] = path.slice(1).split(SEPARATOR);
  if (first === "folders") {
    return foldersAddress(rest, parameters);
  }
  if (first === "admin") {
    return administrationAddress(rest);
  }
  return rest.length === 0 ? singleAddress(first, parameters) : NOT_FOUND;
}

/** `text` percent-encoded as RFC 3986 says for a segment of a path or a value of a query. */
function encoded(text: string): string {
  return encodeURIComponent(text);
}

/** The address of `folder`, and of the place of `item` in it when given (NAV-16.1, NAV-16.3). */
function foldersHref(folder: Identifier | undefined, item: Identifier | undefined): string {
  if (folder === undefined) {
    return "/folders";
  }
  const path = `/folders/${encoded(folder.text)}`;
  return item === undefined ? path : `${path}?${ITEM_PARAMETER}=${encoded(item.text)}`;
}

/** The address of `address` (NAV-1.7, NAV-16.1): the path, with its query when it has one. */
export function hrefOf(address: ScreenAddress): string {
  switch (address.screen) {
    case "home":
      return SEPARATOR;
    case "search":
      return `${SEPARATOR}?${SEARCH_PARAMETER}=${encoded(address.text)}`;
    case "preferences":
      return "/preferences";
    case "folders":
      return foldersHref(address.folder, address.item);
    case "trash":
      return "/trash";
    case "administration":
      return address.area === undefined ? "/admin" : `/admin/${address.area}`;
    case "activity":
      return "/activity";
  }
}
