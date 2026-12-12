// @ts-check
/**
 * The generated modules of the schemas of the repository and of the test schemas.
 */

import { checkText } from "./check.mjs";
import { knownOf, read, sampleFiles, schemaFiles } from "./files.mjs";
import { Refusal, asObject, asText, inFile, sortedEntries } from "./json.mjs";
import { Marks, holdingValues } from "./marks.mjs";
import { Module, SOURCE, contractModule, documented } from "./module.mjs";
import { contractUpper, entryStatic, pascalCase, reachedEntries, shortName, snakeCase, upperName } from "./names.mjs";
import { SAMPLES, SCHEMAS } from "./node.mjs";
import { COMMON_FILE, FORM_PREFIX, IDENTIFIER_FAILURE_FORMS, IDENTIFIER_FORM, LOCAL_REFERENCE, SCHEMA_SUFFIX } from "./subset.mjs";
import { Statics } from "./tables.mjs";
import { limitIdentifiers } from "./text.mjs";
import { Types } from "./types.mjs";

/**
 * @typedef {import("./json.mjs").JsonObject} JsonObject
 */
/**
 * The check each contract's reader runs after the schema part, on the typed value (CON-1.27):
 * the module of the browser application that holds it and its function.
 */
const VALUE_CHECKS = new Map([
  ["ceyx.panel_result", { from: "src/contracts/columns/panel-result", name: "checkPanelResultValues" }],
]);

/**
 * The module `forms.ts`: the schema table and the type of each common form.
 * @param {JsonObject} forms
 */
export function writeForms(forms) {
  const module = new Module("forms.ts");
  const statics = new Statics(module, "", FORM_PREFIX);
  for (const [form, schema] of sortedEntries(forms)) {
    const object = asObject(schema) ?? {};
    if (form !== IDENTIFIER_FORM && object.type === "string") {
      const title = asText(object.title);
      const documentation = title === undefined ? `The common form \`${form}\` of \`${COMMON_FILE}\` (CON-1.23).` : `${title}.`;
      module.push(`${documented(documentation)}\nexport type ${pascalCase(form)} = string;\n`);
    }
    const identifier = IDENTIFIER_FAILURE_FORMS.includes(form);
    statics.write(entryStatic(FORM_PREFIX, form), `The schema of the common form \`${form}\`.`, object, identifier);
  }
  return module;
}

/**
 * Writes the statics and types of the schema `schema` of `name` into `module`, whose types are
 * named after `base` and whose statics start with `upper`.
 * @param {Module} module
 * @param {{ name: string, base: string, upper: string, schema: JsonObject, forms: JsonObject }} source
 * @returns {{ own: string, root: string }}
 */
export function writeSchema(module, source) {
  const own = `${source.upper}_SCHEMA`;
  const statics = new Statics(module, own, `${source.upper}_DEF`);
  statics.write(own, `The schema of \`${source.name}\`.`, source.schema, false);
  for (const entry of reachedEntries(source.schema, LOCAL_REFERENCE)) {
    const documentation = `The entry \`${entry}\` of the \`$defs\` of \`${source.name}\`.`;
    statics.write(entryStatic(statics.prefix, entry), documentation, asObject(asObject(source.schema.$defs)?.[entry]) ?? {}, false);
  }
  const types = new Types(module, { name: source.name, base: source.base, root: source.schema, forms: source.forms, statics });
  types.writeRoot();
  return { own, root: types.rootType };
}

/**
 * The module of the contract `contract` of schema `schema`.
 * @param {string} contract
 * @param {JsonObject} schema
 * @param {JsonObject} forms
 */
export function writeContract(contract, schema, forms) {
  const module = new Module(`${contractModule(contract)}.ts`);
  const base = pascalCase(shortName(contract));
  const { own, root } = writeSchema(module, { name: contract, base, upper: contractUpper(contract), schema, forms });
  const document = module.use(SOURCE.read, "ReadDocument", true);
  const reading = module.use(SOURCE.check, "Reading", true);
  const readTree = module.use(SOURCE.check, "readTree");
  const check = VALUE_CHECKS.get(contract);
  if (check === undefined) {
    module.push(
      `${documented(`Reads a document of \`${contract}\` with its schema (CON-1.2, CON-1.26), on a document strict reading without a schema accepted.`)}\n` +
        `export function read${base}(document: ${document}): ${reading}<${root}> {\n` +
        `  return ${readTree}(document.tree, (place) => document.positionOf(place), ${own}, convert${root});\n}\n`,
    );
  } else {
    const positionOf = module.use(SOURCE.check, "PositionOf", true);
    const checkValues = module.use(check.from, check.name);
    module.push(
      `${documented(`Reads a document of \`${contract}\` with its schema (CON-1.2, CON-1.26), on a document strict reading without a schema accepted; when the schema accepts it, checks its values against their columns (CON-1.27).`)}\n` +
        `export function read${base}(document: ${document}): ${reading}<${root}> {\n` +
        `  const positionOf: ${positionOf} = (place) => document.positionOf(place);\n` +
        `  const read = ${readTree}(document.tree, positionOf, ${own}, convert${root});\n` +
        `  return read.ok ? ${checkValues}(read.value, positionOf) : read;\n}\n`,
    );
  }
  const node = module.use(SOURCE.tree, "Node", true);
  module.push(
    `${documented(`Writes a document of \`${contract}\`: the tree whose canonical form is the document (CON-1.5, CON-1.18).`)}\n` +
      `export function write${base}(document: ${root}): ${node} {\n  return write${root}(document);\n}\n`,
  );
  return module;
}

/**
 * The module of the test schema `name` of schema `schema`: as a contract, but its reader takes a
 * tree and the positions of its places, and its marked places are written in it.
 * @param {string} name
 * @param {JsonObject} schema
 * @param {JsonObject} forms
 * @param {{ holds: boolean, holding: Set<string> }} values
 */
export function writeSample(name, schema, forms, values) {
  const module = new Module(`${SAMPLES}/${name}.ts`);
  const base = `Sample${pascalCase(name)}`;
  const upper = upperName(snakeCase(base));
  const { own, root } = writeSchema(module, { name, base, upper, schema, forms });
  const node = module.use(SOURCE.tree, "Node", true);
  const positionOf = module.use(SOURCE.check, "PositionOf", true);
  const reading = module.use(SOURCE.check, "Reading", true);
  const readTree = module.use(SOURCE.check, "readTree");
  module.push(
    `${documented(`Reads a tree with the test schema \`${name}\`; \`positionOf\` gives the position of each place.`)}\n` +
      `export function read${base}(tree: ${node}, positionOf: ${positionOf}): ${reading}<${root}> {\n` +
      `  return ${readTree}(tree, positionOf, ${own}, convert${root});\n}\n\n` +
      `${documented(`Writes a tree of the test schema \`${name}\`.`)}\n` +
      `export function write${base}(document: ${root}): ${node} {\n  return write${root}(document);\n}\n`,
  );
  if (values.holds) {
    new Marks(module, upper, values.holding).writeAll(name, schema);
  }
  return module;
}

/**
 * The module `marks.ts`: the marked places of each contract of `holding`, and their lookup.
 * @param {[string, JsonObject][]} contracts
 * @param {Set<string>} holding
 */
export function writeMarks(contracts, holding) {
  const module = new Module("marks.ts");
  const held = contracts.filter(([contract]) => holding.has(contract));
  for (const [contract, schema] of held) {
    new Marks(module, contractUpper(contract), holding).writeAll(contract, schema);
  }
  const type = module.use(SOURCE.accipiter, "MarkedPlaces", true);
  const name = module.use(SOURCE.contractName, "ContractName", true);
  const rows = held.map(([contract]) => `[${JSON.stringify(contract)}, ${contractUpper(contract)}_MARKS]`);
  module.push(
    `${documented("The places each contract marks as values of Accipiter (CON-1.27).")}\n` +
      `const MARKED_PLACES: readonly (readonly [${name}, ${type}])[] = [${rows.join(", ")}];\n\n` +
      `${documented("The places the schema of `contract` marks as values of Accipiter (CON-1.27), or `undefined` when it marks none.")}\n` +
      `export function markedPlacesOf(contract: ${name}): ${type} | undefined {\n` +
      "  return MARKED_PLACES.find(([name]) => name === contract)?.[1];\n}\n",
  );
  return module;
}

/**
 * The module `index.ts`: the typed contracts and the reader chosen by the contract of a document.
 * @param {string[]} contracts
 */
export function writeIndex(contracts) {
  const module = new Module("index.ts");
  const document = module.use(SOURCE.read, "ReadDocument", true);
  const reading = module.use(SOURCE.check, "Reading", true);
  const node = module.use(SOURCE.tree, "Node", true);
  const members = [];
  const cases = [];
  const writers = [];
  for (const contract of contracts) {
    const base = pascalCase(shortName(contract));
    const type = module.use(contractModule(contract), `${base}Document`, true);
    const reader = module.use(contractModule(contract), `read${base}`);
    const writer = module.use(contractModule(contract), `write${base}`);
    const name = JSON.stringify(contract);
    members.push(`  | { readonly contract: ${name}; readonly value: ${type} }`);
    cases.push(`    case ${name}:\n      return tagged(${reader}(document), (value) => ({ contract: ${name}, value }));`);
    writers.push(`    case ${name}:\n      return ${writer}(typed.value);`);
  }
  module.push(
    `${documented("A document read with the schema of its contract: the contract and its typed value.")}\n` +
      `export type TypedContract =\n${members.join("\n")};\n\n` +
      `${documented("Reads `document` with the schema of its contract (CON-1.26): `undefined` when its contract has no schema.")}\n` +
      `export function readGenerated(document: ${document}): ${reading}<TypedContract> | undefined {\n` +
      `  switch (document.contract) {\n${cases.join("\n")}\n    default:\n      return undefined;\n  }\n}\n\n` +
      `${documented("The reading `reading` with its value tagged by `tag`.")}\n` +
      `function tagged<T>(reading: ${reading}<T>, tag: (value: T) => TypedContract): ${reading}<TypedContract> {\n` +
      "  return reading.ok ? { ok: true, value: tag(reading.value) } : reading;\n}\n\n" +
      `${documented("Writes the typed contract `typed` with the writer of its contract: the tree whose canonical form is the document (CON-1.5, CON-1.18).")}\n` +
      `export function writeGenerated(typed: TypedContract): ${node} {\n  switch (typed.contract) {\n${writers.join("\n")}\n  }\n}\n`,
  );
  return module;
}

/**
 * Every generated module, from the schemas of the repository and the test schemas `arguments_`.
 * @param {string[]} arguments_
 * @returns {Module[]}
 */
export function generate(arguments_) {
  const names = schemaFiles(SCHEMAS);
  const known = knownOf(names);
  const common = inFile(COMMON_FILE, () => checkText(read(new URL(COMMON_FILE, SCHEMAS)), { common: true, own: undefined }, known));
  const forms = asObject(common.$defs) ?? {};
  known.forms = new Map(sortedEntries(forms).flatMap(([name, form]) => {
    const type = asText(asObject(form)?.type);
    return type === undefined ? [] : [[name, type]];
  }));
  /** @type {[string, JsonObject][]} */
  const contracts = names
    .filter((file) => file !== COMMON_FILE)
    .map((file) => {
      const contract = file.slice(0, -SCHEMA_SUFFIX.length);
      return [contract, inFile(file, () => {
        if (!known.contracts.includes(contract)) {
          throw new Refusal("", "the file names no contract of `ContractName`");
        }
        return checkText(read(new URL(file, SCHEMAS)), { common: false, own: contract }, known);
      })];
    });
  const holding = holdingValues(contracts, new Set());
  const modules = [writeForms(forms)];
  for (const [contract, schema] of contracts) {
    modules.push(inFile(`${contract}${SCHEMA_SUFFIX}`, () => {
      limitIdentifiers(schema, "", "");
      return writeContract(contract, schema, forms);
    }));
  }
  modules.push(writeMarks(contracts, holding), writeIndex(contracts.map(([contract]) => contract)));
  /** @type {[string, JsonObject][]} */
  const samples = sampleFiles(arguments_).map(([file, address]) => [
    file.slice(0, -SCHEMA_SUFFIX.length),
    inFile(file, () => checkText(read(address), { common: false, own: undefined }, known)),
  ]);
  const samplesHolding = holdingValues(samples, holding);
  for (const [name, schema] of samples) {
    modules.push(inFile(`${name}${SCHEMA_SUFFIX}`, () => {
      limitIdentifiers(schema, "", "");
      return writeSample(name, schema, forms, { holds: samplesHolding.has(name), holding });
    }));
  }
  return modules;
}
