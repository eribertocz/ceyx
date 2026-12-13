/**
 * The closed subset of ICU MessageFormat 1 the text catalog is written in (ENG-3.17): literal
 * text, plain arguments `{name}`, `{name, plural, …}` with the categories of the plural rules of
 * Unicode and `#` for the count, and `{name, select, …}`. Every `plural` and `select` has the
 * case `other`. Braces are always syntax and an apostrophe is always a literal character: the
 * subset has no quoting, so no text of the catalog needs one.
 */

/** A category of the plural rules of Unicode, as `Intl.PluralRules` selects it. */
export type PluralCategory = "zero" | "one" | "two" | "few" | "many" | "other";

/** The plural categories, in the order of Unicode. */
export const PLURAL_CATEGORIES: readonly PluralCategory[] = [
  "zero",
  "one",
  "two",
  "few",
  "many",
  "other",
];

/** One part of a message. */
export type MessagePart =
  | { readonly kind: "literal"; readonly text: string }
  | { readonly kind: "argument"; readonly name: string }
  | { readonly kind: "count" }
  | {
      readonly kind: "plural";
      readonly name: string;
      readonly cases: ReadonlyMap<PluralCategory, Message>;
    }
  | {
      readonly kind: "select";
      readonly name: string;
      readonly cases: ReadonlyMap<string, Message>;
    };

/** A parsed message: its parts, in order. */
export type Message = readonly MessagePart[];

/** Why a text is not a message of the subset. */
export type MessageProblem =
  | "unexpected_closing_brace"
  | "unclosed_brace"
  | "invalid_argument_name"
  | "unknown_argument_type"
  | "invalid_case_name"
  | "repeated_case"
  | "missing_other_case";

/** The outcome of parsing a text. */
export type ParseOutcome =
  | { readonly ok: true; readonly message: Message }
  | { readonly ok: false; readonly problem: MessageProblem; readonly offset: number };

/** A problem found while parsing, carried to the outermost call. */
class ParseFailure {
  constructor(
    readonly problem: MessageProblem,
    readonly offset: number,
  ) {}
}

/** The cursor of a parse over one text. */
interface Cursor {
  readonly text: string;
  offset: number;
}

const NAME = /^[A-Za-z_][A-Za-z0-9_]*/;

/** Parses `text` as a message of the subset. */
export function parseMessage(text: string): ParseOutcome {
  const cursor: Cursor = { text, offset: 0 };
  try {
    const message = parseParts(cursor, false);
    if (cursor.offset < text.length) {
      return { ok: false, problem: "unexpected_closing_brace", offset: cursor.offset };
    }
    return { ok: true, message };
  } catch (failure) {
    if (failure instanceof ParseFailure) {
      return { ok: false, problem: failure.problem, offset: failure.offset };
    }
    throw failure;
  }
}

/** Parses parts up to the end of the text or a closing brace, which is left unread. */
function parseParts(cursor: Cursor, inPlural: boolean): Message {
  const parts: MessagePart[] = [];
  let literal = "";
  while (cursor.offset < cursor.text.length) {
    const character = cursor.text[cursor.offset];
    if (character === "}") {
      break;
    }
    if (character === "{" || (character === "#" && inPlural)) {
      if (literal !== "") {
        parts.push({ kind: "literal", text: literal });
        literal = "";
      }
      parts.push(character === "#" ? countPart(cursor) : parseArgument(cursor, inPlural));
    } else {
      literal += character;
      cursor.offset += 1;
    }
  }
  if (literal !== "") {
    parts.push({ kind: "literal", text: literal });
  }
  return parts;
}

/** Reads the `#` of a plural case. */
function countPart(cursor: Cursor): MessagePart {
  cursor.offset += 1;
  return { kind: "count" };
}

/** Parses one argument, from its opening brace to its closing brace. */
function parseArgument(cursor: Cursor, inPlural: boolean): MessagePart {
  const start = cursor.offset;
  cursor.offset += 1;
  skipSpaces(cursor);
  const name = readName(cursor, "invalid_argument_name");
  skipSpaces(cursor);
  if (take(cursor, "}")) {
    return { kind: "argument", name };
  }
  expect(cursor, ",", start);
  skipSpaces(cursor);
  const type = readName(cursor, "unknown_argument_type");
  if (type !== "plural" && type !== "select") {
    throw new ParseFailure("unknown_argument_type", cursor.offset - type.length);
  }
  skipSpaces(cursor);
  expect(cursor, ",", start);
  const cases = parseCases(cursor, type === "plural" || inPlural, start);
  if (!cases.has("other")) {
    throw new ParseFailure("missing_other_case", start);
  }
  if (type === "select") {
    return { kind: "select", name, cases };
  }
  return { kind: "plural", name, cases: pluralCases(cases, start) };
}

/** Parses the cases of a `plural` or `select` and its closing brace. */
function parseCases(cursor: Cursor, inPlural: boolean, start: number): Map<string, Message> {
  const cases = new Map<string, Message>();
  for (;;) {
    skipSpaces(cursor);
    if (take(cursor, "}")) {
      return cases;
    }
    const caseStart = cursor.offset;
    const caseName = readName(cursor, "invalid_case_name");
    if (cases.has(caseName)) {
      throw new ParseFailure("repeated_case", caseStart);
    }
    skipSpaces(cursor);
    expect(cursor, "{", start);
    cases.set(caseName, parseParts(cursor, inPlural));
    expect(cursor, "}", start);
  }
}

/** The cases of a `plural`, each named by a plural category. */
function pluralCases(
  cases: ReadonlyMap<string, Message>,
  start: number,
): Map<PluralCategory, Message> {
  const categories = new Map<PluralCategory, Message>();
  for (const [name, message] of cases) {
    const category = PLURAL_CATEGORIES.find((candidate) => candidate === name);
    if (category === undefined) {
      throw new ParseFailure("invalid_case_name", start);
    }
    categories.set(category, message);
  }
  return categories;
}

/** Reads a name, or fails with `problem`. */
function readName(cursor: Cursor, problem: MessageProblem): string {
  const found = NAME.exec(cursor.text.slice(cursor.offset));
  if (found === null) {
    throw new ParseFailure(problem, cursor.offset);
  }
  cursor.offset += found[0].length;
  return found[0];
}

/** Skips the white space at the cursor. */
function skipSpaces(cursor: Cursor): void {
  while (/\s/.test(cursor.text[cursor.offset] ?? "")) {
    cursor.offset += 1;
  }
}

/** Reads `character` when it is at the cursor. */
function take(cursor: Cursor, character: string): boolean {
  if (cursor.text[cursor.offset] === character) {
    cursor.offset += 1;
    return true;
  }
  return false;
}

/** Reads `character`, or fails: an unclosed brace at the end of the text, else a bad name. */
function expect(cursor: Cursor, character: string, start: number): void {
  if (take(cursor, character)) {
    return;
  }
  if (cursor.offset >= cursor.text.length) {
    throw new ParseFailure("unclosed_brace", start);
  }
  throw new ParseFailure(
    character === "{" ? "invalid_case_name" : "invalid_argument_name",
    cursor.offset,
  );
}
