/** The pieces of a text that has ranges of dates in it, each of which is never broken in two lines. */

/** A piece of a text, and whether it stays in one line while it fits in it. */
export interface Piece {
  readonly text: string;
  readonly isWhole: boolean;
}

/** `text` in its pieces, in order: each of `ranges` whole, and what is around them. */
export function piecesOf(text: string, ranges: readonly string[]): readonly Piece[] {
  const pieces: Piece[] = [];
  let from = 0;
  for (const range of ranges) {
    const at = text.indexOf(range, from);
    if (at >= 0 && range !== "") {
      pieces.push({ text: text.slice(from, at), isWhole: false }, { text: range, isWhole: true });
      from = at + range.length;
    }
  }
  return [...pieces, { text: text.slice(from), isWhole: false }].filter(
    (piece) => piece.text !== "",
  );
}
