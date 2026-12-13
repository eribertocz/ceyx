/**
 * The checks of catalogs against each other (DSG-9.1, ENG-3.17): every language has exactly the
 * keys of the reference catalog, every text is a message of the subset, and every message has the
 * placeholders of the reference's, with the same kinds.
 */
import { type Message, parseMessage } from "./message";

/** What is wrong with one key of one catalog. */
export type CatalogProblemKind =
  "missing_key" | "unknown_key" | "invalid_message" | "placeholders_differ";

/** One problem of one key of one catalog. */
export interface CatalogProblem {
  /** The name of the catalog. */
  readonly catalog: string;
  /** The key. */
  readonly key: string;
  /** What is wrong. */
  readonly kind: CatalogProblemKind;
}

/** Texts by key, as a catalog under check holds them. */
export type CatalogTexts = Readonly<Record<string, string>>;

/**
 * The problems of `catalogs`, measured against the catalog named `reference`, in the order of
 * the names, then of the keys of the reference, then of the keys only the catalog has.
 */
export function catalogProblems(
  catalogs: Readonly<Record<string, CatalogTexts>>,
  reference: string,
): readonly CatalogProblem[] {
  const referenceTexts = catalogs[reference] ?? {};
  const problems: CatalogProblem[] = [];
  for (const [catalog, texts] of Object.entries(catalogs)) {
    for (const [key, referenceText] of Object.entries(referenceTexts)) {
      const kind = keyProblem(texts, key, referenceText);
      if (kind !== undefined) {
        problems.push({ catalog, key, kind });
      }
    }
    for (const key of Object.keys(texts)) {
      if (!Object.hasOwn(referenceTexts, key)) {
        problems.push({ catalog, key, kind: "unknown_key" });
      }
    }
  }
  return problems;
}

/** The problem of `key` in `texts`, against the reference's text, if any. */
function keyProblem(
  texts: CatalogTexts,
  key: string,
  referenceText: string,
): CatalogProblemKind | undefined {
  const text = Object.hasOwn(texts, key) ? texts[key] : undefined;
  if (text === undefined) {
    return "missing_key";
  }
  const parsed = parseMessage(text);
  if (!parsed.ok) {
    return "invalid_message";
  }
  const referenceParsed = parseMessage(referenceText);
  if (!referenceParsed.ok) {
    return undefined;
  }
  const placeholders = placeholdersOf(parsed.message);
  const referencePlaceholders = placeholdersOf(referenceParsed.message);
  return placeholders.join() === referencePlaceholders.join() ? undefined : "placeholders_differ";
}

/** The placeholders of `message`, each as `<name>:<kind>`, sorted and without repeats. */
export function placeholdersOf(message: Message): readonly string[] {
  const found = new Set<string>();
  collectPlaceholders(message, found);
  return [...found].sort();
}

/** Adds the placeholders of `message` and of its cases to `found`. */
function collectPlaceholders(message: Message, found: Set<string>): void {
  for (const part of message) {
    if (part.kind === "argument") {
      found.add(`${part.name}:argument`);
    } else if (part.kind === "plural" || part.kind === "select") {
      found.add(`${part.name}:${part.kind}`);
      for (const inner of part.cases.values()) {
        collectPlaceholders(inner, found);
      }
    }
  }
}
