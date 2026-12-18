/**
 * What lets a change of preference redraw the screens without a reload (DSG-9.2, NAV-14.4): a
 * catalog whose language can change, which every component reads its texts from, so that each
 * text is drawn again in the new language in place; and the properties of the root, whose theme
 * the Shell changes in place.
 */
import { catalogOf, type Catalog, type Language, type Texts } from "../../texts";
import type { RootProperties } from "../properties";

/** The catalog of the interface language, which follows a change of language. */
export class LiveCatalog implements Catalog {
  #language: Language = $state("en");

  /** The catalog of `language`. */
  constructor(language: Language) {
    this.#language = language;
  }

  /** The language of the plural rules: the interface language. */
  get pluralLanguage(): Language {
    return this.#language;
  }

  /** The texts of the interface language. */
  get texts(): Texts {
    return catalogOf(this.#language).texts;
  }

  /** Makes `language` the interface language. */
  use(language: Language): void {
    this.#language = language;
  }
}

/** Properties of the root that may change while it is drawn. */
export type LiveRootProperties = { -readonly [Name in keyof RootProperties]: RootProperties[Name] };

/** The properties `initial`, which the root follows when one of them changes. */
export function liveRootProperties(initial: RootProperties): LiveRootProperties {
  const properties: LiveRootProperties = $state({ ...initial });
  return properties;
}
