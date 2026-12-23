// @ts-check
/**
 * The places a schema marks as values of Accipiter (CON-1.27).
 */

import { asList, asObject, asText, sortedEntries } from "./json.mjs";
import { SOURCE, documented } from "./module.mjs";
import {
  collectTargets,
  contractUpper,
  entryStatic,
  holdsKeyword,
  reachedEntries,
  targetOf,
} from "./names.mjs";
import { LOCAL_REFERENCE, VALUES_KEYWORD } from "./subset.mjs";
import { conditionsOf } from "./tables.mjs";

/**
 * @typedef {import("./json.mjs").Json} Json
 * @typedef {import("./json.mjs").JsonObject} JsonObject
 * @typedef {import("./module.mjs").Module} Module
 */
/** The marked places of one schema file, written into its module. */
export class Marks {
  /**
   * @param {Module} module the module written
   * @param {string} upper the start of the statics of the schema
   * @param {Set<string>} holding the contracts whose schemas hold `x-ceyx-values`
   */
  constructor(module, upper, holding) {
    this.module = module;
    this.upper = upper;
    this.prefix = `${upper}_DEF`;
    this.holding = holding;
  }

  /**
   * Writes the marked places of `schema` and of the `$defs` entries it reaches.
   * @param {string} name the contract or test schema
   * @param {JsonObject} schema
   */
  writeAll(name, schema) {
    this.write(
      `${this.upper}_MARKS`,
      `The places the schema of \`${name}\` marks (CON-1.27).`,
      schema,
    );
    for (const entry of reachedEntries(schema, LOCAL_REFERENCE)) {
      const documentation = `The places the entry \`${entry}\` of the \`$defs\` of \`${name}\` marks (CON-1.27).`;
      this.write(
        `${entryStatic(this.prefix, entry)}_MARKS`,
        documentation,
        asObject(asObject(schema.$defs)?.[entry]) ?? {},
      );
    }
  }

  /**
   * Writes the static `name`, documented by `documentation`, of the marked places of `schema`.
   * @param {string} name
   * @param {string} documentation
   * @param {JsonObject} schema
   */
  write(name, documentation, schema) {
    const type = this.module.use(SOURCE.accipiter, "MarkedPlaces", true);
    this.module.push(
      `${documented(documentation)}\nexport const ${name}: ${type} = ${this.literal(schema)};\n`,
    );
  }

  /**
   * The literal of the marked places of `object`, in the form of the schema.
   * @param {JsonObject} object
   */
  literal(object) {
    const properties = sortedEntries(asObject(object.properties)).flatMap(([name, inner]) => {
      const found = this.reference(inner);
      return found === undefined ? [] : [`[${JSON.stringify(name)}, ${found}]`];
    });
    /** @param {string} keyword */
    const inner = (keyword) => {
      const value = asObject(object[keyword]);
      return value === undefined ? undefined : this.reference(value);
    };
    const branches = conditionsOf(object)
      .flatMap((condition) => [condition.then, condition.else])
      .filter((branch) => asObject(branch)?.$ref !== undefined);
    const also = [...(asList(object.oneOf) ?? []), ...branches].flatMap(
      (alternative) => this.reference(alternative ?? {}) ?? [],
    );
    const fields = [
      `marked: ${String(VALUES_KEYWORD in object)}`,
      `properties: [${properties.join(", ")}]`,
    ];
    const items = inner("items");
    if (items !== undefined) {
      fields.push(`items: ${items}`);
    }
    const entries = inner("additionalProperties");
    if (entries !== undefined) {
      fields.push(`entries: ${entries}`);
    }
    fields.push(`also: [${also.join(", ")}]`);
    return `{ ${fields.join(", ")} }`;
  }

  /**
   * A reference to the marked places of `schema`: a function that gives the static its `$ref`
   * names, or a literal; `undefined` for a common form, or a contract whose schema holds no
   * `x-ceyx-values`.
   * @param {Json} schema
   * @returns {string | undefined}
   */
  reference(schema) {
    const object = asObject(schema) ?? {};
    const target = asText(object.$ref);
    if (target === undefined) {
      return this.literal(object);
    }
    const named = targetOf(target);
    if (named.kind === "form") {
      return undefined;
    }
    if (named.kind === "local") {
      return `() => ${entryStatic(this.prefix, named.name)}_MARKS`;
    }
    if (named.kind === "itself") {
      return `() => ${this.upper}_MARKS`;
    }
    return this.holding.has(named.name)
      ? `() => ${this.module.use("marks", `${contractUpper(named.name)}_MARKS`)}`
      : undefined;
  }
}

/**
 * The names of the schemas of `schemas` that hold `x-ceyx-values`, themselves or through a
 * contract they name, of `named` or of `schemas` itself.
 * @param {[string, JsonObject][]} schemas the name of each schema and the schema
 * @param {Set<string>} named
 * @returns {Set<string>}
 */
export function holdingValues(schemas, named) {
  const holding = new Set(
    schemas.filter(([, schema]) => holdsKeyword(schema, VALUES_KEYWORD)).map(([name]) => name),
  );
  for (;;) {
    const found = schemas
      .filter(([name, schema]) => {
        const reaches = collectTargets(schema, "").some((target) => {
          const reached = targetOf(target);
          return (
            reached.kind === "contract" && (named.has(reached.name) || holding.has(reached.name))
          );
        });
        return !holding.has(name) && reaches;
      })
      .map(([name]) => name);
    if (found.length === 0) {
      return holding;
    }
    found.forEach((name) => holding.add(name));
  }
}
