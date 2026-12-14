/**
 * Texts (8.6, number 3): the catalog of texts per language and its message format
 * (ENG-3.17), in Spanish and English (DSG-9.1), with one key per state (ERR-5.7), the texts of the
 * codes (ERR-5.10) and of the screens of 0.2.0 (NAV-1.6), and the pseudo-language (TST-2.3).
 */
export {
  type Catalog,
  type ErrorTextKeys,
  type Language,
  type TextKey,
  type TextOutcome,
  type Texts,
  LANGUAGES,
  catalogOf,
  errorTextKeys,
  formatText,
  isTextKey,
  textKeys,
} from "./catalog";
export {
  type CatalogProblem,
  type CatalogProblemKind,
  type CatalogTexts,
  catalogProblems,
  placeholdersOf,
} from "./check";
export {
  type Count,
  type FormatOutcome,
  type FormatProblem,
  type MessageArgument,
  type MessageArguments,
} from "./format";
export {
  type Message,
  type MessagePart,
  type MessageProblem,
  type ParseOutcome,
  type PluralCategory,
  PLURAL_CATEGORIES,
  parseMessage,
} from "./message";
export { pseudoCatalog, pseudoText } from "./pseudo";
