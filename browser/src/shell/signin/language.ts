/**
 * The language of the screens shown without a session (NAV-6.5): the first of the browser's
 * languages that the interface has, else the installation's default (DSG-9.2). The switch of the
 * Sign-in screen changes it while the page is open; it is never stored (NAV-13.3).
 */
import { LANGUAGES, type Language } from "../../texts";

/** The interface language a language tag of the browser names, if the interface has it. */
function interfaceLanguageOf(tag: string): Language | undefined {
  const primary = tag.split("-")[0]?.toLowerCase();
  return LANGUAGES.find((language) => language === primary);
}

/** The language of the Sign-in screen, from the browser's `languages` and the `fallback`. */
export function signInLanguage(languages: readonly string[], fallback: Language): Language {
  for (const tag of languages) {
    const language = interfaceLanguageOf(tag);
    if (language !== undefined) {
      return language;
    }
  }
  return fallback;
}
