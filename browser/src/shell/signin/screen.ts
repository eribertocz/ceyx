/**
 * The plain logic of the Sign-in screen (ENG-1.4): the options of its language switch, each
 * written in its own language and marked with its `lang` (NAV-13.3), and what the polite live
 * region announces of the notice (NAV-13.2, NAV-6.9).
 */
import { textIn, type Text } from "../../base_components";
import type { Catalog, Language, TextKey } from "../../texts";
import type { SignInNotice } from "./notice";

/** An option of the language switch. */
interface LanguageOption {
  /** The language it chooses. */
  readonly value: Language;
  /** Its text, the name of the language in that language. */
  readonly text: TextKey;
}

/** The options of the language switch, in the order it shows them. */
export const SWITCH_OPTIONS: readonly [LanguageOption, LanguageOption] = [
  { value: "en", text: "language.en" },
  { value: "es", text: "language.es" },
];

/** The title of each notice, the text the live region announces. */
const TITLES: Readonly<Record<SignInNotice["kind"], TextKey>> = {
  "could-not-sign-in": "error.sign_failed.title",
  "too-many-attempts": "error.sign_too_many_attempts.title",
  "no-role": "error.sign_no_role.title",
};

/** What the live region announces of `notice` in `catalog`: its title, or nothing. */
export function announcementOf(catalog: Catalog, notice: SignInNotice | undefined): string {
  return notice === undefined ? "" : textIn(catalog, TITLES[notice.kind]);
}

/** Marks each option of the language switch inside `place` with the `lang` of its language. */
export function markLanguages(place: HTMLElement): void {
  for (const option of SWITCH_OPTIONS) {
    for (const radio of place.querySelectorAll(`input[type="radio"][value="${option.value}"]`)) {
      radio.closest('[data-part="item"]')?.setAttribute("lang", option.value);
    }
  }
}

/** The text of the wait of "Too many attempts": `seconds` left, as the language writes them. */
export function waitText(catalog: Catalog, seconds: number): Text {
  const shown = new Intl.NumberFormat(catalog.pluralLanguage).format(seconds);
  return { key: "signin.wait", arguments: { seconds: { count: seconds, shown } } };
}
