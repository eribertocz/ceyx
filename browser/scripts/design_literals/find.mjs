// @ts-check
/**
 * Finds the literal design values of a component (DSG-1.3, ENG-3.15): a color, a size, a
 * duration or a typeface written in a style instead of a design token (`var(--…)`). It reads
 * what Svelte and CSS give a style: the `<style>` blocks and the `style` attributes and
 * directives of a `.svelte` file, and the whole of a `.css` file. Comments are not read.
 *
 * What counts as a literal: a hexadecimal color (`#1463c9`); a color function (`rgb(`,
 * `oklch(`…); a number with a unit of length or time (`12px`, `1.5rem`, `200ms`); and a
 * `font-family` whose value is not a token. A bare `0` is not a value of the design system.
 */

/** @typedef {{ line: number, literal: string }} Literal */

/** The patterns of a literal value inside a style. */
const LITERAL_PATTERNS = [
  /#[0-9a-fA-F]{3,8}\b/g,
  /\b(?:rgba?|hsla?|hwb|lab|lch|oklab|oklch|color)\(/g,
  /(?<![\w-])\d*\.?\d+(?:px|rem|em|pt|vh|vw|ms|s)\b/g,
  /font-family\s*:\s*(?!\s*var\()[^;"}]+/g,
];

/** The parts of a `.svelte` file that hold styles. */
const SVELTE_STYLE_PATTERNS = [
  /<style[^>]*>([\s\S]*?)<\/style>/g,
  /\bstyle(?::[\w-]+)?\s*=\s*"([^"]*)"/g,
  /\bstyle(?::[\w-]+)?\s*=\s*'([^']*)'/g,
];

/**
 * `text` with its comments replaced by spaces, so that offsets and lines stay.
 *
 * @param {string} text
 * @returns {string}
 */
function withoutComments(text) {
  return text.replace(/\/\*[\s\S]*?\*\/|<!--[\s\S]*?-->/g, (/** @type {string} */ comment) =>
    comment.replace(/[^\n]/g, " "),
  );
}

/**
 * The parts of `text` that are styles, each as its offset and its text.
 *
 * @param {string} text
 * @param {string} fileName
 * @returns {{ offset: number, style: string }[]}
 */
function stylesOf(text, fileName) {
  if (fileName.endsWith(".css")) {
    return [{ offset: 0, style: text }];
  }
  const styles = [];
  for (const pattern of SVELTE_STYLE_PATTERNS) {
    for (const match of text.matchAll(pattern)) {
      const style = match[1] ?? "";
      styles.push({ offset: (match.index ?? 0) + match[0].indexOf(style), style });
    }
  }
  return styles;
}

/**
 * The literal design values of the file `fileName` (`.svelte` or `.css`) whose text is `text`,
 * in order of place, each with its line (from 1).
 *
 * @param {string} fileName
 * @param {string} text
 * @returns {Literal[]}
 */
export function literalsIn(fileName, text) {
  const readable = withoutComments(text);
  /** @type {{ offset: number, literal: string }[]} */
  const found = [];
  for (const { offset, style } of stylesOf(readable, fileName)) {
    for (const pattern of LITERAL_PATTERNS) {
      for (const match of style.matchAll(pattern)) {
        found.push({ offset: offset + (match.index ?? 0), literal: match[0].trim() });
      }
    }
  }
  found.sort((first, second) => first.offset - second.offset);
  return found.map(({ offset, literal }) => ({
    line: readable.slice(0, offset).split("\n").length,
    literal,
  }));
}

/**
 * Whether the file `fileName` is one whose styles are read.
 *
 * @param {string} fileName
 * @returns {boolean}
 */
export function holdsStyles(fileName) {
  return fileName.endsWith(".svelte") || fileName.endsWith(".css");
}
