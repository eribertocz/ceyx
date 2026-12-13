// @ts-check
/**
 * The targets of `$ref`, the names the generated modules give to them and to the types, and the register that refuses two parts of a schema with one name (CON-1.26).
 */

import { Refusal, asList, asObject, asText, compareTexts } from "./json.mjs";
import { CONTRACT_PREFIX, FORM_REFERENCE, LOCAL_REFERENCE, SCHEMA_SUFFIX } from "./subset.mjs";

/**
 * @typedef {import("./json.mjs").Json} Json
 * @typedef {import("./json.mjs").JsonObject} JsonObject
 */
/**
 * What a `$ref` the check accepted names.
 * @param {string} target
 * @returns {{ kind: "form" | "local" | "contract", name: string } | { kind: "itself" }}
 */
export function targetOf(target) {
  if (target.startsWith(FORM_REFERENCE)) {
    return { kind: "form", name: target.slice(FORM_REFERENCE.length) };
  }
  if (target.startsWith(LOCAL_REFERENCE)) {
    return { kind: "local", name: target.slice(LOCAL_REFERENCE.length) };
  }
  if (target === "#") {
    return { kind: "itself" };
  }
  return {
    kind: "contract",
    name: target.endsWith(SCHEMA_SUFFIX) ? target.slice(0, -SCHEMA_SUFFIX.length) : target,
  };
}

/**
 * `name` in upper case, with every character that is not a letter or a digit as `_`.
 * @param {string} name
 */
export function upperName(name) {
  return [...name]
    .map((character) => (/[A-Za-z0-9]/.test(character) ? character.toUpperCase() : "_"))
    .join("");
}

/**
 * The static of the entry `name` of the `$defs` of the schema whose statics start with `prefix`.
 * @param {string} prefix
 * @param {string} name
 */
export function entryStatic(prefix, name) {
  return `${prefix}_${upperName(name)}`;
}

/**
 * The short name of the contract `contract`: `step` for `ceyx.step`.
 * @param {string} contract
 */
export function shortName(contract) {
  return contract.startsWith(CONTRACT_PREFIX) ? contract.slice(CONTRACT_PREFIX.length) : contract;
}

/**
 * The start of the statics of the contract `contract`, such as `STEP` for `ceyx.step`.
 * @param {string} contract
 */
export function contractUpper(contract) {
  return upperName(shortName(contract));
}

/**
 * `text` in PascalCase: each run of letters and digits with its first letter in upper case.
 * @param {string} text
 */
export function pascalCase(text) {
  const name = text
    .split(/[^A-Za-z0-9]/)
    .filter((word) => word !== "")
    .map((word) => word.charAt(0).toUpperCase() + word.slice(1).toLowerCase())
    .join("");
  return name === "" || /[0-9]/.test(name.charAt(0)) ? `Value${name}` : name;
}

/**
 * `name`, in PascalCase, in snake_case.
 * @param {string} name
 */
export function snakeCase(name) {
  let snake = "";
  for (const character of name) {
    if (/[A-Z]/.test(character) && snake !== "") {
      snake += "_";
    }
    snake += character.toLowerCase();
  }
  return snake;
}

/**
 * The entries of the `$defs` of `schema` that `schema` reaches outside its `$defs`, or through
 * entries it reaches, by the start `prefix` of their `$ref`.
 * @param {JsonObject} schema
 * @param {string} prefix
 * @returns {string[]}
 */
export function reachedEntries(schema, prefix) {
  const entries = asObject(schema.$defs) ?? {};
  /** @type {Set<string>} */
  const reached = new Set();
  const { $defs: _definitions, ...outside } = schema;
  /** @type {Json[]} */
  const waiting = [outside];
  for (let next = waiting.pop(); next !== undefined; next = waiting.pop()) {
    for (const name of collectTargets(next, prefix)) {
      const entry = Object.hasOwn(entries, name) ? entries[name] : undefined;
      if (entry !== undefined && !reached.has(name)) {
        reached.add(name);
        waiting.push(entry);
      }
    }
  }
  return [...reached].sort(compareTexts);
}

/**
 * The names of every `$ref` of `schema` that starts with `prefix`, sorted.
 * @param {Json} schema
 * @param {string} prefix
 * @returns {string[]}
 */
export function collectTargets(schema, prefix) {
  /** @type {Set<string>} */
  const found = new Set();
  /** @param {Json} value */
  const walk = (value) => {
    const object = asObject(value);
    if (object !== undefined) {
      const target = asText(object.$ref);
      if (target?.startsWith(prefix)) {
        found.add(target.slice(prefix.length));
      }
      Object.values(object).forEach(walk);
    }
    (asList(value) ?? []).forEach(walk);
  };
  walk(schema);
  return [...found].sort(compareTexts);
}

/**
 * Whether `schema` holds the keyword `keyword` at any depth.
 * @param {Json} schema
 * @param {string} keyword
 * @returns {boolean}
 */
export function holdsKeyword(schema, keyword) {
  const object = asObject(schema);
  if (object !== undefined) {
    return keyword in object || Object.values(object).some((inner) => holdsKeyword(inner, keyword));
  }
  return (asList(schema) ?? []).some((inner) => holdsKeyword(inner, keyword));
}

/**
 * The register of the names the generator gives to the items of one schema, as the Rust build
 * keeps them (CON-1.26): two parts of a schema that would give one name fail the generator, with
 * both JSON Pointers.
 */
export class Names {
  constructor() {
    /** @type {Map<string, string>} */
    this.kept = new Map();
  }

  /**
   * Keeps the items `generated` of the name `name`, given by the part at `pointer`.
   * @param {string} name
   * @param {string} pointer
   * @param {"type" | "functions" | "typeAndFunctions"} generated
   */
  claim(name, pointer, generated) {
    const reader = `read_${snakeCase(name)}`;
    const items = { type: [name], functions: [reader], typeAndFunctions: [name, reader] }[
      generated
    ];
    for (const item of items) {
      const first = this.kept.get(item);
      if (first !== undefined && first !== pointer) {
        throw new Refusal(pointer, `the generated name \`${name}\` is also that of ${first}`);
      }
    }
    for (const item of items) {
      this.kept.set(item, pointer);
    }
  }
}
