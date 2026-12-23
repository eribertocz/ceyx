// @ts-check
/**
 * The schema tables of a schema file: every keyword the check of CON-1.26 accepted, as data the checker of `src/contracts/schema/` applies.
 */

import { asList, asObject, asText, objectsOf, sortedEntries, strings } from "./json.mjs";
import { SOURCE, contractModule, documented } from "./module.mjs";
import { contractUpper, entryStatic, targetOf } from "./names.mjs";
import { FORM_PREFIX, NUMBER_KEYWORDS, PATTERNS, TYPES } from "./subset.mjs";

/**
 * @typedef {import("./json.mjs").Json} Json
 * @typedef {import("./json.mjs").JsonObject} JsonObject
 * @typedef {import("./module.mjs").Module} Module
 * @typedef {import("./types.mjs").TsType} TsType
 * @typedef {import("./types.mjs").Field} Field
 */
/** The schema tables of one schema file, written into its module. */
export class Statics {
  /**
   * @param {Module} module the module written
   * @param {string} own the static of the whole schema, which `#` names
   * @param {string} prefix the start of the statics of its `$defs` entries
   */
  constructor(module, own, prefix) {
    this.module = module;
    this.own = own;
    this.prefix = prefix;
  }

  /**
   * Writes the static `name`, documented by `documentation`, of `schema`; the findings of a wrong
   * `type` or a broken `pattern` are `CYX_CON_ID_INVALID` when `identifier`.
   * @param {string} name
   * @param {string} documentation
   * @param {JsonObject} schema
   * @param {boolean} identifier
   */
  write(name, documentation, schema, identifier) {
    const failure = identifier ? "CYX_CON_ID_INVALID" : "CYX_CON_VALUE_INVALID";
    const type = this.module.use(SOURCE.schema, "Schema", true);
    this.module.push(
      `${documented(documentation)}\nexport const ${name}: ${type} = ${this.literal(schema, failure)};\n`,
    );
  }

  /**
   * A reference to the schema `schema`: a function that gives the static its `$ref` names, or a
   * literal.
   * @param {Json} schema
   */
  reference(schema) {
    const object = asObject(schema) ?? {};
    const target = asText(object.$ref);
    if (target === undefined) {
      return this.literal(object, "CYX_CON_VALUE_INVALID");
    }
    const named = targetOf(target);
    if (named.kind === "form") {
      return `() => ${this.module.use("forms", entryStatic(FORM_PREFIX, named.name))}`;
    }
    if (named.kind === "local") {
      return `() => ${entryStatic(this.prefix, named.name)}`;
    }
    if (named.kind === "itself") {
      return `() => ${this.own}`;
    }
    return `() => ${this.module.use(contractModule(named.name), `${contractUpper(named.name)}_SCHEMA`)}`;
  }

  /**
   * The literal of the schema `object`, whose wrong `type` or broken `pattern` is `failure`.
   * @param {JsonObject} object
   * @param {string} failure
   */
  literal(object, failure) {
    /** @type {string[]} */
    const fields = [];
    const valueType = TYPES.get(asText(object.type) ?? "");
    if (valueType !== undefined) {
      fields.push(`valueType: ${JSON.stringify(valueType)}`);
    }
    fields.push(`failure: ${JSON.stringify(failure)}`);
    const code = asText(object["x-ceyx-code"]);
    if (code !== undefined) {
      fields.push(`code: ${JSON.stringify(code)}`);
    }
    const accepted = closedList(object);
    if (accepted !== undefined) {
      fields.push(`accepted: ${accepted}`);
    }
    for (const [keyword, field] of NUMBER_KEYWORDS) {
      if (typeof object[keyword] === "number") {
        fields.push(`${field}: ${String(object[keyword])}`);
      }
    }
    const pattern = asText(object.pattern);
    if (pattern !== undefined) {
      fields.push(`pattern: ${this.pattern(pattern)}`);
    }
    if ("items" in object) {
      fields.push(`items: ${this.reference(object.items ?? {})}`);
    }
    fields.push(...this.objectFields(object));
    const alternatives = asList(object.oneOf);
    if (alternatives !== undefined) {
      fields.push(`oneOf: [${alternatives.map((item) => this.reference(item)).join(", ")}]`);
    }
    return `{ ${fields.join(", ")} }`;
  }

  /**
   * The function of the table of patterns that matches `pattern`, which the check accepted.
   * @param {string} pattern
   */
  pattern(pattern) {
    return this.module.use(SOURCE.patterns, PATTERNS.get(pattern) ?? "isIdentifier");
  }

  /**
   * The fields of the keywords of an object.
   * @param {JsonObject} object
   * @returns {string[]}
   */
  objectFields(object) {
    const fields = [];
    const properties = asObject(object.properties);
    if (properties !== undefined) {
      const entries = sortedEntries(properties).map(
        ([name, schema]) => `[${JSON.stringify(name)}, ${this.reference(schema)}]`,
      );
      fields.push(`properties: [${entries.join(", ")}]`);
    }
    if (object.additionalProperties === false) {
      fields.push("closed: true");
    } else if (asObject(object.additionalProperties) !== undefined) {
      fields.push(`entries: ${this.reference(object.additionalProperties ?? {})}`);
      if ("propertyNames" in object) {
        fields.push(`names: ${this.reference(object.propertyNames ?? {})}`);
      }
    }
    if ("required" in object) {
      fields.push(`required: ${texts(strings(object.required))}`);
    }
    const dependencies = asObject(object.dependentRequired);
    if (dependencies !== undefined) {
      const entries = sortedEntries(dependencies).map(
        ([name, needed]) => `[${JSON.stringify(name)}, ${texts(strings(needed))}]`,
      );
      fields.push(`dependentRequired: [${entries.join(", ")}]`);
    }
    const conditions = conditionsOf(object).map((condition) => this.condition(condition));
    if (conditions.length > 0) {
      fields.push(`conditions: [${conditions.join(", ")}]`);
    }
    return fields;
  }

  /**
   * The condition of an object holding `if`, with its `then` and `else`.
   * @param {JsonObject} object
   */
  condition(object) {
    const when = asObject(object.if) ?? {};
    const values = sortedEntries(asObject(when.properties)).map(
      ([name, property]) =>
        `[${JSON.stringify(name)}, ${closedList(asObject(property) ?? {}) ?? "{ texts: [] }"}]`,
    );
    const branches = [
      ["then", object.then],
      ["otherwise", object.else],
    ].flatMap(([key, branch]) =>
      branch === undefined ? [] : [`${String(key)}: ${this.branch(asObject(branch) ?? {})}`],
    );
    return `{ ${[`whenPresent: ${texts(strings(when.required))}`, `whenValues: [${values.join(", ")}]`, ...branches].join(", ")} }`;
  }

  /**
   * The `then` or `else` `branch`.
   * @param {JsonObject} branch
   */
  branch(branch) {
    const schema = "$ref" in branch ? [`schema: ${this.reference(branch)}`] : [];
    const patterns = sortedEntries(asObject(branch.properties)).flatMap(([name, property]) => {
      const pattern = asText(asObject(property)?.pattern);
      return pattern === undefined ? [] : [`[${JSON.stringify(name)}, ${this.pattern(pattern)}]`];
    });
    const forbidden = strings(asObject(branch.not)?.required);
    const fields = [
      ...schema,
      `required: ${texts(strings(branch.required))}`,
      `forbidden: ${texts(forbidden)}`,
      `patterns: [${patterns.join(", ")}]`,
    ];
    return `{ ${fields.join(", ")} }`;
  }
}

/**
 * The objects of `object` that hold an `if`: those of its `allOf`, then itself.
 * @param {JsonObject} object
 * @returns {JsonObject[]}
 */
export function conditionsOf(object) {
  const conditions = objectsOf(object.allOf);
  return "if" in object ? [...conditions, object] : conditions;
}

/**
 * The value of `const` or `enum` in a schema table, or `undefined` when there is none.
 * @param {JsonObject} object
 */
export function closedList(object) {
  if (typeof object.const === "boolean") {
    return `{ texts: [], boolean: ${String(object.const)} }`;
  }
  if (typeof object.const === "string") {
    return `{ texts: ${texts([object.const])} }`;
  }
  if ("enum" in object) {
    return `{ texts: ${texts(strings(object.enum))} }`;
  }
  return undefined;
}

/**
 * The TypeScript list of the texts `values`.
 * @param {string[]} values
 */
export function texts(values) {
  return `[${values.map((value) => JSON.stringify(value)).join(", ")}]`;
}
