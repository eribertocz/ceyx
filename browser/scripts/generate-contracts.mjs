// @ts-check
/**
 * Generates the contracts of the browser application from `contracts/schemas/` (CON-1.11,
 * CON-1.26), as the build script of the Rust crate Contracts does: reads every schema in byte
 * order of the file names, checks it against the closed subset of JSON Schema of CON-1.26 and
 * writes, into `browser/generated/contracts/`, for each contract its TypeScript types, its
 * schema table (the data the checker of `src/contracts/schema/` applies), the converter of a
 * checked tree to its type and its reader; then `index.ts`, which chooses the reader by the
 * contract of a document, and `marks.ts`, the places each contract marks as values of Accipiter
 * (CON-1.27). Nothing generated is committed.
 *
 * The test schemas given as arguments (files, or folders whose `*.schema.json` are read) are
 * generated the same way into `samples/`, with no entry in `index.ts`.
 *
 * A schema the check refuses fails the generator before anything is written, with one line
 * `<file>: <JSON Pointer>: <what is refused>` on standard error and the exit status 1. Two runs
 * on the same schemas write the same bytes; a file whose bytes do not change is not rewritten.
 *
 * Usage: node scripts/generate-contracts.mjs [test schema file or folder]...
 */

/**
 * @typedef {null | boolean | number | string | Json[] | JsonObject} Json
 * @typedef {{ [name: string]: Json }} JsonObject
 * @typedef {{
 *   readFileSync(path: URL, encoding: "utf8"): string,
 *   writeFileSync(path: URL, text: string): void,
 *   renameSync(from: URL, to: URL): void,
 *   rmSync(path: URL): void,
 *   mkdirSync(path: URL, options: { recursive: true }): void,
 *   readdirSync(path: URL): string[],
 *   existsSync(path: URL): boolean,
 *   statSync(path: URL): { isDirectory(): boolean },
 * }} FileSystem
 * @typedef {{ argv: string[], cwd(): string, exitCode?: number | string | undefined, stderr: { write(text: string): boolean } }} Process
 * @typedef {{ pathToFileURL(path: string): URL }} UrlModule
 * @typedef {{ resolve(...paths: string[]): string }} PathModule
 */

/** The modules of Node.js, by specifiers the type checker of the browser does not resolve. */
const SPECIFIERS = { files: "node:fs", process: "node:process", url: "node:url", path: "node:path" };
/** @type {FileSystem} */
const files = await import(SPECIFIERS.files);
/** @type {Process} */
const process = (await import(SPECIFIERS.process)).default;
/** @type {UrlModule} */
const urls = await import(SPECIFIERS.url);
/** @type {PathModule} */
const paths = await import(SPECIFIERS.path);

/** The root of the repository, from the place of this script. */
const REPOSITORY = new URL("../../", import.meta.url);
/** The folder of the schemas. */
const SCHEMAS = new URL("contracts/schemas/", REPOSITORY);
/** The registry of the error codes (ERR-1.2). */
const REGISTRY = new URL("spec/reference/error-codes.md", REPOSITORY);
/** The closed list of the contract names (CON-1.21). */
const CONTRACT_NAMES = new URL("browser/src/contracts/document/contract-name.ts", REPOSITORY);
/** The folder of the generated files. */
const OUTPUT = new URL("browser/generated/contracts/", REPOSITORY);
/** The folder of the generated test schemas, inside the output. */
const SAMPLES = "samples";

/** The file of the common forms (CON-1.23). */
const COMMON_FILE = "common.schema.json";
/** The end of the name of every schema file. */
const SCHEMA_SUFFIX = ".schema.json";
/** The start of a `$ref` to a common form. */
const FORM_REFERENCE = "common.schema.json#/$defs/";
/** The start of a `$ref` to an entry of the `$defs` of the same schema. */
const LOCAL_REFERENCE = "#/$defs/";
/** The start of the name of every contract Ceyx owns. */
const CONTRACT_PREFIX = "ceyx.";
/** The prefix of the statics of the common forms. */
const FORM_PREFIX = "FORM";
/** The keyword that marks a value of Accipiter (CON-1.27), and its one form. */
const VALUES_KEYWORD = "x-ceyx-values";
const VALUES_FORM = "accipiter";
/** The class of the codes `x-ceyx-code` may give (CON-1.26). */
const INVALID_DOCUMENT = "`invalid_document`";
/** The common form `id`, whose type is `Identifier`. */
const IDENTIFIER_FORM = "id";
/** The common forms whose wrong `type` or broken `pattern` gives `CYX_CON_ID_INVALID`. */
const IDENTIFIER_FAILURE_FORMS = ["id", "draft_id"];
/** The one `$ref` `propertyNames` may hold. */
const IDENTIFIER_REFERENCE = "common.schema.json#/$defs/id";

/** The table of patterns of CON-1.26, as JSON gives them, each with the function that matches it. */
const PATTERNS = new Map([
  ["^[a-z][a-z0-9_]{1,63}$", "isIdentifier"],
  ["^(\\$[1-9][0-9]{0,3}|[a-z][a-z0-9_]{1,63})$", "isDraftIdentifier"],
  ["^sha256:[0-9a-f]{64}$", "isIdentity"],
  ["^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$", "isUuidVersion7"],
  ["^-?(0|[1-9][0-9]*)(\\.[0-9]+)?$", "isDecimal"],
  ["^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])$", "isDate"],
  [
    "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9](\\.[0-9]{1,9})?Z$",
    "isInstant",
  ],
  ["^[a-z]{2,3}(-[A-Z][a-z]{3})?(-([A-Z]{2}|[0-9]{3}))?$", "isLanguage"],
  ["^1\\.[0-9]+\\.[0-9]+$", "isContractVersionOfMajor1"],
  ["^(0|[1-9][0-9]*)\\.(0|[1-9][0-9]*)\\.(0|[1-9][0-9]*)$", "isVersion"],
  ["^CYX_[A-Z0-9_]*[A-Z0-9]$", "isErrorCode"],
]);

/** The values of `type`, each with the kind of node that has it. */
const TYPES = new Map([
  ["object", "object"],
  ["string", "text"],
  ["integer", "integer"],
  ["boolean", "boolean"],
  ["array", "list"],
]);

/** The keywords of a schema of a value, wherever it is. */
const VALUE_KEYWORDS = [
  "type", "properties", "additionalProperties", "propertyNames", "required", "const", "enum", "minLength",
  "minimum", "maximum", "maxLength", "maxItems", "items", "pattern", "oneOf", "allOf", "if", "then", "else",
  "dependentRequired", "minItems", "minProperties", "maxProperties", "x-ceyx-code",
];

/**
 * The integer keywords, each with its field in the schema table.
 * @type {[string, string][]}
 */
const NUMBER_KEYWORDS = [
  ["minLength", "minLength"],
  ["maxLength", "maxLength"],
  ["minimum", "minimum"],
  ["maximum", "maximum"],
  ["minItems", "minItems"],
  ["maxItems", "maxItems"],
  ["minProperties", "minProperties"],
  ["maxProperties", "maxProperties"],
];

/** Why a schema is refused: the JSON Pointer of the keyword and what is refused. */
class Refusal {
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
class Failure {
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
function inFile(file, step) {
  try {
    return step();
  } catch (error) {
    if (error instanceof Refusal) {
      throw new Failure(`${file}: ${error.pointer}: ${error.reason}`);
    }
    throw error;
  }
}

// ---------------------------------------------------------------------------------------------
// JSON helpers.

/**
 * The object `value`, when it is one.
 * @param {Json | undefined} value
 * @returns {JsonObject | undefined}
 */
function asObject(value) {
  return typeof value === "object" && value !== null && !Array.isArray(value) ? value : undefined;
}

/**
 * The list `value`, when it is one.
 * @param {Json | undefined} value
 * @returns {Json[] | undefined}
 */
function asList(value) {
  return Array.isArray(value) ? value : undefined;
}

/**
 * The objects of the list `value`; none when it is not a list.
 * @param {Json | undefined} value
 * @returns {JsonObject[]}
 */
function objectsOf(value) {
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
function asText(value) {
  return typeof value === "string" ? value : undefined;
}

/**
 * The entries of `object` in byte order of their names, as the Rust build reads them.
 * @param {JsonObject | undefined} object
 * @returns {[string, Json][]}
 */
function sortedEntries(object) {
  return object === undefined ? [] : Object.entries(object).sort(([left], [right]) => compareTexts(left, right));
}

/**
 * The order of two texts by their code units.
 * @param {string} left
 * @param {string} right
 */
function compareTexts(left, right) {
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
function strings(value) {
  return (asList(value) ?? []).flatMap((item) => (typeof item === "string" ? [item] : []));
}

/**
 * The pointer `pointer` followed by the step `name`, escaped as RFC 6901 says.
 * @param {string} pointer
 * @param {string} name
 */
function child(pointer, name) {
  return `${pointer}/${name.replaceAll("~", "~0").replaceAll("/", "~1")}`;
}

/**
 * Whether `value` is an integer from 0.
 * @param {Json | undefined} value
 */
function isCount(value) {
  return typeof value === "number" && Number.isInteger(value) && value >= 0;
}

// ---------------------------------------------------------------------------------------------
// The check of CON-1.26.

/**
 * What a schema may name outside itself.
 * @typedef {{ contracts: string[], schemas: string[], forms: Map<string, string>, codes: string[] }} Known
 */

/**
 * Where a schema object is, which decides the keywords it may hold.
 * @typedef {"root" | "form" | "inner" | "condition" | "when" | "whenProperty" | "branch" | "branchProperty" | "negation"} Place
 */

/**
 * Whether `keyword` may be written at `place`.
 * @param {Place} place
 * @param {string} keyword
 */
function allows(place, keyword) {
  switch (place) {
    case "root":
      return VALUE_KEYWORDS.includes(keyword) || ["$schema", "$id", "$defs", "title"].includes(keyword);
    case "form":
    case "inner":
      return VALUE_KEYWORDS.includes(keyword) || keyword === VALUES_KEYWORD;
    case "condition":
      return ["if", "then", "else"].includes(keyword);
    case "when":
      return ["required", "properties"].includes(keyword);
    case "whenProperty":
      return ["const", "enum"].includes(keyword);
    case "branch":
      return ["required", "not", "properties"].includes(keyword);
    case "branchProperty":
      return keyword === "pattern";
    case "negation":
      return keyword === "required";
  }
}

/**
 * Whether `place` is the schema of a value, whose `required` names its own properties.
 * @param {Place} place
 */
function isValuePlace(place) {
  return place === "root" || place === "form" || place === "inner";
}

/**
 * The schema of the file `file` whose text is `text`, or why it is refused (CON-1.26); `contract`
 * is the contract of the file, `undefined` for the common forms and the test schemas.
 * @param {string} text
 * @param {{ common: boolean, own: string | undefined }} file
 * @param {Known} known
 * @returns {JsonObject}
 */
function checkText(text, file, known) {
  /** @type {Json} */
  let schema;
  try {
    schema = JSON.parse(text);
  } catch (error) {
    throw new Refusal("", `the schema is not valid JSON: ${error instanceof Error ? error.message : ""}`);
  }
  const repeated = repeatedName(text);
  if (repeated !== undefined) {
    throw new Refusal(repeated, "a property name is repeated in its object");
  }
  const root = asObject(schema);
  if (root === undefined) {
    throw new Refusal("", "a schema is an object");
  }
  new Checker(file.common, file.own, known, root).schema(root, "", "root", []);
  return root;
}

/** The check of one file. */
class Checker {
  /**
   * @param {boolean} common whether the file is `common.schema.json`
   * @param {string | undefined} own the contract of the file, which names itself only by `#`
   * @param {Known} known what the schema may name outside itself
   * @param {JsonObject} root the whole schema, whose `$defs` a `$ref` may name
   */
  constructor(common, own, known, root) {
    this.common = common;
    this.own = own;
    this.known = known;
    this.root = root;
  }

  /**
   * Checks the schema `value` at `pointer`, written at `place`; `outer` are the properties of the
   * object an `if`, `then`, `else` or `not` speaks of.
   * @param {Json | undefined} value
   * @param {string} pointer
   * @param {Place} place
   * @param {string[]} outer
   */
  schema(value, pointer, place, outer) {
    const object = asObject(value);
    if (object === undefined) {
      throw new Refusal(pointer, "a schema is an object");
    }
    if (allows(place, VALUES_KEYWORD) && VALUES_KEYWORD in object && Object.keys(object).length > 1) {
      throw new Refusal(child(pointer, VALUES_KEYWORD), "`x-ceyx-values` stands alone in its schema");
    }
    if ("$ref" in object) {
      this.reference(object, pointer, place);
      return;
    }
    const fields = isValuePlace(place) ? this.fieldsOf(object) : outer;
    for (const [keyword, inner] of sortedEntries(object)) {
      const at = child(pointer, keyword);
      if (!allows(place, keyword)) {
        throw new Refusal(at, "a keyword the table of CON-1.26 does not accept here");
      }
      this.keyword(keyword, inner, at, place, fields);
    }
    requiredKeywords(object, pointer, place);
    combinations(object, pointer);
  }

  /**
   * The fields of the object schema `object`: its `properties`, and those of the `$defs` entries
   * its `then` and `else` name, the forms of a tagged choice.
   * @param {JsonObject} object
   * @returns {string[]}
   */
  fieldsOf(object) {
    /** @type {JsonObject[]} */
    const schemas = [object];
    const conditions = [...objectsOf(object.allOf), object];
    for (const condition of conditions) {
      for (const branch of [condition.then, condition.else]) {
        const target = asText(asObject(branch)?.$ref);
        const entry = target?.startsWith(LOCAL_REFERENCE)
          ? asObject(asObject(this.root.$defs)?.[target.slice(LOCAL_REFERENCE.length)])
          : undefined;
        if (entry !== undefined) {
          schemas.push(entry);
        }
      }
    }
    return schemas.flatMap((schema) => Object.keys(asObject(schema.properties) ?? {}));
  }

  /**
   * Checks a `$ref`: alone, to a schema that exists.
   * @param {JsonObject} object
   * @param {string} pointer
   * @param {Place} place
   */
  reference(object, pointer, place) {
    const at = child(pointer, "$ref");
    if (Object.keys(object).length !== 1) {
      throw new Refusal(at, "`$ref` is alone, with no other keyword");
    }
    if (place !== "form" && place !== "inner" && place !== "branch") {
      throw new Refusal(at, "`$ref` is not accepted here");
    }
    if (this.targetType(asText(object.$ref) ?? "") === undefined) {
      throw new Refusal(at, "`$ref` names a schema or a `$defs` entry that does not exist");
    }
  }

  /**
   * The `type` of the schema `target` names, or `undefined` when it names none that exists; a
   * schema without `type` has the empty type.
   * @param {string} target
   * @returns {string | undefined}
   */
  targetType(target) {
    if (target.startsWith(FORM_REFERENCE)) {
      return this.known.forms.get(target.slice(FORM_REFERENCE.length));
    }
    if (target.startsWith(LOCAL_REFERENCE)) {
      const defs = asObject(this.root.$defs);
      const name = target.slice(LOCAL_REFERENCE.length);
      const entry = defs !== undefined && Object.hasOwn(defs, name) ? defs[name] : undefined;
      return entry === undefined ? undefined : (asText(asObject(entry)?.type) ?? "");
    }
    if (target === "#") {
      return this.common ? undefined : "object";
    }
    if (!target.endsWith(SCHEMA_SUFFIX)) {
      return undefined;
    }
    const contract = target.slice(0, -SCHEMA_SUFFIX.length);
    const exists = this.known.schemas.includes(contract);
    return !this.common && exists && this.own !== contract ? "object" : undefined;
  }

  /**
   * Checks the keyword `keyword` of value `inner`, at `at`, in a schema at `place` whose fields
   * are `fields`.
   * @param {string} keyword
   * @param {Json} inner
   * @param {string} at
   * @param {Place} place
   * @param {string[]} fields
   */
  keyword(keyword, inner, at, place, fields) {
    const object = asObject(inner);
    const list = asList(inner);
    if (keyword === "$defs" && object !== undefined) {
      this.eachSchema(inner, at, "form", []);
    } else if (keyword === "properties") {
      this.properties(inner, at, place, fields);
    } else if (keyword === "additionalProperties" && object !== undefined) {
      this.schema(inner, at, "inner", []);
    } else if (keyword === "items") {
      this.schema(inner, at, "inner", []);
    } else if (keyword === "oneOf" && list !== undefined) {
      this.oneOf(list, at);
    } else if (keyword === "allOf" && list !== undefined) {
      this.eachSchema(inner, at, "condition", fields);
    } else if (keyword === "if") {
      this.schema(inner, at, "when", fields);
    } else if (keyword === "then" || keyword === "else") {
      this.schema(inner, at, "branch", fields);
    } else if (keyword === "not") {
      this.schema(inner, at, "negation", fields);
    } else if (!this.accepts(keyword, inner, place, fields)) {
      throw new Refusal(at, "a form of the keyword the table of CON-1.26 does not accept");
    }
  }

  /**
   * Whether the keyword `keyword`, which holds no schema, has a form the table accepts.
   * @param {string} keyword
   * @param {Json} inner
   * @param {Place} place
   * @param {string[]} fields
   */
  accepts(keyword, inner, place, fields) {
    switch (keyword) {
      case "$schema":
      case "$id":
      case "title":
        return typeof inner === "string";
      case "const":
        return typeof inner === "string" || typeof inner === "boolean";
      case "type":
        return typeof inner === "string" && TYPES.has(inner);
      case "additionalProperties":
        return inner === false;
      case "propertyNames":
        return isIdentifierNames(inner);
      case "required":
        return namesOf(inner, fields, place === "negation");
      case "enum":
        return (asList(inner)?.length ?? 0) > 0 && (asList(inner) ?? []).every((value) => typeof value === "string");
      case "minLength":
      case "maxLength":
      case "maxItems":
      case "minItems":
      case "minProperties":
      case "maxProperties":
        return isCount(inner);
      case "x-ceyx-code":
        return typeof inner === "string" && this.known.codes.includes(inner);
      case "minimum":
      case "maximum":
        return typeof inner === "number" && Number.isInteger(inner);
      case "pattern":
        return typeof inner === "string" && PATTERNS.has(inner);
      case "dependentRequired":
        return dependenciesValid(inner, fields);
      case VALUES_KEYWORD:
        return inner === VALUES_FORM;
      default:
        return false;
    }
  }

  /**
   * Checks `properties`: each a schema of the kind its place gives.
   * @param {Json} inner
   * @param {string} at
   * @param {Place} place
   * @param {string[]} fields
   */
  properties(inner, at, place, fields) {
    /** @type {Place} */
    let kind = "inner";
    if (place === "when") {
      kind = "whenProperty";
    } else if (place === "branch") {
      kind = "branchProperty";
    }
    const properties = asObject(inner);
    if (properties === undefined) {
      throw new Refusal(at, "`properties` is an object");
    }
    for (const [name, schema] of sortedEntries(properties)) {
      if (kind !== "inner" && !fields.includes(name)) {
        throw new Refusal(child(at, name), "a condition names a property of its object");
      }
      this.schema(schema, child(at, name), kind, fields);
    }
  }

  /**
   * Checks every schema of `inner`, an object for `$defs` or a list for `allOf`.
   * @param {Json} inner
   * @param {string} at
   * @param {Place} place
   * @param {string[]} fields
   */
  eachSchema(inner, at, place, fields) {
    const list = asList(inner);
    /** @type {[string, Json][]} */
    let schemas;
    if (list !== undefined && list.length > 0) {
      schemas = list.map((value, index) => [String(index), value]);
    } else if (asObject(inner) !== undefined) {
      schemas = sortedEntries(asObject(inner));
    } else {
      throw new Refusal(at, "a list or an object of schemas");
    }
    for (const [step, schema] of schemas) {
      this.schema(schema, child(at, step), place, fields);
    }
  }

  /**
   * Checks `oneOf`: schemas each of a different `type`.
   * @param {Json[]} alternatives
   * @param {string} at
   */
  oneOf(alternatives, at) {
    this.eachSchema(alternatives, at, "inner", []);
    /** @type {string[]} */
    const types = [];
    for (const alternative of alternatives) {
      const valueType = this.typeOf(asObject(alternative) ?? {});
      if (valueType === undefined || types.includes(valueType)) {
        throw new Refusal(at, "the schemas of `oneOf` are each of a different `type`");
      }
      types.push(valueType);
    }
  }

  /**
   * The `type` of `schema`, its own or that of the schema its `$ref` names.
   * @param {JsonObject} schema
   * @returns {string | undefined}
   */
  typeOf(schema) {
    const target = asText(schema.$ref);
    if (target === undefined) {
      return asText(schema.type);
    }
    const found = this.targetType(target);
    return found === "" ? undefined : found;
  }
}

/**
 * Refuses an object that lacks what its place needs.
 * @param {JsonObject} object
 * @param {string} pointer
 * @param {Place} place
 */
function requiredKeywords(object, pointer, place) {
  /** @param {string} keyword */
  const has = (keyword) => keyword in object;
  for (const keyword of ["then", "else"]) {
    if (has(keyword) && !has("if")) {
      throw new Refusal(child(pointer, keyword), "`then` and `else` go with `if`");
    }
  }
  /** @type {string | undefined} */
  let lacking;
  if (place === "condition" && (!has("if") || !(has("then") || has("else")))) {
    lacking = "an item of `allOf` holds `if` with `then`, `else` or both";
  } else if (place === "whenProperty" && !(has("const") || has("enum"))) {
    lacking = "a property of `if` holds `const` or `enum`";
  } else if (place === "negation" && !has("required")) {
    lacking = "`not` holds `required`";
  } else if ((place === "when" || place === "branch") && Object.keys(object).length === 0) {
    lacking = "`if`, `then` and `else` are not empty";
  }
  if (lacking !== undefined) {
    throw new Refusal(pointer, lacking);
  }
}

/**
 * Refuses keywords written without what they go with, or beside what they do not.
 * @param {JsonObject} object
 * @param {string} pointer
 */
function combinations(object, pointer) {
  mapForm(object, pointer);
  if ("oneOf" in object && Object.keys(object).length > 1) {
    throw new Refusal(child(pointer, "oneOf"), "`oneOf` is alone, with no other keyword");
  }
  const isObject = object.type === "object";
  for (const keyword of ["minProperties", "maxProperties"]) {
    if (keyword in object && !isObject) {
      throw new Refusal(child(pointer, keyword), "only on an object schema");
    }
  }
  const carries = object.additionalProperties === false || ["enum", "const", "maxItems"].some((keyword) => keyword in object);
  if ("x-ceyx-code" in object && !carries) {
    throw new Refusal(
      child(pointer, "x-ceyx-code"),
      "`x-ceyx-code` goes with `enum`, `const`, `additionalProperties` `false` or `maxItems`",
    );
  }
}

/**
 * Whether `inner` is the one accepted form of `propertyNames`: a `$ref` alone to the form `id`.
 * @param {Json} inner
 */
function isIdentifierNames(inner) {
  const names = asObject(inner);
  return names !== undefined && Object.keys(names).length === 1 && names.$ref === IDENTIFIER_REFERENCE;
}

/**
 * Refuses a map that is not whole.
 * @param {JsonObject} object
 * @param {string} pointer
 */
function mapForm(object, pointer) {
  const entries = asObject(object.additionalProperties) !== undefined;
  if ("propertyNames" in object && !entries) {
    throw new Refusal(child(pointer, "propertyNames"), "`propertyNames` goes with an `additionalProperties` schema");
  }
  const isObject = object.type === "object";
  const beside = ["properties", "required", "dependentRequired", "allOf"].some((keyword) => keyword in object);
  if (entries && (!("propertyNames" in object) || !isObject || beside)) {
    throw new Refusal(
      child(pointer, "additionalProperties"),
      "an `additionalProperties` schema is a map: in an object schema with `propertyNames` and without `properties`, `required`, `dependentRequired` or `allOf`",
    );
  }
}

/**
 * Whether `inner` is a list of names of `fields`, of exactly one name when `one`.
 * @param {Json} inner
 * @param {string[]} fields
 * @param {boolean} one
 */
function namesOf(inner, fields, one) {
  const names = asList(inner);
  return (
    names !== undefined &&
    (!one || names.length === 1) &&
    names.every((name) => typeof name === "string" && fields.includes(name))
  );
}

/**
 * Whether `inner` maps names of `fields` to lists of names of `fields`.
 * @param {Json} inner
 * @param {string[]} fields
 */
function dependenciesValid(inner, fields) {
  const dependencies = asObject(inner);
  return (
    dependencies !== undefined &&
    Object.entries(dependencies).every(([name, needed]) => fields.includes(name) && namesOf(needed, fields, false))
  );
}

/**
 * The JSON Pointer of the first property name of `text` repeated in its object, or `undefined`.
 * `text` is valid JSON. `JSON.parse` would silently keep the last value of a repeated name.
 * @param {string} text
 * @returns {string | undefined}
 */
function repeatedName(text) {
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
          const outer = frames.slice(0, -1).reduce(
            (pointer, open) => child(pointer, open.kind === "object" ? open.current : String(open.index)),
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
function stringEnd(text, start) {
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
function limitIdentifiers(schema, field, pointer) {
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
function isIdentifier(text) {
  if (text.length < 2 || text.length > 64 || !/[a-z]/.test(text.charAt(0))) {
    return false;
  }
  return [...text].every((character) => /[a-z0-9_]/.test(character));
}

// ---------------------------------------------------------------------------------------------
// References and names.

/**
 * What a `$ref` the check accepted names.
 * @param {string} target
 * @returns {{ kind: "form" | "local" | "contract", name: string } | { kind: "itself" }}
 */
function targetOf(target) {
  if (target.startsWith(FORM_REFERENCE)) {
    return { kind: "form", name: target.slice(FORM_REFERENCE.length) };
  }
  if (target.startsWith(LOCAL_REFERENCE)) {
    return { kind: "local", name: target.slice(LOCAL_REFERENCE.length) };
  }
  if (target === "#") {
    return { kind: "itself" };
  }
  return { kind: "contract", name: target.endsWith(SCHEMA_SUFFIX) ? target.slice(0, -SCHEMA_SUFFIX.length) : target };
}

/**
 * `name` in upper case, with every character that is not a letter or a digit as `_`.
 * @param {string} name
 */
function upperName(name) {
  return [...name].map((character) => (/[A-Za-z0-9]/.test(character) ? character.toUpperCase() : "_")).join("");
}

/**
 * The static of the entry `name` of the `$defs` of the schema whose statics start with `prefix`.
 * @param {string} prefix
 * @param {string} name
 */
function entryStatic(prefix, name) {
  return `${prefix}_${upperName(name)}`;
}

/**
 * The short name of the contract `contract`: `step` for `ceyx.step`.
 * @param {string} contract
 */
function shortName(contract) {
  return contract.startsWith(CONTRACT_PREFIX) ? contract.slice(CONTRACT_PREFIX.length) : contract;
}

/**
 * The start of the statics of the contract `contract`, such as `STEP` for `ceyx.step`.
 * @param {string} contract
 */
function contractUpper(contract) {
  return upperName(shortName(contract));
}

/**
 * `text` in PascalCase: each run of letters and digits with its first letter in upper case.
 * @param {string} text
 */
function pascalCase(text) {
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
function snakeCase(name) {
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
function reachedEntries(schema, prefix) {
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
function collectTargets(schema, prefix) {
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
function holdsKeyword(schema, keyword) {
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
class Names {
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
    const items = { type: [name], functions: [reader], typeAndFunctions: [name, reader] }[generated];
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

// ---------------------------------------------------------------------------------------------
// The TypeScript modules.

/** The modules of the browser application the generated modules import, from the folder `browser/`. */
const SOURCE = {
  check: "src/contracts/schema/check",
  convert: "src/contracts/schema/convert",
  schema: "src/contracts/schema/schema",
  patterns: "src/contracts/schema/patterns",
  read: "src/contracts/document/read",
  tree: "src/contracts/document/tree",
  identifier: "src/contracts/document/identifier",
  accipiter: "src/contracts/document/accipiter-value",
  contractName: "src/contracts/document/contract-name",
};

/** The first line of every generated module. */
const GENERATED_HEADER =
  "// Generated by browser/scripts/generate-contracts.mjs from the schemas of contracts/schemas/ (CON-1.11). Do not edit.";

/**
 * The text `text` inside a documentation comment, which cannot close it.
 * @param {string} text
 */
function documented(text) {
  return `/** ${text.replaceAll("*/", "*\\/")} */`;
}

/** One generated TypeScript module: its imports and its items, in the order they are written. */
class Module {
  /** @param {string} path the path of the module inside the output, such as `step.ts` */
  constructor(path) {
    this.path = path;
    /** @type {Map<string, Map<string, boolean>>} the names each specifier gives, each with whether it is a type */
    this.imports = new Map();
    /** @type {string[]} */
    this.items = [];
  }

  /**
   * Imports `name` from the module `from`: a path from `browser/` (`src/…`) or a generated module
   * (`step`), and answers `name`.
   * @param {string} from
   * @param {string} name
   * @param {boolean} [typeOnly]
   */
  use(from, name, typeOnly = false) {
    const specifier = this.specifier(from);
    if (specifier === undefined) {
      return name;
    }
    const names = this.imports.get(specifier) ?? new Map();
    names.set(name, (names.get(name) ?? true) && typeOnly);
    this.imports.set(specifier, names);
    return name;
  }

  /**
   * The specifier of `from` in this module, or `undefined` when it is this module.
   * @param {string} from
   */
  specifier(from) {
    const depth = this.path.split("/").length - 1;
    const up = "../".repeat(depth);
    if (from.startsWith("src/")) {
      return `${up}../../${from}`;
    }
    if (`${from}.ts` === this.path) {
      return undefined;
    }
    return depth === 0 ? `./${from}` : `${up}${from}`;
  }

  /** @param {string} item */
  push(item) {
    this.items.push(item);
  }

  /** The text of the module. */
  text() {
    const imports = [...this.imports.entries()]
      .sort(([left], [right]) => compareTexts(left, right))
      .map(([specifier, names]) => {
        const sorted = [...names.entries()].sort(([left], [right]) => compareTexts(left, right));
        if (sorted.every(([, typeOnly]) => typeOnly)) {
          return `import type { ${sorted.map(([name]) => name).join(", ")} } from ${JSON.stringify(specifier)};`;
        }
        const listed = sorted.map(([name, typeOnly]) => (typeOnly ? `type ${name}` : name)).join(", ");
        return `import { ${listed} } from ${JSON.stringify(specifier)};`;
      });
    const head = imports.length === 0 ? [GENERATED_HEADER] : [GENERATED_HEADER, "", ...imports];
    return `${[...head, "", ...this.items].join("\n").trimEnd()}\n`;
  }
}

/**
 * The generated module of the contract `contract`: `step` for `ceyx.step`.
 * @param {string} contract
 */
function contractModule(contract) {
  return shortName(contract);
}

/** The schema tables of one schema file, written into its module. */
class Statics {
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
    this.module.push(`${documented(documentation)}\nexport const ${name}: ${type} = ${this.literal(schema, failure)};\n`);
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
      const entries = sortedEntries(properties).map(([name, schema]) => `[${JSON.stringify(name)}, ${this.reference(schema)}]`);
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
      const entries = sortedEntries(dependencies).map(([name, needed]) => `[${JSON.stringify(name)}, ${texts(strings(needed))}]`);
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
      ([name, property]) => `[${JSON.stringify(name)}, ${closedList(asObject(property) ?? {}) ?? "{ texts: [] }"}]`,
    );
    const branches = [
      ["then", object.then],
      ["otherwise", object.else],
    ].flatMap(([key, branch]) => (branch === undefined ? [] : [`${String(key)}: ${this.branch(asObject(branch) ?? {})}`]));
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
function conditionsOf(object) {
  const conditions = objectsOf(object.allOf);
  return "if" in object ? [...conditions, object] : conditions;
}

/**
 * The value of `const` or `enum` in a schema table, or `undefined` when there is none.
 * @param {JsonObject} object
 */
function closedList(object) {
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
function texts(values) {
  return `[${values.map((value) => JSON.stringify(value)).join(", ")}]`;
}

/**
 * The TypeScript type of a schema and the converter of a checked node to it.
 * @typedef {{ name: string, reader: string }} TsType
 */

/**
 * One field of a generated interface.
 * @typedef {{ name: string, documentation: string, type: TsType, optional: boolean }} Field
 */

/** The types of one schema file, written as they are found, as the Rust build names them. */
class Types {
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
    return pointer === "" ? `The whole document of \`${this.name}\`.` : `\`${this.name}\` at \`${pointer}\`.`;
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
      return this.source(SOURCE.accipiter, "AccipiterValue", "convertAccipiterValue");
    }
    const target = asText(object.$ref);
    if (target !== undefined) {
      return this.reference(target);
    }
    if (typeof object.const === "boolean") {
      return this.source(undefined, "boolean", "convertBoolean");
    }
    const alternatives = asList(object.oneOf);
    if (alternatives !== undefined) {
      return this.oneOf(object, alternatives, name, pointer);
    }
    const closed = typeof object.const === "string" ? [object.const] : strings(object.enum);
    if (closed.length > 0) {
      return this.closed(object, closed, name, pointer);
    }
    switch (asText(object.type)) {
      case "object":
        return asObject(object.additionalProperties) === undefined
          ? this.structure(object, name, name, pointer)
          : this.map(object.additionalProperties ?? {}, name, pointer);
      case "array":
        return this.list(object, name, pointer);
      case "string":
        return this.source(undefined, "string", "convertText");
      case "integer":
        return this.source(undefined, "number", "convertInteger");
      case "boolean":
        return this.source(undefined, "boolean", "convertBoolean");
      default:
        return this.source(SOURCE.tree, "Node", "convertNode");
    }
  }

  /**
   * The type `name`, imported from `from` unless it is a type of the language, whose converter
   * `reader` comes from the conversions of `src/contracts/schema/convert`.
   * @param {string | undefined} from
   * @param {string} name
   * @param {string} reader
   * @returns {TsType}
   */
  source(from, name, reader) {
    return {
      name: from === undefined ? name : this.module.use(from, name, true),
      reader: this.module.use(SOURCE.convert, reader),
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
    return { name, reader: `closed${name}` };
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
      return { name: this.rootType, reader: `convert${this.rootType}` };
    }
    const module = contractModule(named.name);
    const type = `${pascalCase(shortName(named.name))}Document`;
    return { name: this.module.use(module, type, true), reader: this.module.use(module, `convert${type}`) };
  }

  /**
   * The type of the common form `form`: `Identifier` for `id`, `number` for an integer, its type
   * of `forms.ts` for a string.
   * @param {string} form
   * @returns {TsType}
   */
  formType(form) {
    if (form === IDENTIFIER_FORM) {
      return this.source(SOURCE.identifier, "Identifier", "convertIdentifier");
    }
    const type = asText(asObject(this.forms[form])?.type);
    if (type === "integer") {
      return this.source(undefined, "number", "convertInteger");
    }
    if (type === "string") {
      return { name: this.module.use("forms", pascalCase(form), true), reader: this.module.use(SOURCE.convert, "convertText") };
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
    this.entries.set(entry, { name, reader: `convert${name}` });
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
    const choice = this.choice(object, name, pointer);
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
    return { name, reader: `convert${name}` };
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
      (field) => `  ${documented(field.documentation)}\n  readonly ${JSON.stringify(field.name)}${field.optional ? "?" : ""}: ${field.type.name};`,
    );
    if (kept) {
      const objectNode = this.module.use(SOURCE.tree, "ObjectNode", true);
      members.push(
        `  ${documented("The whole object as it was read, with the fields the schema does not name (CON-1.26).")}\n  readonly asRead: ${objectNode};`,
      );
    }
    const objectOf = this.module.use(SOURCE.convert, "objectOf");
    const lines = [`  const object = ${objectOf}(node);`, "  if (object === undefined) {", "    return undefined;", "  }"];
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

  /**
   * The list of the array schema `object`, whose items are named `<name>Item`.
   * @param {JsonObject} object
   * @param {string} name
   * @param {string} pointer
   * @returns {TsType}
   */
  list(object, name, pointer) {
    const item = this.typeOf(object.items ?? {}, `${name}Item`, `${pointer}/items`);
    this.names.claim(name, pointer, "functions");
    const node = this.module.use(SOURCE.tree, "Node", true);
    const convert = this.module.use(SOURCE.convert, "convertList");
    this.module.push(
      `${documented(`The list \`${this.name}\` at \`${pointer}\`.`)}\nexport type ${name} = ReadonlyArray<${item.name}>;\n\n` +
        `${documented(`The \`${name}\` of a checked node.`)}\nfunction convert${name}(node: ${node}): ${name} | undefined {\n` +
        `  return ${convert}(node, ${item.reader});\n}\n`,
    );
    return { name, reader: `convert${name}` };
  }

  /**
   * The map whose entries are of the schema `entries`, named `<name>Entry`.
   * @param {Json} entries
   * @param {string} name
   * @param {string} pointer
   * @returns {TsType}
   */
  map(entries, name, pointer) {
    const entry = this.typeOf(entries, `${name}Entry`, `${pointer}/additionalProperties`);
    this.names.claim(name, pointer, "functions");
    const node = this.module.use(SOURCE.tree, "Node", true);
    const convert = this.module.use(SOURCE.convert, "convertMap");
    this.module.push(
      `${documented(`The map \`${this.name}\` at \`${pointer}\`, by identifier.`)}\nexport type ${name} = ReadonlyMap<string, ${entry.name}>;\n\n` +
        `${documented(`The \`${name}\` of a checked node.`)}\nfunction convert${name}(node: ${node}): ${name} | undefined {\n` +
        `  return ${convert}(node, ${entry.reader});\n}\n`,
    );
    return { name, reader: `convert${name}` };
  }

  /**
   * The union of `oneOf`: one member per alternative, named after its type.
   * @param {JsonObject} schema
   * @param {Json[]} alternatives
   * @param {string} name
   * @param {string} pointer
   * @returns {TsType}
   */
  oneOf(schema, alternatives, name, pointer) {
    /** @type {{ variant: string, kind: string, documentation: string, type: TsType }[]} */
    const variants = alternatives.map((alternative, index) => {
      const valueType = this.typeName(asObject(alternative) ?? {}) ?? "";
      const at = `${pointer}/oneOf/${String(index)}`;
      return {
        variant: variantOfType(valueType),
        kind: TYPES.get(valueType) ?? "text",
        documentation: this.documentation(asObject(alternative) ?? {}, at),
        type: this.typeOf(alternative, `${name}${variantOfType(valueType)}`, at),
      };
    });
    this.names.claim(name, pointer, "typeAndFunctions");
    const node = this.module.use(SOURCE.tree, "Node", true);
    const members = variants.map(
      (variant) => `  | { readonly kind: ${JSON.stringify(variant.variant)}; readonly value: ${variant.type.name} }`,
    );
    const cases = variants.map(
      (variant) =>
        `    case ${JSON.stringify(variant.kind)}: {\n      const value = ${variant.type.reader}(node);\n` +
        `      return value === undefined ? undefined : { kind: ${JSON.stringify(variant.variant)}, value };\n    }`,
    );
    this.module.push(
      `${documented(this.documentation(schema, pointer))}\nexport type ${name} =\n${members.join("\n")};\n\n` +
        `${documented(`The \`${name}\` of a checked node.`)}\nfunction convert${name}(node: ${node}): ${name} | undefined {\n` +
        `  switch (node.kind) {\n${cases.join("\n")}\n    default:\n      return undefined;\n  }\n}\n`,
    );
    return { name, reader: `convert${name}` };
  }

  /**
   * The `type` of `schema`, its own or that of the schema its `$ref` names.
   * @param {JsonObject} schema
   * @returns {string | undefined}
   */
  typeName(schema) {
    const target = asText(schema.$ref);
    if (target === undefined) {
      return asText(schema.type);
    }
    const named = targetOf(target);
    if (named.kind === "form") {
      return asText(asObject(this.forms[named.name])?.type);
    }
    if (named.kind === "local") {
      return asText(asObject(asObject(this.root.$defs)?.[named.name])?.type);
    }
    return "object";
  }

  /**
   * The union of a tagged choice, when the object schema `object` is one: no `properties` of its
   * own and one `if` whose `then` and `else` are each a `$ref`.
   * @param {JsonObject} object
   * @param {string} name
   * @param {string} pointer
   * @returns {TsType | undefined}
   */
  choice(object, name, pointer) {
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
      documentation: `\`${this.name}\` at \`${pointer}\`, by its \`${branch ?? ""}\`.`,
      type: this.reference(target ?? ""),
    }));
    this.names.claim(name, pointer, "typeAndFunctions");
    const conditionStatic = `${upperName(snakeCase(name))}_CHOICE`;
    const conditionType = this.module.use(SOURCE.schema, "Condition", true);
    const holds = this.module.use(SOURCE.check, "holds");
    const node = this.module.use(SOURCE.tree, "Node", true);
    const members = variants.map(
      (variant) => `  | { readonly kind: ${JSON.stringify(variant.variant)}; readonly value: ${variant.type.name} }`,
    );
    const [first, second] = variants.map(
      (variant) =>
        `const value = ${variant.type.reader}(node);\n    return value === undefined ? undefined : { kind: ${JSON.stringify(variant.variant)}, value };`,
    );
    this.module.push(
      `${documented(this.documentation(object, pointer))}\nexport type ${name} =\n${members.join("\n")};\n\n` +
        `${documented(`The condition that chooses the form of a \`${name}\`.`)}\nconst ${conditionStatic}: ${conditionType} = ${this.statics.condition(condition)};\n\n` +
        `${documented(`The \`${name}\` of a checked node.`)}\nfunction convert${name}(node: ${node}): ${name} | undefined {\n` +
        `  if (${holds}(${conditionStatic}, node)) {\n    ${first ?? ""}\n  }\n  {\n    ${second ?? ""}\n  }\n}\n`,
    );
    return { name, reader: `convert${name}` };
  }
}

/**
 * The member of a choice whose branch is a `$ref` to `target`.
 * @param {string} target
 */
function variantOfTarget(target) {
  const named = targetOf(target);
  return named.kind === "itself" ? "Itself" : pascalCase(named.name);
}

/**
 * The member of a `oneOf` alternative of the `type` `valueType`.
 * @param {string} valueType
 */
function variantOfType(valueType) {
  return { object: "Object", integer: "Integer", boolean: "Boolean", array: "List" }[valueType] ?? "Text";
}

// ---------------------------------------------------------------------------------------------
// The places marked as values of Accipiter (CON-1.27).

/** The marked places of one schema file, written into its module. */
class Marks {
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
    this.write(`${this.upper}_MARKS`, `The places the schema of \`${name}\` marks (CON-1.27).`, schema);
    for (const entry of reachedEntries(schema, LOCAL_REFERENCE)) {
      const documentation = `The places the entry \`${entry}\` of the \`$defs\` of \`${name}\` marks (CON-1.27).`;
      this.write(`${entryStatic(this.prefix, entry)}_MARKS`, documentation, asObject(asObject(schema.$defs)?.[entry]) ?? {});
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
    this.module.push(`${documented(documentation)}\nexport const ${name}: ${type} = ${this.literal(schema)};\n`);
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
    const also = [...(asList(object.oneOf) ?? []), ...branches].flatMap((alternative) => this.reference(alternative ?? {}) ?? []);
    const fields = [`marked: ${String(VALUES_KEYWORD in object)}`, `properties: [${properties.join(", ")}]`];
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
    return this.holding.has(named.name) ? `() => ${this.module.use("marks", `${contractUpper(named.name)}_MARKS`)}` : undefined;
  }
}

/**
 * The names of the schemas of `schemas` that hold `x-ceyx-values`, themselves or through a
 * contract they name, of `named` or of `schemas` itself.
 * @param {[string, JsonObject][]} schemas the name of each schema and the schema
 * @param {Set<string>} named
 * @returns {Set<string>}
 */
function holdingValues(schemas, named) {
  const holding = new Set(schemas.filter(([, schema]) => holdsKeyword(schema, VALUES_KEYWORD)).map(([name]) => name));
  for (;;) {
    const found = schemas
      .filter(([name, schema]) => {
        const reaches = collectTargets(schema, "").some((target) => {
          const reached = targetOf(target);
          return reached.kind === "contract" && (named.has(reached.name) || holding.has(reached.name));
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

// ---------------------------------------------------------------------------------------------
// The generation.

/**
 * The text of the file at `path`.
 * @param {URL} path
 */
function read(path) {
  try {
    return files.readFileSync(path, "utf8");
  } catch (error) {
    throw new Failure(`${path.pathname}: : ${error instanceof Error ? error.message : ""}`);
  }
}

/**
 * The names of the schema files of the folder `folder`, in byte order.
 * @param {URL} folder
 */
function schemaFiles(folder) {
  try {
    return files.readdirSync(folder).filter((name) => name.endsWith(SCHEMA_SUFFIX)).sort(compareTexts);
  } catch (error) {
    throw new Failure(`${folder.pathname}: : ${error instanceof Error ? error.message : ""}`);
  }
}

/**
 * What a schema may name outside itself, read from the repository.
 * @param {string[]} schemaNames the schema files of `contracts/schemas/`
 * @returns {Known}
 */
function knownOf(schemaNames) {
  const contracts = [...read(CONTRACT_NAMES).matchAll(/^ {2}"(ceyx\.[a-z_]+)",$/gm)].flatMap((match) => match[1] ?? []);
  const codes = read(REGISTRY)
    .split("\n")
    .filter((line) => line.startsWith("| `CYX_"))
    .flatMap((line) => {
      const cells = line.split("|").map((cell) => cell.trim());
      return cells[2] === INVALID_DOCUMENT ? [(cells[1] ?? "").replaceAll("`", "")] : [];
    });
  const schemas = schemaNames.map((name) => name.slice(0, -SCHEMA_SUFFIX.length));
  return { contracts, schemas, forms: new Map(), codes };
}

/**
 * The test schemas the arguments name: each file, and each schema file of each folder, sorted by
 * their names, as (file name, address).
 * @param {string[]} arguments_
 * @returns {[string, URL][]}
 */
function sampleFiles(arguments_) {
  /** @type {[string, URL][]} */
  const found = [];
  for (const argument of arguments_) {
    const address = urls.pathToFileURL(paths.resolve(process.cwd(), argument));
    if (files.existsSync(address) && files.statSync(address).isDirectory()) {
      const folder = new URL(`${address.href}/`);
      found.push(...schemaFiles(folder).map((name) => /** @type {[string, URL]} */ ([name, new URL(name, folder)])));
    } else {
      found.push([address.pathname.split("/").at(-1) ?? argument, address]);
    }
  }
  found.sort(([left], [right]) => compareTexts(left, right));
  found.forEach(([name], index) => {
    if (index > 0 && found[index - 1]?.[0] === name) {
      throw new Failure(`${name}: : two test schemas have this name`);
    }
  });
  return found;
}

/**
 * The module `forms.ts`: the schema table and the type of each common form.
 * @param {JsonObject} forms
 */
function writeForms(forms) {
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
function writeSchema(module, source) {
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
function writeContract(contract, schema, forms) {
  const module = new Module(`${contractModule(contract)}.ts`);
  const base = pascalCase(shortName(contract));
  const { own, root } = writeSchema(module, { name: contract, base, upper: contractUpper(contract), schema, forms });
  const document = module.use(SOURCE.read, "ReadDocument", true);
  const reading = module.use(SOURCE.check, "Reading", true);
  const readTree = module.use(SOURCE.check, "readTree");
  module.push(
    `${documented(`Reads a document of \`${contract}\` with its schema (CON-1.2, CON-1.26), on a document strict reading without a schema accepted.`)}\n` +
      `export function read${base}(document: ${document}): ${reading}<${root}> {\n` +
      `  return ${readTree}(document.tree, (place) => document.positionOf(place), ${own}, convert${root});\n}\n`,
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
function writeSample(name, schema, forms, values) {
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
      `  return ${readTree}(tree, positionOf, ${own}, convert${root});\n}\n`,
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
function writeMarks(contracts, holding) {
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
function writeIndex(contracts) {
  const module = new Module("index.ts");
  const document = module.use(SOURCE.read, "ReadDocument", true);
  const reading = module.use(SOURCE.check, "Reading", true);
  const members = [];
  const cases = [];
  for (const contract of contracts) {
    const base = pascalCase(shortName(contract));
    const type = module.use(contractModule(contract), `${base}Document`, true);
    const reader = module.use(contractModule(contract), `read${base}`);
    const name = JSON.stringify(contract);
    members.push(`  | { readonly contract: ${name}; readonly value: ${type} }`);
    cases.push(`    case ${name}:\n      return tagged(${reader}(document), (value) => ({ contract: ${name}, value }));`);
  }
  module.push(
    `${documented("A document read with the schema of its contract: the contract and its typed value.")}\n` +
      `export type TypedContract =\n${members.join("\n")};\n\n` +
      `${documented("Reads `document` with the schema of its contract (CON-1.26): `undefined` when its contract has no schema.")}\n` +
      `export function readGenerated(document: ${document}): ${reading}<TypedContract> | undefined {\n` +
      `  switch (document.contract) {\n${cases.join("\n")}\n    default:\n      return undefined;\n  }\n}\n\n` +
      `${documented("The reading `reading` with its value tagged by `tag`.")}\n` +
      `function tagged<T>(reading: ${reading}<T>, tag: (value: T) => TypedContract): ${reading}<TypedContract> {\n` +
      "  return reading.ok ? { ok: true, value: tag(reading.value) } : reading;\n}\n",
  );
  return module;
}

/**
 * Every generated module, from the schemas of the repository and the test schemas `arguments_`.
 * @param {string[]} arguments_
 * @returns {Module[]}
 */
function generate(arguments_) {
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

/**
 * Writes `modules` into the output: a file whose bytes change is written to a new file then
 * renamed over the old one, a file whose bytes do not change is left as it is, and every other
 * `.ts` file of the output is removed.
 * @param {Module[]} modules
 */
function writeModules(modules) {
  files.mkdirSync(new URL(`${SAMPLES}/`, OUTPUT), { recursive: true });
  const written = new Set(modules.map((module) => module.path));
  for (const module of modules) {
    const target = new URL(module.path, OUTPUT);
    const text = module.text();
    if (files.existsSync(target) && files.readFileSync(target, "utf8") === text) {
      continue;
    }
    const temporary = new URL(`${module.path}.new`, OUTPUT);
    files.writeFileSync(temporary, text);
    files.renameSync(temporary, target);
  }
  for (const folder of ["", `${SAMPLES}/`]) {
    for (const name of files.readdirSync(new URL(folder, OUTPUT))) {
      if (name.endsWith(".ts") && !written.has(`${folder}${name}`)) {
        files.rmSync(new URL(`${folder}${name}`, OUTPUT));
      }
    }
  }
}

try {
  writeModules(generate(process.argv.slice(2)));
} catch (error) {
  if (!(error instanceof Failure)) {
    throw error;
  }
  process.stderr.write(`${error.line}\n`);
  process.exitCode = 1;
}
