/**
 * The form of an identifier inside a document (CON-1.6).
 */

/** The fewest characters of an identifier. */
const SHORTEST = 2;
/** The most characters of an identifier. */
const LONGEST = 64;
/** The code of the character `a`. */
const LOWER_A = 0x61;
/** The code of the character `z`. */
const LOWER_Z = 0x7a;
/** The code of the character `0`. */
const ZERO = 0x30;
/** The code of the character `9`. */
const NINE = 0x39;
/** The code of the character `_`. */
const UNDERSCORE = 0x5f;

/**
 * An identifier: 2 to 64 characters of `a` to `z`, `0` to `9` and `_`, starting with a letter
 * (CON-1.6).
 */
export class Identifier {
  /** The text of the identifier. */
  readonly text: string;

  private constructor(text: string) {
    this.text = text;
  }

  /** The identifier `text`, or `undefined` when it does not have the form of CON-1.6. */
  static parse(text: string): Identifier | undefined {
    return hasIdentifierForm(text) ? new Identifier(text) : undefined;
  }
}

/** The identifier `text`, or `undefined` when it does not have the form of CON-1.6. */
export function parseIdentifier(text: string): Identifier | undefined {
  return Identifier.parse(text);
}

/** Whether `text` is 2 to 64 ASCII characters of `a`-`z`, `0`-`9` and `_`, starting with a letter. */
function hasIdentifierForm(text: string): boolean {
  if (text.length < SHORTEST || text.length > LONGEST || !isLowercase(text.charCodeAt(0))) {
    return false;
  }
  for (let index = 1; index < text.length; index += 1) {
    const code = text.charCodeAt(index);
    if (!isLowercase(code) && !(code >= ZERO && code <= NINE) && code !== UNDERSCORE) {
      return false;
    }
  }
  return true;
}

/** Whether `code` is the code of a letter `a` to `z`. */
function isLowercase(code: number): boolean {
  return code >= LOWER_A && code <= LOWER_Z;
}
