/**
 * The scalars of JSON text (RFC 8259): whitespace, strings, numbers and literals, read from a
 * cursor that moves forward only.
 */

/** The text being read and the index of the next character. */
export interface Cursor {
  /** The whole text. */
  readonly text: string;
  /** The index of the next code unit to read. */
  index: number;
}

/**
 * A number as written: the safe integer it is, or `undefined` when it is not one (CON-1.9), and
 * the binary64 value nearest to its characters (CON-1.27).
 */
export interface ScannedNumber {
  /** The safe integer, or `undefined` for a fraction, an exponent, `-0` or a value out of range. */
  readonly integer: number | undefined;
  /**
   * The IEEE 754 binary64 value nearest to the characters, correctly rounded as `Number` of a
   * decimal text is in ECMAScript; infinite when the number is beyond the largest one.
   */
  readonly binary: number;
}

/** The digits of the largest safe integer, 2^53 − 1. */
const LARGEST_SAFE_DIGITS = "9007199254740991";
/** The code of `"`. */
const QUOTE = 0x22;
/** The code of `\`. */
const BACKSLASH = 0x5c;
/** The first code that may appear unescaped in a string. */
const FIRST_PLAIN = 0x20;
/** The code of `0`. */
const ZERO = 0x30;
/** The code of `9`. */
const NINE = 0x39;
/** The text each one-character escape stands for. */
const SIMPLE_ESCAPES: Readonly<Record<string, string>> = {
  '"': '"',
  "\\": "\\",
  "/": "/",
  b: "\b",
  f: "\f",
  n: "\n",
  r: "\r",
  t: "\t",
};

/** Moves the cursor past whitespace: space, tab, line feed and carriage return only. */
export function skipWhitespace(cursor: Cursor): void {
  for (;;) {
    const character = cursor.text[cursor.index];
    if (character !== " " && character !== "\t" && character !== "\n" && character !== "\r") {
      return;
    }
    cursor.index += 1;
  }
}

/** The string that starts at the cursor (on its `"`), unescaped, or `undefined` if it is not one. */
export function scanString(cursor: Cursor): string | undefined {
  const text = cursor.text;
  const pieces: string[] = [];
  let index = cursor.index + 1;
  let start = index;
  while (index < text.length) {
    const code = text.charCodeAt(index);
    if (code === QUOTE) {
      pieces.push(text.slice(start, index));
      cursor.index = index + 1;
      return pieces.join("");
    }
    if (code < FIRST_PLAIN) {
      return undefined;
    }
    if (code === BACKSLASH) {
      pieces.push(text.slice(start, index));
      const escape = scanEscape(text, index);
      if (escape === undefined) {
        return undefined;
      }
      pieces.push(escape.value);
      index = escape.next;
      start = index;
    } else {
      index += 1;
    }
  }
  return undefined;
}

/** The text of the escape at `index` (on its `\`) and the index after it, if it is valid. */
function scanEscape(text: string, index: number): { value: string; next: number } | undefined {
  const letter = text[index + 1];
  if (letter === undefined) {
    return undefined;
  }
  if (letter !== "u") {
    const value = SIMPLE_ESCAPES[letter];
    return value === undefined ? undefined : { value, next: index + 2 };
  }
  const unit = hexadecimalUnit(text, index + 2);
  if (unit === undefined || isLowSurrogate(unit)) {
    return undefined;
  }
  if (!isHighSurrogate(unit)) {
    return { value: String.fromCharCode(unit), next: index + 6 };
  }
  const low = text.startsWith("\\u", index + 6) ? hexadecimalUnit(text, index + 8) : undefined;
  if (low === undefined || !isLowSurrogate(low)) {
    return undefined;
  }
  return { value: String.fromCharCode(unit, low), next: index + 12 };
}

/** The code unit written by the 4 hexadecimal digits at `index`, if they are 4 such digits. */
function hexadecimalUnit(text: string, index: number): number | undefined {
  let unit = 0;
  for (let offset = 0; offset < 4; offset += 1) {
    const digit = hexadecimalDigit(text.charCodeAt(index + offset));
    if (digit === undefined) {
      return undefined;
    }
    unit = unit * 16 + digit;
  }
  return unit;
}

/** The value of the hexadecimal digit whose code is `code`, if it is one. */
function hexadecimalDigit(code: number): number | undefined {
  if (code >= ZERO && code <= NINE) {
    return code - ZERO;
  }
  const lower = code | 0x20;
  return lower >= 0x61 && lower <= 0x66 ? lower - 0x61 + 10 : undefined;
}

/** Whether `unit` is a high surrogate. */
function isHighSurrogate(unit: number): boolean {
  return unit >= 0xd800 && unit <= 0xdbff;
}

/** Whether `unit` is a low surrogate. */
function isLowSurrogate(unit: number): boolean {
  return unit >= 0xdc00 && unit <= 0xdfff;
}

/** The number that starts at the cursor, or `undefined` if the grammar of RFC 8259 is broken. */
export function scanNumber(cursor: Cursor): ScannedNumber | undefined {
  const text = cursor.text;
  const start = cursor.index;
  const digitsStart = text[start] === "-" ? start + 1 : start;
  const digitsEnd = text[digitsStart] === "0" ? digitsStart + 1 : skipDigits(text, digitsStart);
  if (digitsEnd < 0) {
    return undefined;
  }
  const fraction = text[digitsEnd] === ".";
  const fractionEnd = fraction ? skipDigits(text, digitsEnd + 1) : digitsEnd;
  if (fractionEnd < 0) {
    return undefined;
  }
  const exponent = text[fractionEnd] === "e" || text[fractionEnd] === "E";
  const signed = text[fractionEnd + 1] === "+" || text[fractionEnd + 1] === "-";
  const end = exponent ? skipDigits(text, fractionEnd + (signed ? 2 : 1)) : fractionEnd;
  if (end < 0) {
    return undefined;
  }
  cursor.index = end;
  const digits = text.slice(digitsStart, digitsEnd);
  const negativeZero = digitsStart > start && digits === "0";
  const integerForm = !fraction && !exponent && !negativeZero && fitsSafe(digits);
  const binary = Number(text.slice(start, end));
  return { integer: integerForm ? binary : undefined, binary };
}

/** The index after the digits at `index`, or −1 when there is no digit there. */
function skipDigits(text: string, index: number): number {
  let end = index;
  while (end < text.length && text.charCodeAt(end) >= ZERO && text.charCodeAt(end) <= NINE) {
    end += 1;
  }
  return end > index ? end : -1;
}

/** Whether the decimal `digits`, without a leading zero, are at most 2^53 − 1. */
function fitsSafe(digits: string): boolean {
  return (
    digits.length < LARGEST_SAFE_DIGITS.length ||
    (digits.length === LARGEST_SAFE_DIGITS.length && digits <= LARGEST_SAFE_DIGITS)
  );
}

/** Whether `word` is at the cursor; when it is, the cursor moves past it. */
export function scanWord(cursor: Cursor, word: string): boolean {
  if (!cursor.text.startsWith(word, cursor.index)) {
    return false;
  }
  cursor.index += word.length;
  return true;
}
