// @ts-check
/**
 * The TypeScript types of a schema file and the converters of a checked node to them (CON-1.11, CON-1.26), named as the Rust build names them.
 */

import { Refusal, asList, asObject, asText, sortedEntries, strings } from "./json.mjs";
import { SOURCE, contractModule, documented } from "./module.mjs";
import { Names, pascalCase, shortName, targetOf } from "./names.mjs";
import { choiceType, listType, mapType, oneOfType } from "./shapes.mjs";
import { IDENTIFIER_FORM, VALUES_KEYWORD } from "./subset.mjs";
import { conditionsOf, texts } from "./tables.mjs";
import { structureWriter } from "./writers.mjs";

/**
 * @typedef {import("./json.mjs").Json} Json
 * @typedef {import("./json.mjs").JsonObject} JsonObject
 * @typedef {import("./module.mjs").Module} Module
 * @typedef {import("./tables.mjs").Statics} Statics
 */

/**
 * The TypeScript type of a schema, the converter of a checked node to it and its writer.
 * @typedef {{ name: string, reader: string, writer: string }} TsType
 */

/**
 * One field of a generated interface.
 * @typedef {{ name: string, documentation: string, type: TsType, optional: boolean }} Field
 */
/** The types of one schema file, written as they are found, as the Rust build names them. */
export class Types {
  /**
   * @param {Module} module the module written
   * @param {{ name: string, base: string, root: JsonObject, forms: JsonObject, statics: Statics }} schema
   */
  constructor(module, schema) {
    this.module = module;
    this.name = schema.name;
    this.base = schema.base;
    this.rootType = `${schema.base}Document`;
    this.root = schema.root;
    this.forms = schema.forms;
    this.statics = schema.statics;
    /** @type {Map<string, TsType>} */
    this.entries = new Map();
    this.names = new Names();
  }

  /**
   * The documentation of the schema `schema` at `pointer`.
   * @param {JsonObject} schema
   * @param {string} pointer
   */
  documentation(schema, pointer) {
    const title = asText(schema.title);
    if (title !== undefined) {
      return `${title}.`;
    }
    return pointer === ""
      ? `The whole document of \`${this.name}\`.`
      : `\`${this.name}\` at \`${pointer}\`.`;
  }

  /** Writes the type of the whole document. */
  writeRoot() {
    this.structure(this.root, this.rootType, this.base, "");
  }

  /**
   * The type of `schema` at `pointer`, named `name` when it is generated.
   * @param {Json} schema
   * @param {string} name
   * @param {string} pointer
   * @returns {TsType}
   */
  typeOf(schema, name, pointer) {
    const object = asObject(schema) ?? {};
    if (VALUES_KEYWORD in object) {
      return this.source(
        SOURCE.accipiter,
        "AccipiterValue",
        "convertAccipiterValue",
        "writeAccipiterValue",
      );
    }
    const target = asText(object.$ref);
    if (target !== undefined) {
      return this.reference(target);
    }
    if (typeof object.const === "boolean") {
      return this.source(undefined, "boolean", "convertBoolean", "writeBoolean");
    }
    const alternatives = asList(object.oneOf);
    if (alternatives !== undefined) {
      return oneOfType(this, object, alternatives, name, pointer);
    }
    const closed = typeof object.const === "string" ? [object.const] : strings(object.enum);
    if (closed.length > 0) {
      return this.closed(object, closed, name, pointer);
    }
    switch (asText(object.type)) {
      case "object":
        return asObject(object.additionalProperties) === undefined
          ? this.structure(object, name, name, pointer)
          : mapType(this, object.additionalProperties ?? {}, name, pointer);
      case "array":
        return listType(this, object, name, pointer);
      case "string":
        return this.source(undefined, "string", "convertText", "writeText");
      case "integer":
        return this.source(undefined, "number", "convertInteger", "writeInteger");
      case "boolean":
        return this.source(undefined, "boolean", "convertBoolean", "writeBoolean");
      default:
        return this.source(SOURCE.tree, "Node", "convertNode", "writeNode");
    }
  }

  /**
   * The type `name`, imported from `from` unless it is a type of the language, whose converter
   * `reader` comes from the conversions of `src/contracts/schema/convert` and whose writer
   * `writer` from the writings of `src/contracts/schema/write`.
   * @param {string | undefined} from
   * @param {string} name
   * @param {string} reader
   * @param {string} writer
   * @returns {TsType}
   */
  source(from, name, reader, writer) {
    return {
      name: from === undefined ? name : this.module.use(from, name, true),
      reader: this.module.use(SOURCE.convert, reader),
      writer: this.module.use(SOURCE.write, writer),
    };
  }

  /**
   * The string literal union of `closed`, the values of a `const` or an `enum`, named `name`.
   * @param {JsonObject} object
   * @param {string[]} closed
   * @param {string} name
   * @param {string} pointer
   * @returns {TsType}
   */
  closed(object, closed, name, pointer) {
    this.names.claim(name, pointer, "type");
    const node = this.module.use(SOURCE.tree, "Node", true);
    const convert = this.module.use(SOURCE.convert, "convertClosed");
    const union = closed.map((value) => JSON.stringify(value)).join(" | ");
    this.module.push(
      `${documented(this.documentation(object, pointer))}\nexport type ${name} = ${union};\n\n` +
        `${documented(`The \`${name}\` of a checked node.`)}\nfunction closed${name}(node: ${node}): ${name} | undefined {\n` +
        `  return ${convert}(node, ${texts(closed)});\n}\n`,
    );
    return { name, reader: `closed${name}`, writer: this.module.use(SOURCE.write, "writeText") };
  }

  /**
   * The type of `$ref` to `target`: a common form, an entry of `$defs`, the schema itself or
   * another contract.
   * @param {string} target
   * @returns {TsType}
   */
  reference(target) {
    const named = targetOf(target);
    if (named.kind === "form") {
      return this.formType(named.name);
    }
    if (named.kind === "local") {
      return this.entry(named.name);
    }
    if (named.kind === "itself") {
      return {
        name: this.rootType,
        reader: `convert${this.rootType}`,
        writer: `write${this.rootType}`,
      };
    }
    const module = contractModule(named.name);
    const type = `${pascalCase(shortName(named.name))}Document`;
    return {
      name: this.module.use(module, type, true),
      reader: this.module.use(module, `convert${type}`),
      writer: this.module.use(module, `write${type}`),
    };
  }

  /**
   * The type of the common form `form`: `Identifier` for `id`, `number` for an integer, its type
   * of `forms.ts` for a string.
   * @param {string} form
   * @returns {TsType}
   */
  formType(form) {
    if (form === IDENTIFIER_FORM) {
      return this.source(SOURCE.identifier, "Identifier", "convertIdentifier", "writeIdentifier");
    }
    const type = asText(asObject(this.forms[form])?.type);
    if (type === "integer") {
      return this.source(undefined, "number", "convertInteger", "writeInteger");
    }
    if (type === "string") {
      return {
        name: this.module.use("forms", pascalCase(form), true),
        reader: this.module.use(SOURCE.convert, "convertText"),
        writer: this.module.use(SOURCE.write, "writeText"),
      };
    }
    throw new Refusal("", `the common form \`${form}\` is neither a string nor an integer`);
  }

  /**
   * The type of the entry `entry` of `$defs`, written once.
   * @param {string} entry
   * @returns {TsType}
   */
  entry(entry) {
    const known = this.entries.get(entry);
    if (known !== undefined) {
      return known;
    }
    const name = `${this.base}${pascalCase(entry)}`;
    this.entries.set(entry, { name, reader: `convert${name}`, writer: `write${name}` });
    const type = this.typeOf(asObject(this.root.$defs)?.[entry] ?? {}, name, `/$defs/${entry}`);
    this.entries.set(entry, type);
    return type;
  }

  /**
   * The interface of the object schema `object`, named `name`, whose inner types are named after
   * `prefix`; or the union of a tagged choice.
   * @param {JsonObject} object
   * @param {string} name
   * @param {string} prefix
   * @param {string} pointer
   * @returns {TsType}
   */
  structure(object, name, prefix, pointer) {
    const choice = choiceType(this, object, name, pointer);
    if (choice !== undefined) {
      return choice;
    }
    const required = strings(object.required);
    /** @type {Field[]} */
    const fields = sortedEntries(asObject(object.properties)).map(([property, schema]) => {
      const at = `${pointer}/properties/${property}`;
      return {
        name: property,
        documentation: this.documentation(asObject(schema) ?? {}, at),
        type: this.typeOf(schema, `${prefix}${pascalCase(property)}`, at),
        optional: !required.includes(property),
      };
    });
    const branchReference = conditionsOf(object).some((condition) =>
      [condition.then, condition.else].some((branch) => asObject(branch)?.$ref !== undefined),
    );
    const kept = !("additionalProperties" in object) || branchReference;
    this.names.claim(name, pointer, "typeAndFunctions");
    this.writeStructure(name, this.documentation(object, pointer), fields, kept);
    this.module.push(structureWriter(this.module, name, fields, kept));
    return { name, reader: `convert${name}`, writer: `write${name}` };
  }

  /**
   * Writes the interface `name` of `fields`, with the whole object as read when `kept`, and its
   * converter.
   * @param {string} name
   * @param {string} documentation
   * @param {Field[]} fields
   * @param {boolean} kept
   */
  writeStructure(name, documentation, fields, kept) {
    const node = this.module.use(SOURCE.tree, "Node", true);
    const members = fields.map(
      (field) =>
        `  ${documented(field.documentation)}\n  readonly ${JSON.stringify(field.name)}${field.optional ? "?" : ""}: ${field.type.name};`,
    );
    if (kept) {
      const objectNode = this.module.use(SOURCE.tree, "ObjectNode", true);
      members.push(
        `  ${documented("The whole object as it was read, with the fields the schema does not name (CON-1.26).")}\n  readonly asRead: ${objectNode};`,
      );
    }
    const objectOf = this.module.use(SOURCE.convert, "objectOf");
    const lines = [
      `  const object = ${objectOf}(node);`,
      "  if (object === undefined) {",
      "    return undefined;",
      "  }",
    ];
    /** @type {string[]} */
    const built = [];
    fields.forEach((field, index) => {
      const variable = `field${String(index)}`;
      const key = JSON.stringify(field.name);
      if (field.optional) {
        const optional = this.module.use(SOURCE.convert, "optional");
        const unreadable = this.module.use(SOURCE.convert, "UNREADABLE");
        lines.push(`  const ${variable} = ${optional}(object, ${key}, ${field.type.reader});`);
        lines.push(`  if (${variable} === ${unreadable}) {`, "    return undefined;", "  }");
        built.push(`    ...(${variable} === undefined ? {} : { ${key}: ${variable} }),`);
      } else {
        const required = this.module.use(SOURCE.convert, "required");
        lines.push(`  const ${variable} = ${required}(object, ${key}, ${field.type.reader});`);
        lines.push(`  if (${variable} === undefined) {`, "    return undefined;", "  }");
        built.push(`    ${key}: ${variable},`);
      }
    });
    if (kept) {
      built.push("    asRead: object,");
    }
    const body = built.length === 0 ? "  return {};" : `  return {\n${built.join("\n")}\n  };`;
    this.module.push(
      `${documented(documentation)}\nexport interface ${name} {\n${members.join("\n")}\n}\n\n` +
        `${documented(`The \`${name}\` of a checked node.`)}\nexport function convert${name}(node: ${node}): ${name} | undefined {\n` +
        `${lines.join("\n")}\n${body}\n}\n`,
    );
  }
}
