/**
 * The texts of the base components (DSG-10.2, ENG-3.17): a component is given keys of the text
 * catalog, never sentences, and draws them in the catalog of the interface language, which the
 * screen above it provides.
 */
import { getContext, setContext } from "svelte";

import { catalogOf, formatText, type Catalog, type MessageArguments, type TextKey } from "../texts";

/** A text of the catalog with the arguments of its message. */
export interface TextWithArguments {
  /** The key of the text. */
  readonly key: TextKey;
  /** The arguments of its message. */
  readonly arguments: MessageArguments;
}

/** A text given to a component: a key of the catalog, alone or with its arguments. */
export type Text = TextKey | TextWithArguments;

const CATALOG = Symbol("catalog");

/** Make `catalog` the catalog of the components drawn inside the calling component. */
export function provideCatalog(catalog: Catalog): void {
  setContext(CATALOG, catalog);
}

/**
 * The catalog of the calling component: the one provided above it, or English, the language of
 * the catalog's keys, when none is.
 */
export function catalogInUse(): Catalog {
  return getContext<Catalog | undefined>(CATALOG) ?? catalogOf("en");
}

/**
 * `text` in `catalog`. A message the catalog check passes always formats (ENG-3.17); one that
 * does not, given the wrong arguments, shows its key, so that the fault is seen and found.
 */
export function textIn(catalog: Catalog, text: Text): string {
  const [key, messageArguments] =
    typeof text === "string" ? [text, {}] : [text.key, text.arguments];
  const outcome = formatText(catalog, key, messageArguments);
  return outcome.ok ? outcome.text : key;
}
