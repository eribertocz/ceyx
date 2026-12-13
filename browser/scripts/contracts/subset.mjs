// @ts-check
/**
 * The closed subset of JSON Schema of CON-1.26: the keywords, where each may be written and what it goes with, and the table of patterns.
 */

import { Refusal, asList, asObject, child } from "./json.mjs";

/**
 * @typedef {import("./json.mjs").Json} Json
 * @typedef {import("./json.mjs").JsonObject} JsonObject
 */

/**
 * What a schema may name outside itself.
 * @typedef {{ contracts: string[], schemas: string[], forms: Map<string, string>, codes: string[] }} Known
 */

/**
 * Where a schema object is, which decides the keywords it may hold.
 * @typedef {"root" | "form" | "inner" | "condition" | "when" | "whenProperty" | "branch" | "branchProperty" | "negation"} Place
 */
/** The file of the common forms (CON-1.23). */
export const COMMON_FILE = "common.schema.json";

/** The end of the name of every schema file. */
export const SCHEMA_SUFFIX = ".schema.json";

/** The start of a `$ref` to a common form. */
export const FORM_REFERENCE = "common.schema.json#/$defs/";

/** The start of a `$ref` to an entry of the `$defs` of the same schema. */
export const LOCAL_REFERENCE = "#/$defs/";

/** The start of the name of every contract Ceyx owns. */
export const CONTRACT_PREFIX = "ceyx.";

/** The prefix of the statics of the common forms. */
export const FORM_PREFIX = "FORM";

/** The keyword that marks a value of Accipiter (CON-1.27), and its one form. */
export const VALUES_KEYWORD = "x-ceyx-values";

export const VALUES_FORM = "accipiter";

/** The class of the codes `x-ceyx-code` may give (CON-1.26). */
export const INVALID_DOCUMENT = "`invalid_document`";

/** The common form `id`, whose type is `Identifier`. */
export const IDENTIFIER_FORM = "id";

/** The common forms whose wrong `type` or broken `pattern` gives `CYX_CON_ID_INVALID`. */
export const IDENTIFIER_FAILURE_FORMS = ["id", "draft_id"];

/** The one `$ref` `propertyNames` may hold. */
export const IDENTIFIER_REFERENCE = "common.schema.json#/$defs/id";

/** The table of patterns of CON-1.26, as JSON gives them, each with the function that matches it. */
export const PATTERNS = new Map([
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
  ["^[0-9a-f]{64}$", "isSha256Hex"],
  ["^#[0-9a-f]{6}$", "isColor"],
  ["^/brand/[0-9a-f]{64}$", "isBrandPath"],
]);

/** The values of `type`, each with the kind of node that has it. */
export const TYPES = new Map([
  ["object", "object"],
  ["string", "text"],
  ["integer", "integer"],
  ["boolean", "boolean"],
  ["array", "list"],
]);

/** The keywords of a schema of a value, wherever it is. */
export const VALUE_KEYWORDS = [
  "type",
  "properties",
  "additionalProperties",
  "propertyNames",
  "required",
  "const",
  "enum",
  "minLength",
  "minimum",
  "maximum",
  "maxLength",
  "maxItems",
  "items",
  "pattern",
  "oneOf",
  "allOf",
  "if",
  "then",
  "else",
  "dependentRequired",
  "minItems",
  "minProperties",
  "maxProperties",
  "x-ceyx-code",
];

/**
 * The integer keywords, each with its field in the schema table.
 * @type {[string, string][]}
 */
export const NUMBER_KEYWORDS = [
  ["minLength", "minLength"],
  ["maxLength", "maxLength"],
  ["minimum", "minimum"],
  ["maximum", "maximum"],
  ["minItems", "minItems"],
  ["maxItems", "maxItems"],
  ["minProperties", "minProperties"],
  ["maxProperties", "maxProperties"],
];

/**
 * Whether `keyword` may be written at `place`.
 * @param {Place} place
 * @param {string} keyword
 */
export function allows(place, keyword) {
  switch (place) {
    case "root":
      return (
        VALUE_KEYWORDS.includes(keyword) || ["$schema", "$id", "$defs", "title"].includes(keyword)
      );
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
export function isValuePlace(place) {
  return place === "root" || place === "form" || place === "inner";
}

/**
 * Refuses an object that lacks what its place needs.
 * @param {JsonObject} object
 * @param {string} pointer
 * @param {Place} place
 */
export function requiredKeywords(object, pointer, place) {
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
export function combinations(object, pointer) {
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
  const carries =
    object.additionalProperties === false ||
    ["enum", "const", "maxItems"].some((keyword) => keyword in object);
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
export function isIdentifierNames(inner) {
  const names = asObject(inner);
  return (
    names !== undefined && Object.keys(names).length === 1 && names.$ref === IDENTIFIER_REFERENCE
  );
}

/**
 * Refuses a map that is not whole.
 * @param {JsonObject} object
 * @param {string} pointer
 */
export function mapForm(object, pointer) {
  const entries = asObject(object.additionalProperties) !== undefined;
  if ("propertyNames" in object && !entries) {
    throw new Refusal(
      child(pointer, "propertyNames"),
      "`propertyNames` goes with an `additionalProperties` schema",
    );
  }
  const isObject = object.type === "object";
  const beside = ["properties", "required", "dependentRequired", "allOf"].some(
    (keyword) => keyword in object,
  );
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
export function namesOf(inner, fields, one) {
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
export function dependenciesValid(inner, fields) {
  const dependencies = asObject(inner);
  return (
    dependencies !== undefined &&
    Object.entries(dependencies).every(
      ([name, needed]) => fields.includes(name) && namesOf(needed, fields, false),
    )
  );
}
