// @ts-check
/**
 * The TypeScript types of the schemas that hold others: a list, a map, a `oneOf` and a tagged
 * choice between two forms of an object (an `if` with a `$ref` in `then` and in `else`).
 */

import { asObject, asText } from "./json.mjs";
import { SOURCE, documented } from "./module.mjs";
import { snakeCase, targetOf, upperName, pascalCase } from "./names.mjs";
import { TYPES } from "./subset.mjs";
import { conditionsOf } from "./tables.mjs";
import { listWriter, mapWriter, variantWriter } from "./writers.mjs";

/**
 * @typedef {import("./json.mjs").Json} Json
 * @typedef {import("./json.mjs").JsonObject} JsonObject
 * @typedef {import("./types.mjs").TsType} TsType
 * @typedef {import("./types.mjs").Types} Types
 */

/**
 * The list of the array schema `object`, whose items are named `<name>Item`.
 * @param {Types} types the types of the schema file
 * @param {JsonObject} object
 * @param {string} name
 * @param {string} pointer
 * @returns {TsType}
 */
export function listType(types, object, name, pointer) {
  const item = types.typeOf(object.items ?? {}, `${name}Item`, `${pointer}/items`);
  types.names.claim(name, pointer, "functions");
  const node = types.module.use(SOURCE.tree, "Node", true);
  const convert = types.module.use(SOURCE.convert, "convertList");
  types.module.push(
    `${documented(`The list \`${types.name}\` at \`${pointer}\`.`)}\nexport type ${name} = ReadonlyArray<${item.name}>;\n\n` +
      `${documented(`The \`${name}\` of a checked node.`)}\nfunction convert${name}(node: ${node}): ${name} | undefined {\n` +
      `  return ${convert}(node, ${item.reader});\n}\n`,
  );
  types.module.push(listWriter(types.module, name, item.writer));
  return { name, reader: `convert${name}`, writer: `write${name}` };
}

/**
 * The map whose entries are of the schema `entries`, named `<name>Entry`.
 * @param {Types} types the types of the schema file
 * @param {Json} entries
 * @param {string} name
 * @param {string} pointer
 * @returns {TsType}
 */
export function mapType(types, entries, name, pointer) {
  const entry = types.typeOf(entries, `${name}Entry`, `${pointer}/additionalProperties`);
  types.names.claim(name, pointer, "functions");
  const node = types.module.use(SOURCE.tree, "Node", true);
  const convert = types.module.use(SOURCE.convert, "convertMap");
  types.module.push(
    `${documented(`The map \`${types.name}\` at \`${pointer}\`, by identifier.`)}\nexport type ${name} = ReadonlyMap<string, ${entry.name}>;\n\n` +
      `${documented(`The \`${name}\` of a checked node.`)}\nfunction convert${name}(node: ${node}): ${name} | undefined {\n` +
      `  return ${convert}(node, ${entry.reader});\n}\n`,
  );
  types.module.push(mapWriter(types.module, name, entry.writer));
  return { name, reader: `convert${name}`, writer: `write${name}` };
}

/**
 * The union of `oneOf`: one member per alternative, named after its type.
 * @param {Types} types the types of the schema file
 * @param {JsonObject} schema
 * @param {Json[]} alternatives
 * @param {string} name
 * @param {string} pointer
 * @returns {TsType}
 */
export function oneOfType(types, schema, alternatives, name, pointer) {
  /** @type {{ variant: string, kind: string, documentation: string, type: TsType }[]} */
  const variants = alternatives.map((alternative, index) => {
    const valueType = typeName(types, asObject(alternative) ?? {}) ?? "";
    const at = `${pointer}/oneOf/${String(index)}`;
    return {
      variant: variantOfType(valueType),
      kind: TYPES.get(valueType) ?? "text",
      documentation: types.documentation(asObject(alternative) ?? {}, at),
      type: types.typeOf(alternative, `${name}${variantOfType(valueType)}`, at),
    };
  });
  types.names.claim(name, pointer, "typeAndFunctions");
  const node = types.module.use(SOURCE.tree, "Node", true);
  const members = variants.map(
    (variant) =>
      `  | { readonly kind: ${JSON.stringify(variant.variant)}; readonly value: ${variant.type.name} }`,
  );
  const cases = variants.map(
    (variant) =>
      `    case ${JSON.stringify(variant.kind)}: {\n      const value = ${variant.type.reader}(node);\n` +
      `      return value === undefined ? undefined : { kind: ${JSON.stringify(variant.variant)}, value };\n    }`,
  );
  types.module.push(
    `${documented(types.documentation(schema, pointer))}\nexport type ${name} =\n${members.join("\n")};\n\n` +
      `${documented(`The \`${name}\` of a checked node.`)}\nfunction convert${name}(node: ${node}): ${name} | undefined {\n` +
      `  switch (node.kind) {\n${cases.join("\n")}\n    default:\n      return undefined;\n  }\n}\n`,
  );
  types.module.push(
    variantWriter(
      types.module,
      name,
      variants.map((variant) => ({ variant: variant.variant, writer: variant.type.writer })),
    ),
  );
  return { name, reader: `convert${name}`, writer: `write${name}` };
}

/**
 * The `type` of `schema`, its own or that of the schema its `$ref` names.
 * @param {Types} types the types of the schema file
 * @param {JsonObject} schema
 * @returns {string | undefined}
 */
export function typeName(types, schema) {
  const target = asText(schema.$ref);
  if (target === undefined) {
    return asText(schema.type);
  }
  const named = targetOf(target);
  if (named.kind === "form") {
    return asText(asObject(types.forms[named.name])?.type);
  }
  if (named.kind === "local") {
    return asText(asObject(asObject(types.root.$defs)?.[named.name])?.type);
  }
  return "object";
}

/**
 * The union of a tagged choice, when the object schema `object` is one: no `properties` of its
 * own and one `if` whose `then` and `else` are each a `$ref`.
 * @param {Types} types the types of the schema file
 * @param {JsonObject} object
 * @param {string} name
 * @param {string} pointer
 * @returns {TsType | undefined}
 */
export function choiceType(types, object, name, pointer) {
  const conditions = conditionsOf(object);
  const condition = conditions[0];
  if (conditions.length !== 1 || condition === undefined || "properties" in object) {
    return undefined;
  }
  const then = asText(asObject(condition.then)?.$ref);
  const otherwise = asText(asObject(condition.else)?.$ref);
  if (then === undefined || otherwise === undefined) {
    return undefined;
  }
  const variants = [
    [then, "then"],
    [otherwise, "else"],
  ].map(([target, branch]) => ({
    variant: variantOfTarget(target ?? ""),
    documentation: `\`${types.name}\` at \`${pointer}\`, by its \`${branch ?? ""}\`.`,
    type: types.reference(target ?? ""),
  }));
  types.names.claim(name, pointer, "typeAndFunctions");
  const conditionStatic = `${upperName(snakeCase(name))}_CHOICE`;
  const conditionType = types.module.use(SOURCE.schema, "Condition", true);
  const holds = types.module.use(SOURCE.check, "holds");
  const node = types.module.use(SOURCE.tree, "Node", true);
  const members = variants.map(
    (variant) =>
      `  | { readonly kind: ${JSON.stringify(variant.variant)}; readonly value: ${variant.type.name} }`,
  );
  const [first, second] = variants.map(
    (variant) =>
      `const value = ${variant.type.reader}(node);\n    return value === undefined ? undefined : { kind: ${JSON.stringify(variant.variant)}, value };`,
  );
  types.module.push(
    `${documented(types.documentation(object, pointer))}\nexport type ${name} =\n${members.join("\n")};\n\n` +
      `${documented(`The condition that chooses the form of a \`${name}\`.`)}\nconst ${conditionStatic}: ${conditionType} = ${types.statics.condition(condition)};\n\n` +
      `${documented(`The \`${name}\` of a checked node.`)}\nfunction convert${name}(node: ${node}): ${name} | undefined {\n` +
      `  if (${holds}(${conditionStatic}, node)) {\n    ${first ?? ""}\n  }\n  {\n    ${second ?? ""}\n  }\n}\n`,
  );
  types.module.push(
    variantWriter(
      types.module,
      name,
      variants.map((variant) => ({ variant: variant.variant, writer: variant.type.writer })),
    ),
  );
  return { name, reader: `convert${name}`, writer: `write${name}` };
}

/**
 * The member of a choice whose branch is a `$ref` to `target`.
 * @param {string} target
 */
export function variantOfTarget(target) {
  const named = targetOf(target);
  return named.kind === "itself" ? "Itself" : pascalCase(named.name);
}

/**
 * The member of a `oneOf` alternative of the `type` `valueType`.
 * @param {string} valueType
 */
export function variantOfType(valueType) {
  return (
    { object: "Object", integer: "Integer", boolean: "Boolean", array: "List" }[valueType] ?? "Text"
  );
}
