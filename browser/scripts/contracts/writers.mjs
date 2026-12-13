// @ts-check
/**
 * The generated writers of the types of a schema file (CON-1.18, CON-1.26): a value of a
 * generated type to the tree whose canonical form (CON-1.5) is the document it was read from, as
 * the Rust build writes `write_<type>`.
 */

import { SOURCE, documented } from "./module.mjs";

/**
 * @typedef {import("./module.mjs").Module} Module
 * @typedef {import("./types.mjs").Field} Field
 */

/**
 * The writer of the interface `name` of `fields`: each field under its name, an absent one left
 * out; with the fields the schema does not name as read when `kept`.
 * @param {Module} module
 * @param {string} name
 * @param {Field[]} fields
 * @param {boolean} kept
 */
export function structureWriter(module, name, fields, kept) {
  const node = module.use(SOURCE.tree, "Node", true);
  const entries = fields.map((field) => {
    const key = JSON.stringify(field.name);
    const written = field.optional
      ? `${module.use(SOURCE.write, "writeOptional")}(value[${key}], ${field.type.writer})`
      : `${field.type.writer}(value[${key}])`;
    return `    [${key}, ${written}],`;
  });
  const build = kept
    ? `${module.use(SOURCE.write, "writeKeptObject")}(value.asRead, [`
    : `${module.use(SOURCE.write, "writeObject")}([`;
  const list = entries.length === 0 ? `${build}])` : `${build}\n${entries.join("\n")}\n  ])`;
  const argument = entries.length === 0 && !kept ? "_value" : "value";
  return (
    `${documented(`Writes a \`${name}\`.`)}\nexport function write${name}(${argument}: ${name}): ${node} {\n` +
    `  return ${list};\n}\n`
  );
}

/**
 * The writer of the list `name`, whose items are written by `item`.
 * @param {Module} module
 * @param {string} name
 * @param {string} item
 */
export function listWriter(module, name, item) {
  const node = module.use(SOURCE.tree, "Node", true);
  const write = module.use(SOURCE.write, "writeList");
  return `${documented(`Writes a \`${name}\`.`)}\nfunction write${name}(items: ${name}): ${node} {\n  return ${write}(items, ${item});\n}\n`;
}

/**
 * The writer of the map `name`, whose entries are written by `entry`.
 * @param {Module} module
 * @param {string} name
 * @param {string} entry
 */
export function mapWriter(module, name, entry) {
  const node = module.use(SOURCE.tree, "Node", true);
  const write = module.use(SOURCE.write, "writeMap");
  return `${documented(`Writes a \`${name}\`.`)}\nfunction write${name}(entries: ${name}): ${node} {\n  return ${write}(entries, ${entry});\n}\n`;
}

/**
 * The writer of the union `name` of `variants`, a `oneOf` or a tagged choice: the value of the
 * member it holds, written by that member's writer.
 * @param {Module} module
 * @param {string} name
 * @param {{ variant: string, writer: string }[]} variants
 */
export function variantWriter(module, name, variants) {
  const node = module.use(SOURCE.tree, "Node", true);
  const cases = variants.map(
    (variant) =>
      `    case ${JSON.stringify(variant.variant)}:\n      return ${variant.writer}(value.value);`,
  );
  return (
    `${documented(`Writes a \`${name}\`: the form it holds.`)}\nfunction write${name}(value: ${name}): ${node} {\n` +
    `  switch (value.kind) {\n${cases.join("\n")}\n  }\n}\n`
  );
}
