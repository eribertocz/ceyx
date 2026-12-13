// @ts-check
/**
 * The JSON values of a schema, and why a schema is refused.
 */

/**
 * @typedef {import("./subset.mjs").Known} Known
 * @typedef {import("./subset.mjs").Place} Place
 */

/**
 * @typedef {null | boolean | number | string | Json[] | JsonObject} Json
 * @typedef {{ [name: string]: Json }} JsonObject
 */
/** Why a schema is refused: the JSON Pointer of the keyword and what is refused. */
export class Refusal {
  /**
   * @param {string} pointer
   * @param {string} reason
   */
  constructor(pointer, reason) {
    /** The JSON Pointer of the keyword in the file. */
    this.pointer = pointer;
    /** What is refused. */
    this.reason = reason;
  }
}

/** The line that stops the generator: `<file>: <JSON Pointer>: <reason>`. */
export class Failure {
  /** @param {string} line */
  constructor(line) {
    /** The line written on standard error. */
    this.line = line;
  }
}

/**
 * Runs `step`, turning a refusal into the failure of `file`.
 * @template T
 * @param {string} file
 * @param {() => T} step
 * @returns {T}
 */
export function inFile(file, step) {
  try {
    return step();
  } catch (error) {
    if (error instanceof Refusal) {
      throw new Failure(`${file}: ${error.pointer}: ${error.reason}`);
    }
    throw error;
  }
}

/**
 * The object `value`, when it is one.
 * @param {Json | undefined} value
 * @returns {JsonObject | undefined}
 */
export function asObject(value) {
  return typeof value === "object" && value !== null && !Array.isArray(value) ? value : undefined;
}

/**
 * The list `value`, when it is one.
 * @param {Json | undefined} value
 * @returns {Json[] | undefined}
 */
export function asList(value) {
  return Array.isArray(value) ? value : undefined;
}

/**
 * The objects of the list `value`; none when it is not a list.
 * @param {Json | undefined} value
 * @returns {JsonObject[]}
 */
export function objectsOf(value) {
  return (asList(value) ?? []).flatMap((item) => {
    const object = asObject(item);
    return object === undefined ? [] : [object];
  });
}

/**
 * The text `value`, when it is one.
 * @param {Json | undefined} value
 * @returns {string | undefined}
 */
export function asText(value) {
  return typeof value === "string" ? value : undefined;
}

/**
 * The entries of `object` in byte order of their names, as the Rust build reads them.
 * @param {JsonObject | undefined} object
 * @returns {[string, Json][]}
 */
export function sortedEntries(object) {
  return object === undefined
    ? []
    : Object.entries(object).sort(([left], [right]) => compareTexts(left, right));
}

/**
 * The order of two texts by their code units.
 * @param {string} left
 * @param {string} right
 */
export function compareTexts(left, right) {
  if (left === right) {
    return 0;
  }
  return left < right ? -1 : 1;
}

/**
 * The texts of the list `value`; none when it is not a list.
 * @param {Json | undefined} value
 * @returns {string[]}
 */
export function strings(value) {
  return (asList(value) ?? []).flatMap((item) => (typeof item === "string" ? [item] : []));
}

/**
 * The pointer `pointer` followed by the step `name`, escaped as RFC 6901 says.
 * @param {string} pointer
 * @param {string} name
 */
export function child(pointer, name) {
  return `${pointer}/${name.replaceAll("~", "~0").replaceAll("/", "~1")}`;
}

/**
 * Whether `value` is an integer from 0.
 * @param {Json | undefined} value
 */
export function isCount(value) {
  return typeof value === "number" && Number.isInteger(value) && value >= 0;
}
