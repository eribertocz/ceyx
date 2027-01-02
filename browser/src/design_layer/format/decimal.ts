/**
 * Exact decimals as texts (ENG-4.4, CON-1.27): what a figure is read, compared and rounded with,
 * never in binary floating point. A decimal is held as its digits, an integer, and how many of them
 * stand after its mark.
 */

/** An exact decimal: `digits` divided by ten to the power `scale`. */
export interface Decimal {
  /** Its digits with its sign. */
  readonly digits: bigint;
  /** How many of its digits stand after the mark; 0 or more. */
  readonly scale: number;
}

/** The form of a decimal of a contract, or of the shortest text of a number of Accipiter. */
const FORM = /^(?<sign>-?)(?<whole>\d+)(?:\.(?<part>\d+))?(?:e(?<exponent>[+-]?\d+))?$/iu;

/** Ten to the power `exponent`. */
function tenTo(exponent: number): bigint {
  return 10n ** BigInt(exponent);
}

/** The decimal that `text` writes; none when it writes none. */
export function decimalOf(text: string): Decimal | undefined {
  const { sign = "", whole = "", part = "", exponent = "0" } = FORM.exec(text)?.groups ?? {};
  if (whole === "") {
    return undefined;
  }
  const digits = BigInt(`${sign}${whole}${part}`);
  const scale = part.length - Number(exponent);
  return scale < 0 ? { digits: digits * tenTo(-scale), scale: 0 } : { digits, scale };
}

/** The digits of `value` at `scale`, which is not under its own. */
function digitsAt({ digits, scale }: Decimal, wanted: number): bigint {
  return digits * tenTo(wanted - scale);
}

/** Whether `one` is under `other` (-1), equal to it (0) or over it (1). */
export function compareDecimals(one: Decimal, other: Decimal): -1 | 0 | 1 {
  const scale = Math.max(one.scale, other.scale);
  const [first, second] = [digitsAt(one, scale), digitsAt(other, scale)];
  return first < second ? -1 : first > second ? 1 : 0;
}

/** The sign of `value`: -1, 0 or 1. */
export function signOf({ digits }: Decimal): -1 | 0 | 1 {
  return digits < 0n ? -1 : digits > 0n ? 1 : 0;
}

/** `value` without its sign. */
export function absoluteOf({ digits, scale }: Decimal): Decimal {
  return { digits: digits < 0n ? -digits : digits, scale };
}

/** `value` divided by ten to the power `places`, exact. */
export function shifted({ digits, scale }: Decimal, places: number): Decimal {
  return { digits, scale: scale + places };
}

/** `value` with at most `decimals` digits after its mark, a half rounded away from zero. */
export function rounded(value: Decimal, decimals: number): Decimal {
  if (value.scale <= decimals) {
    return value;
  }
  const unit = tenTo(value.scale - decimals);
  const { digits } = absoluteOf(value);
  const up = (digits % unit) * 2n >= unit ? 1n : 0n;
  const kept = digits / unit + up;
  return { digits: value.digits < 0n ? -kept : kept, scale: decimals };
}

/** `value` without the zeros at the end of its part after the mark. */
export function trimmed({ digits, scale }: Decimal): Decimal {
  let [kept, left] = [digits, scale];
  while (left > 0 && kept % 10n === 0n) {
    kept /= 10n;
    left -= 1;
  }
  return { digits: kept, scale: left };
}

/** The text of `value`, as a contract writes a decimal: ASCII, without grouping. */
export function decimalText(value: Decimal): `${number}` {
  const digits = String(absoluteOf(value).digits).padStart(value.scale + 1, "0");
  const whole = digits.slice(0, digits.length - value.scale);
  const part = digits.slice(digits.length - value.scale);
  const sign = value.digits < 0n ? "-" : "";
  return `${sign}${whole}${part === "" ? "" : `.${part}`}` as `${number}`;
}
