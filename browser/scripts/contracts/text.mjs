// @ts-check
/**
 * The checks of a schema that read more than one keyword: a property name repeated in the text, and the identifiers of the limits (CON-1.13).
 */

import { Refusal, asList, asObject, child, sortedEntries } from "./json.mjs";

/**
 * @typedef {import("./json.mjs").JsonObject} JsonObject
 */
/**
 * The JSON Pointer of the first property name of `text` repeated in its object, or `undefined`.
 * `text` is valid JSON. `JSON.parse` would silently keep the last value of a repeated name.
 * @param {string} text
 * @returns {string | undefined}
 */
export function repeatedName(text) {
  /** @type {({ kind: "object", names: string[], current: string, awaitingName: boolean } | { kind: "list", index: number })[]} */
  const frames = [];
  let index = 0;
  while (index < text.length) {
    const character = text.charAt(index);
    const frame = frames.at(-1);
    if (character === "{") {
      frames.push({ kind: "object", names: [], current: "", awaitingName: true });
    } else if (character === "[") {
      frames.push({ kind: "list", index: 0 });
    } else if (character === "}" || character === "]") {
      frames.pop();
    } else if (character === "," && frame !== undefined) {
      if (frame.kind === "object") {
        frame.awaitingName = true;
      } else {
        frame.index += 1;
      }
    } else if (character === ":" && frame?.kind === "object") {
      frame.awaitingName = false;
    } else if (character === '"') {
      const end = stringEnd(text, index);
      if (frame?.kind === "object" && frame.awaitingName) {
        /** @type {string} */
        const name = JSON.parse(text.slice(index, end));
        if (frame.names.includes(name)) {
          const outer = frames
            .slice(0, -1)
            .reduce(
              (pointer, open) =>
                child(pointer, open.kind === "object" ? open.current : String(open.index)),
              "",
            );
          return child(outer, name);
        }
        frame.names.push(name);
        frame.current = name;
      }
      index = end;
      continue;
    }
    index += 1;
  }
  return undefined;
}

/**
 * The index just after the closing quote of the string whose opening quote is at `start`.
 * @param {string} text
 * @param {number} start
 */
export function stringEnd(text, start) {
  let escaped = false;
  for (let index = start + 1; index < text.length; index += 1) {
    const character = text.charAt(index);
    if (escaped) {
      escaped = false;
    } else if (character === "\\") {
      escaped = true;
    } else if (character === '"') {
      return index + 1;
    }
  }
  return text.length;
}

/**
 * Checks that every `maxLength` and `maxItems` of `schema`, at `pointer`, inside the field
 * `field`, names its limit with an identifier (CON-1.13); throws the pointer of the first that
 * does not.
 * @param {JsonObject} schema
 * @param {string} field
 * @param {string} pointer
 */
export function limitIdentifiers(schema, field, pointer) {
  /** @type {[string, string][]} */
  const limits = [
    ["maxLength", "_length"],
    ["maxItems", "_items"],
  ];
  for (const [keyword, suffix] of limits) {
    if (keyword in schema && !isIdentifier(`${field}${suffix}`)) {
      throw new Refusal(
        `${pointer}/${keyword}`,
        "the name of the limit of this field is not an identifier (CON-1.6, CON-1.13)",
      );
    }
  }
  for (const [name, property] of sortedEntries(asObject(schema.properties))) {
    limitIdentifiers(asObject(property) ?? {}, name, `${pointer}/properties/${name}`);
  }
  const items = asObject(schema.items);
  if (items !== undefined) {
    limitIdentifiers(items, field, `${pointer}/items`);
  }
  const entries = asObject(schema.additionalProperties);
  if (entries !== undefined) {
    limitIdentifiers(entries, field, `${pointer}/additionalProperties`);
  }
  (asList(schema.oneOf) ?? []).forEach((alternative, index) => {
    limitIdentifiers(asObject(alternative) ?? {}, field, `${pointer}/oneOf/${index}`);
  });
  for (const [name, entry] of sortedEntries(asObject(schema.$defs))) {
    limitIdentifiers(asObject(entry) ?? {}, field, `${pointer}/$defs/${name}`);
  }
}

/**
 * Whether `text` has the form of an identifier (CON-1.6).
 * @param {string} text
 */
export function isIdentifier(text) {
  if (text.length < 2 || text.length > 64 || !/[a-z]/.test(text.charAt(0))) {
    return false;
  }
  return [...text].every((character) => /[a-z0-9_]/.test(character));
}
