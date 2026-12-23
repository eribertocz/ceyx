/**
 * The initials of a person (NAV-14.2, NAV-21.11): the first letter of the first and of the last
 * word of their name, in capitals.
 */

/** The first letter of each word, a letter after no other mark. */
const WORD_STARTS = /(?<!\S)\S/gu;

/** The initials of `name`: the first letter of its first and of its last word, in capitals. */
export function initialsOf(name: string): string {
  const letters = name.match(WORD_STARTS) ?? [];
  return [letters[0], letters.length > 1 ? letters.at(-1) : undefined].join("").toLocaleUpperCase();
}
