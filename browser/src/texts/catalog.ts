/**
 * The text catalog (ENG-3.17, DSG-9.1): one catalog per interface language, `es` and `en`, with
 * the same keys. Every text a person reads is one of its keys, and one state has one key
 * (ERR-5.7). The keys of 0.2.0 are those of NAV-1.6 and the two keys of each code of ERR-5.10;
 * 0.3.0 adds the texts the base components draw themselves (DSG-10.3) and those of its screens:
 * the addresses, the bars and Home (NAV-16, NAV-17), Folders and the Trash bin (NAV-18 to
 * NAV-20), Administration and one's own activity (NAV-15), and the reload offer (ADM-11.2);
 * 0.4.0 adds those of the finished screens (NAV-21), of an identifier for machines (DSG-11.6), of
 * several issuers and of a read-only server (REL-6.5); 0.5.0 adds those of the first figures
 * (NAV-22.1), one file for each area.
 */
import { ENGLISH_ADMINISTRATION } from "./catalog/english/administration";
import { ENGLISH_COMPONENTS } from "./catalog/english/components";
import { ENGLISH_DELIVERY } from "./catalog/english/delivery";
import { ENGLISH_ERRORS_ACT_TO_CON } from "./catalog/english/errors-act-to-con";
import { ENGLISH_ERRORS_DSG_TO_LIB } from "./catalog/english/errors-dsg-to-lib";
import { ENGLISH_ERRORS_LINK_TO_VIEW } from "./catalog/english/errors-link-to-view";
import { ENGLISH_FINISH } from "./catalog/english/finish";
import { ENGLISH_FOLDERS } from "./catalog/english/folders";
import { ENGLISH_LIBRARY } from "./catalog/english/library";
import { ENGLISH_RELOAD } from "./catalog/english/reload";
import { ENGLISH_SCREENS } from "./catalog/english/screens";
import { ENGLISH_KPI } from "./catalog/english/kpi";
import { ENGLISH_PANEL } from "./catalog/english/panel";
import { ENGLISH_DASHBOARD } from "./catalog/english/dashboard";
import { ENGLISH_RECEIPT } from "./catalog/english/receipt";
import { ENGLISH_PUBLISHING } from "./catalog/english/publishing";
import { ENGLISH_TREES } from "./catalog/english/trees";
import { SPANISH_ADMINISTRATION } from "./catalog/spanish/administration";
import { SPANISH_COMPONENTS } from "./catalog/spanish/components";
import { SPANISH_DELIVERY } from "./catalog/spanish/delivery";
import { SPANISH_ERRORS_ACT_TO_CON } from "./catalog/spanish/errors-act-to-con";
import { SPANISH_ERRORS_DSG_TO_LIB } from "./catalog/spanish/errors-dsg-to-lib";
import { SPANISH_ERRORS_LINK_TO_VIEW } from "./catalog/spanish/errors-link-to-view";
import { SPANISH_FINISH } from "./catalog/spanish/finish";
import { SPANISH_FOLDERS } from "./catalog/spanish/folders";
import { SPANISH_LIBRARY } from "./catalog/spanish/library";
import { SPANISH_RELOAD } from "./catalog/spanish/reload";
import { SPANISH_SCREENS } from "./catalog/spanish/screens";
import { SPANISH_KPI } from "./catalog/spanish/kpi";
import { SPANISH_PANEL } from "./catalog/spanish/panel";
import { SPANISH_DASHBOARD } from "./catalog/spanish/dashboard";
import { SPANISH_RECEIPT } from "./catalog/spanish/receipt";
import { SPANISH_PUBLISHING } from "./catalog/spanish/publishing";
import { SPANISH_TREES } from "./catalog/spanish/trees";
import { type FormatOutcome, type MessageArguments, formatMessage, pluralRuleOf } from "./format";
import { parseMessage } from "./message";

/** An interface language (DSG-9.1). */
export type Language = "es" | "en";

/** The interface languages. */
export const LANGUAGES: readonly Language[] = ["es", "en"];

const ENGLISH = {
  ...ENGLISH_SCREENS,
  ...ENGLISH_COMPONENTS,
  ...ENGLISH_LIBRARY,
  ...ENGLISH_FOLDERS,
  ...ENGLISH_ADMINISTRATION,
  ...ENGLISH_RELOAD,
  ...ENGLISH_FINISH,
  ...ENGLISH_DELIVERY,
  ...ENGLISH_KPI,
  ...ENGLISH_PANEL,
  ...ENGLISH_DASHBOARD,
  ...ENGLISH_RECEIPT,
  ...ENGLISH_PUBLISHING,
  ...ENGLISH_TREES,
  ...ENGLISH_ERRORS_ACT_TO_CON,
  ...ENGLISH_ERRORS_DSG_TO_LIB,
  ...ENGLISH_ERRORS_LINK_TO_VIEW,
} as const;

/** A key of the text catalog. */
export type TextKey = keyof typeof ENGLISH;

/** The texts of one catalog, by key, in the subset of ICU MessageFormat of ENG-3.17. */
export type Texts = Readonly<Record<TextKey, string>>;

const SPANISH: Texts = {
  ...SPANISH_SCREENS,
  ...SPANISH_COMPONENTS,
  ...SPANISH_LIBRARY,
  ...SPANISH_FOLDERS,
  ...SPANISH_ADMINISTRATION,
  ...SPANISH_RELOAD,
  ...SPANISH_FINISH,
  ...SPANISH_DELIVERY,
  ...SPANISH_KPI,
  ...SPANISH_PANEL,
  ...SPANISH_DASHBOARD,
  ...SPANISH_RECEIPT,
  ...SPANISH_PUBLISHING,
  ...SPANISH_TREES,
  ...SPANISH_ERRORS_ACT_TO_CON,
  ...SPANISH_ERRORS_DSG_TO_LIB,
  ...SPANISH_ERRORS_LINK_TO_VIEW,
};

/** A catalog: its texts, and the language whose plural rules choose their cases. */
export interface Catalog {
  /** The language of the plural rules. */
  readonly pluralLanguage: Language;
  /** The texts, by key. */
  readonly texts: Texts;
}

/** The catalog of `language`. */
export function catalogOf(language: Language): Catalog {
  return { pluralLanguage: language, texts: language === "es" ? SPANISH : ENGLISH };
}

/** The keys of the catalog, in the order of the English catalog. */
export function textKeys(): readonly TextKey[] {
  return Object.keys(ENGLISH).filter(isTextKey);
}

/** Whether `key` is a key of the catalog. */
export function isTextKey(key: string): key is TextKey {
  return Object.hasOwn(ENGLISH, key);
}

/** The outcome of formatting a text: a message not of the subset fails before its arguments. */
export type TextOutcome =
  | FormatOutcome
  | { readonly ok: false; readonly problem: "invalid_message"; readonly key: TextKey };

/** The text of `key` in `catalog`, formatted with `arguments_`. */
export function formatText(
  catalog: Catalog,
  key: TextKey,
  arguments_: MessageArguments = {},
): TextOutcome {
  const parsed = parseMessage(catalog.texts[key]);
  if (!parsed.ok) {
    return { ok: false, problem: "invalid_message", key };
  }
  return formatMessage(parsed.message, arguments_, pluralRuleOf(catalog.pluralLanguage));
}

/** The two keys of a code of the registry (ERR-5.10). */
export interface ErrorTextKeys {
  /** `error.<code>.title`: the title. */
  readonly title: TextKey;
  /** `error.<code>.action`: the one sentence of what to do. */
  readonly action: TextKey;
}

const CODE_PREFIX = "CYX_";

/**
 * The keys of `code`, where `<code>` is the code in lower case without its prefix
 * (`error.sign_failed.title`); none for a text that is not a code with texts, such as a finding
 * of the check, whose texts come with the editor.
 */
export function errorTextKeys(code: string): ErrorTextKeys | undefined {
  if (!code.startsWith(CODE_PREFIX)) {
    return undefined;
  }
  const name = code.slice(CODE_PREFIX.length).toLowerCase();
  const title = `error.${name}.title`;
  const action = `error.${name}.action`;
  if (!isTextKey(title) || !isTextKey(action)) {
    return undefined;
  }
  return { title, action };
}
