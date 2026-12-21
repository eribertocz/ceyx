/**
 * The size of a file as the File chooser writes it (DSG-10.3, "The texts of the base components
 * of 0.3.0"): in decimal units, `kB`, `MB` or `GB`, the largest that keeps the number at 1 or
 * more, with at most one decimal, in the person's formats.
 */

/** The decimal units of a size, smallest first, with the number of bytes of each. */
const UNITS = [
  { unit: "kilobyte", bytes: 1_000 },
  { unit: "megabyte", bytes: 1_000_000 },
  { unit: "gigabyte", bytes: 1_000_000_000 },
] as const;

/** The unit a size of `bytes` is written in: the largest that keeps the number at 1 or more. */
function unitOf(bytes: number): (typeof UNITS)[number] {
  const fitting = UNITS.filter((unit) => bytes >= unit.bytes);
  return fitting[fitting.length - 1] ?? UNITS[0];
}

/** The size `bytes` written in the formats `locale` (`es-ES`, `en-US`, ...). */
export function sizeText(bytes: number, locale: string): string {
  const { unit, bytes: perUnit } = unitOf(bytes);
  const format = new Intl.NumberFormat(locale, {
    style: "unit",
    unit,
    unitDisplay: "short",
    maximumFractionDigits: 1,
  });
  return format.format(bytes / perUnit);
}
