/**
 * The part of a name that matches a search (NAV-21.4), compared as CNV-4 compares texts: in the
 * compatibility form, without its case and without its marks, but for the letter ñ, which is not
 * an n.
 */

/** A letter with the marks that follow it, or a mark alone. */
const LETTERS = /\P{M}\p{M}*|\p{M}+/gu;

/** The mark that makes an n an ñ. */
const TILDE = "\u0303";

/** `letter` as it is compared. */
function folded(letter: string): string {
  const parts = letter.normalize("NFKC").toLowerCase().normalize("NFD");
  return parts.startsWith(`n${TILDE}`) ? "ñ" : parts.replace(/\p{M}/gu, "");
}

/** The letters of `text`, as they are compared. */
function foldedText(text: string): string {
  return (text.match(LETTERS) ?? []).map(folded).join("");
}

/** The start and the length of the first part of `name` that matches `text`, if any does. */
export function matchIn(
  name: string,
  text: string,
): readonly [start: number, length: number] | undefined {
  const sought = foldedText(text);
  if (sought === "") {
    return undefined;
  }
  /** Where the letter of each character compared starts and ends in `name`. */
  const places: (readonly [start: number, end: number])[] = [];
  let compared = "";
  for (const { 0: letter, index } of name.matchAll(LETTERS)) {
    for (const character of folded(letter).split("")) {
      compared += character;
      places.push([index, index + letter.length]);
    }
  }
  const at = compared.indexOf(sought);
  const first = places[at];
  const last = places[at + sought.length - 1];
  return at < 0 || first === undefined || last === undefined
    ? undefined
    : [first[0], last[1] - first[0]];
}
