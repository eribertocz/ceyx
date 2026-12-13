/**
 * Parsing a document into the raw tree, iteratively, left to right: it keeps the order of
 * properties and lists, refuses repeated property names and stops at the depth limit
 * (CON-1.2, CON-1.12, CON-1.13).
 */

import { JsonPointer } from "./pointer";
import type { Raw, RawProperty } from "./raw";
import { type Cursor, scanNumber, scanString, scanWord, skipWhitespace } from "./scan";

/** Why the bytes did not give a raw tree, or the raw tree they gave. */
export type ParseOutcome =
  | { readonly kind: "parsed"; readonly raw: Raw }
  | { readonly kind: "not_json" }
  | { readonly kind: "too_deep"; readonly place: JsonPointer };

/** An open list, and the items read so far. */
interface ListFrame {
  readonly kind: "list";
  readonly place: JsonPointer;
  readonly rank: number;
  readonly items: Raw[];
}

/** An open object, the properties read so far, and the name whose value is being read. */
interface ObjectFrame {
  readonly kind: "object";
  readonly place: JsonPointer;
  readonly rank: number;
  readonly properties: RawProperty[];
  readonly names: Set<string>;
  name: string;
}

/** What the parser does next. */
type Next =
  | { readonly kind: "expect"; readonly place: JsonPointer }
  | { readonly kind: "value"; readonly raw: Raw }
  | ParseOutcome;

/** The outcome that the text is not JSON. */
const NOT_JSON: ParseOutcome = { kind: "not_json" };

/**
 * Reads `bytes` as one JSON value whose objects and lists are at most `deepest` deep: the raw
 * tree; `not_json` for bytes that are not UTF-8 or not one JSON value, or for a repeated
 * property name; `too_deep` at the first object or list, in document order, over the depth.
 */
export function parseDocument(bytes: Uint8Array, deepest: number): ParseOutcome {
  const text = decodeUtf8(bytes);
  return text === undefined ? NOT_JSON : new Parser(text, deepest).parse();
}

/** The text of the UTF-8 `bytes`, a leading byte order mark kept, or `undefined`. */
function decodeUtf8(bytes: Uint8Array): string | undefined {
  try {
    return new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(bytes);
  } catch {
    return undefined;
  }
}

/** A parser of one text, with an explicit stack of the open lists and objects. */
class Parser {
  /** The text and the position in it. */
  readonly #cursor: Cursor;
  /** The deepest object or list accepted. */
  readonly #deepest: number;
  /** The open lists and objects, the outermost first. */
  readonly #stack: (ListFrame | ObjectFrame)[] = [];
  /** The rank of the next value. */
  #nextRank = 0;

  constructor(text: string, deepest: number) {
    this.#cursor = { text, index: 0 };
    this.#deepest = deepest;
  }

  /** Reads the whole text. */
  parse(): ParseOutcome {
    let next: Next = { kind: "expect", place: JsonPointer.root() };
    for (;;) {
      if (next.kind === "expect") {
        next = this.#readValue(next.place);
      } else if (next.kind === "value") {
        next = this.#afterValue(next.raw);
      } else {
        return next;
      }
    }
  }

  /** Reads the value that starts at the cursor, at `place`. */
  #readValue(place: JsonPointer): Next {
    const cursor = this.#cursor;
    skipWhitespace(cursor);
    const character = cursor.text[cursor.index];
    if (character === "{" || character === "[") {
      return this.#open(place, character);
    }
    if (character === '"') {
      const value = scanString(cursor);
      return value === undefined ? NOT_JSON : this.#scalar({ kind: "text", value });
    }
    if (character === "-" || (character !== undefined && character >= "0" && character <= "9")) {
      const number = scanNumber(cursor);
      return number === undefined
        ? NOT_JSON
        : this.#scalar({ kind: "number", integer: number.integer, binary: number.binary });
    }
    if (scanWord(cursor, "true")) {
      return this.#scalar({ kind: "boolean", value: true });
    }
    if (scanWord(cursor, "false")) {
      return this.#scalar({ kind: "boolean", value: false });
    }
    return scanWord(cursor, "null") ? this.#scalar({ kind: "null" }) : NOT_JSON;
  }

  /** The scalar `value`, with its rank. */
  #scalar(
    value:
      | { readonly kind: "null" }
      | { readonly kind: "boolean"; readonly value: boolean }
      | { readonly kind: "number"; readonly integer: number | undefined; readonly binary: number }
      | { readonly kind: "text"; readonly value: string },
  ): Next {
    const rank = this.#takeRank();
    return { kind: "value", raw: { ...value, rank, last: rank } };
  }

  /** Opens the object or list whose bracket `bracket` is at the cursor, at `place`. */
  #open(place: JsonPointer, bracket: "{" | "["): Next {
    if (this.#stack.length + 1 > this.#deepest) {
      return { kind: "too_deep", place };
    }
    const rank = this.#takeRank();
    const cursor = this.#cursor;
    cursor.index += 1;
    skipWhitespace(cursor);
    const frame: ListFrame | ObjectFrame =
      bracket === "["
        ? { kind: "list", place, rank, items: [] }
        : { kind: "object", place, rank, properties: [], names: new Set(), name: "" };
    if (cursor.text[cursor.index] === (bracket === "[" ? "]" : "}")) {
      cursor.index += 1;
      return { kind: "value", raw: this.#close(frame) };
    }
    this.#stack.push(frame);
    return frame.kind === "list"
      ? { kind: "expect", place: place.index(0) }
      : this.#readName(frame);
  }

  /** Reads a property name and its `:`, and expects its value. */
  #readName(frame: ObjectFrame): Next {
    const cursor = this.#cursor;
    skipWhitespace(cursor);
    const name = cursor.text[cursor.index] === '"' ? scanString(cursor) : undefined;
    if (name === undefined || frame.names.has(name)) {
      return NOT_JSON;
    }
    frame.names.add(name);
    frame.name = name;
    skipWhitespace(cursor);
    if (cursor.text[cursor.index] !== ":") {
      return NOT_JSON;
    }
    cursor.index += 1;
    return { kind: "expect", place: frame.place.property(name) };
  }

  /** Places `raw` in the innermost open list or object, and reads what follows it. */
  #afterValue(raw: Raw): Next {
    const cursor = this.#cursor;
    skipWhitespace(cursor);
    const frame = this.#stack.at(-1);
    if (frame === undefined) {
      return cursor.index === cursor.text.length ? { kind: "parsed", raw } : NOT_JSON;
    }
    if (frame.kind === "list") {
      frame.items.push(raw);
    } else {
      frame.properties.push({ name: frame.name, raw });
    }
    const character = cursor.text[cursor.index];
    cursor.index += 1;
    if (character === ",") {
      return frame.kind === "list"
        ? { kind: "expect", place: frame.place.index(frame.items.length) }
        : this.#readName(frame);
    }
    if (character === (frame.kind === "list" ? "]" : "}")) {
      this.#stack.pop();
      return { kind: "value", raw: this.#close(frame) };
    }
    return NOT_JSON;
  }

  /** The raw value of the closed `frame`. */
  #close(frame: ListFrame | ObjectFrame): Raw {
    const last = this.#nextRank - 1;
    return frame.kind === "list"
      ? { kind: "list", items: frame.items, rank: frame.rank, last }
      : { kind: "object", properties: frame.properties, rank: frame.rank, last };
  }

  /** The rank of the value that starts now. */
  #takeRank(): number {
    const rank = this.#nextRank;
    this.#nextRank += 1;
    return rank;
  }
}
