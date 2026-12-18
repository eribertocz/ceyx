/**
 * The catalog of the Sign-in screen: the one of the language chosen on its switch, so that a
 * choice draws the screen again in that language at once (NAV-13.3). It is kept only while the
 * page is open, and the `lang` of the document follows it (NAV-6.5).
 */
import { catalogOf, type Catalog, type Language, type Texts } from "../../texts";

/** A catalog whose language can change; what reads it is drawn again when it does. */
export class SwitchableCatalog implements Catalog {
  #language: Language = $state("en");

  /** The catalog of `language`. */
  constructor(language: Language) {
    this.#language = language;
  }

  /** The language in use. */
  get language(): Language {
    return this.#language;
  }

  /** The language of the plural rules: the language in use. */
  get pluralLanguage(): Language {
    return this.#language;
  }

  /** The texts of the language in use. */
  get texts(): Texts {
    return catalogOf(this.#language).texts;
  }

  /** Use `language` from now on. */
  choose(language: Language): void {
    this.#language = language;
  }
}
