/**
 * The look of the page before anything is known of the person (DSG-1.6, CON-43.1): the design layer,
 * and the theme the system asks for. The logo that says "wait" needs it before Ceyx answers
 * (IDY-3.3), so it is put then, and again with the brand once the installation is read.
 */
import { designStylesheet, type SystemAppearance } from "../../design_layer";
import type { Language } from "../../texts";
import { appearanceOf, applyAppearance, type DocumentAppearance } from "../preferences/appearance";
import { signInLanguage } from "../signin/language";

/** What the look of the page takes from the browser. */
export interface SystemLook {
  /** What the system asks for as appearance. */
  readonly system: SystemAppearance;
  /** The browser's languages, in its order of preference; none when absent. */
  readonly languages?: readonly string[];
}

/** The look of the page: the design layer and the appearance the system asks for. */
export class PageLook {
  readonly #page: Document;
  readonly #environment: SystemLook;
  readonly #sheet = new CSSStyleSheet();
  #isPut = false;

  /** The look of `page` in `environment`, not yet put on it. */
  constructor(page: Document, environment: SystemLook) {
    this.#page = page;
    this.#environment = environment;
  }

  /** Puts the design layer with the brand `scale`, and the appearance in `language`; returns it. */
  put(language: Language, scale?: readonly string[]): DocumentAppearance {
    this.#sheet.replaceSync(designStylesheet(scale));
    if (!this.#isPut) {
      this.#isPut = true;
      this.#page.adoptedStyleSheets = [...this.#page.adoptedStyleSheets, this.#sheet];
    }
    const appearance = appearanceOf({}, this.#environment.system, language);
    applyAppearance(this.#page.documentElement, appearance);
    return appearance;
  }

  /** The language of the page, which has its look: that of the browser before Ceyx answers. */
  language(): Language {
    const { languages = [] } = this.#environment;
    if (!this.#isPut) {
      return this.put(signInLanguage(languages, "en")).language;
    }
    return signInLanguage([this.#page.documentElement.lang], "en");
  }
}
