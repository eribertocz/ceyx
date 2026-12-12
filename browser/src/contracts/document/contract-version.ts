/**
 * Contract versions: `MAJOR.MINOR.PATCH` (CON-1.1, CON-1.2).
 */

/** The largest part of a version: 2^32 − 1. */
const LARGEST_PART = "4294967295";
/** The code of the character `0`. */
const ZERO = 0x30;
/** The code of the character `9`. */
const NINE = 0x39;

/**
 * A contract version `MAJOR.MINOR.PATCH`: each part `0` or decimal digits without a leading
 * zero, at most 4 294 967 295; no pre-release or build part.
 */
export class ContractVersion {
  /** The text of the version, as it was parsed. */
  readonly text: string;

  private constructor(text: string) {
    this.text = text;
  }

  /** The version written `text`, or `undefined` when it does not have that form. */
  static parse(text: string): ContractVersion | undefined {
    const parts = text.split(".");
    return parts.length === 3 && parts.every(isVersionPart) ? new ContractVersion(text) : undefined;
  }
}

/** The version written `text`, or `undefined` when it does not have that form. */
export function parseContractVersion(text: string): ContractVersion | undefined {
  return ContractVersion.parse(text);
}

/** Whether `part` is `0`, or decimal digits without a leading zero of at most 2^32 − 1. */
function isVersionPart(part: string): boolean {
  if (part.length === 0 || !isDigits(part)) {
    return false;
  }
  const noLeadingZero = part === "0" || part.charCodeAt(0) !== ZERO;
  const fits =
    part.length < LARGEST_PART.length ||
    (part.length === LARGEST_PART.length && part <= LARGEST_PART);
  return noLeadingZero && fits;
}

/** Whether every character of `text` is a decimal digit. */
function isDigits(text: string): boolean {
  for (let index = 0; index < text.length; index += 1) {
    const code = text.charCodeAt(index);
    if (code < ZERO || code > NINE) {
      return false;
    }
  }
  return true;
}
