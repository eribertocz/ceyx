/**
 * The language and the `formats` locale of a person at first sign-in (DSG-9.2, DSG-4.12). The
 * language is the first of the browser's languages that is `es` or `en` (by its primary language
 * subtag), else the installation's default language. The `formats` locale is the first of the
 * browser's languages found in the closed list capabilities publish (CON-12), else the
 * installation's default locale. Language tags are compared without regard to letter case, as
 * BCP 47 compares them; the locale given is the list's own spelling. Afterwards the person
 * changes both in Preferences, and `preferences.language` decides the words while
 * `preferences.formats` decides the marks, the order of dates and where a currency stands.
 */

import type { PersonPreferencesLanguage } from "../../../generated/contracts/person";

/** An interface language (DSG-9.1). */
export type InterfaceLanguage = PersonPreferencesLanguage;

/** The interface languages, in a closed list. */
const INTERFACE_LANGUAGES: readonly InterfaceLanguage[] = ["es", "en"];

/** The primary language subtag of a BCP 47 tag, in lower case. */
function primaryLanguage(tag: string): string {
  return (tag.split("-")[0] ?? "").toLowerCase();
}

/** The interface language at first sign-in, from `browserLanguages` in their order. */
export function initialLanguage(
  browserLanguages: readonly string[],
  installationLanguage: InterfaceLanguage,
): InterfaceLanguage {
  for (const tag of browserLanguages) {
    const language = INTERFACE_LANGUAGES.find((known) => known === primaryLanguage(tag));
    if (language !== undefined) {
      return language;
    }
  }
  return installationLanguage;
}

/** The `formats` locale at first sign-in: the first browser language in `offered`, else the default. */
export function initialFormats(
  browserLanguages: readonly string[],
  offered: readonly string[],
  installationLocale: string,
): string {
  for (const tag of browserLanguages) {
    const locale = offered.find((candidate) => candidate.toLowerCase() === tag.toLowerCase());
    if (locale !== undefined) {
      return locale;
    }
  }
  return installationLocale;
}
