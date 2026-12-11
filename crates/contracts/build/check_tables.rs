//! The tables of the check of CON-1.26: the patterns, the types, the keywords, where each
//! keyword may be written and what it goes with.

use serde_json::{Map, Value};

use super::{Refusal, child, refuse};

/// The table of patterns of CON-1.26, as JSON gives them, each with the function of
/// `crate::document::patterns` that matches it.
pub const PATTERNS: [(&str, &str); 10] = [
    ("^[a-z][a-z0-9_]{1,63}$", "is_identifier"),
    ("^sha256:[0-9a-f]{64}$", "is_identity"),
    (
        "^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$",
        "is_uuid_version_7",
    ),
    ("^-?(0|[1-9][0-9]*)(\\.[0-9]+)?$", "is_decimal"),
    (
        "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])$",
        "is_date",
    ),
    (
        "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9](\\.[0-9]{1,9})?Z$",
        "is_instant",
    ),
    (
        "^[a-z]{2,3}(-[A-Z][a-z]{3})?(-([A-Z]{2}|[0-9]{3}))?$",
        "is_language",
    ),
    ("^1\\.[0-9]+\\.[0-9]+$", "is_contract_version_of_major_1"),
    (
        "^(0|[1-9][0-9]*)\\.(0|[1-9][0-9]*)\\.(0|[1-9][0-9]*)$",
        "is_version",
    ),
    ("^CYX_[A-Z0-9_]*[A-Z0-9]$", "is_error_code"),
];

/// The values of `type`.
pub const TYPES: [&str; 5] = ["object", "string", "integer", "boolean", "array"];

/// The keywords of a schema of a value, wherever it is.
const VALUE_KEYWORDS: [&str; 23] = [
    "type",
    "properties",
    "additionalProperties",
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

/// Where a schema object is, which decides the keywords it may hold.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// The root of a file.
    Root,
    /// A form of `$defs`.
    Form,
    /// A schema inside another: of a property, of `items` or of `oneOf`.
    Inner,
    /// An item of `allOf`.
    Condition,
    /// An `if`.
    When,
    /// A property of an `if`.
    WhenProperty,
    /// A `then` or an `else`: its keywords, or a `$ref` alone.
    Branch,
    /// A property of a `then` or an `else`.
    BranchProperty,
    /// A `not`.
    Negation,
}

impl Place {
    /// Whether `keyword` may be written here.
    pub fn allows(self, keyword: &str) -> bool {
        match self {
            Self::Root => {
                VALUE_KEYWORDS.contains(&keyword)
                    || matches!(keyword, "$schema" | "$id" | "$defs" | "title")
            }
            Self::Form | Self::Inner => VALUE_KEYWORDS.contains(&keyword),
            Self::Condition => matches!(keyword, "if" | "then" | "else"),
            Self::When => matches!(keyword, "required" | "properties"),
            Self::WhenProperty => matches!(keyword, "const" | "enum"),
            Self::Branch => matches!(keyword, "required" | "not" | "properties"),
            Self::BranchProperty => keyword == "pattern",
            Self::Negation => keyword == "required",
        }
    }

    /// Whether a `$ref` may stand alone here.
    pub fn allows_reference(self) -> bool {
        matches!(self, Self::Form | Self::Inner | Self::Branch)
    }

    /// Whether this is the schema of a value, whose `required` names its own properties.
    pub fn is_value(self) -> bool {
        matches!(self, Self::Root | Self::Form | Self::Inner)
    }
}

/// Refuses an object that lacks what its place needs: a `then` or an `else` without `if`, an
/// item of `allOf` without `if` or without `then` and `else`, a property of an `if` without
/// `const` or `enum`, a `not` without `required`.
pub fn required_keywords(
    object: &Map<String, Value>,
    pointer: &str,
    place: Place,
) -> Result<(), Refusal> {
    let has = |keyword: &str| object.contains_key(keyword);
    for keyword in ["then", "else"] {
        if has(keyword) && !has("if") {
            return Err(refuse(
                &child(pointer, keyword),
                "`then` and `else` go with `if`",
            ));
        }
    }
    let lacking = match place {
        Place::Condition if !has("if") || !(has("then") || has("else")) => {
            Some("an item of `allOf` holds `if` with `then`, `else` or both")
        }
        Place::WhenProperty if !(has("const") || has("enum")) => {
            Some("a property of `if` holds `const` or `enum`")
        }
        Place::Negation if !has("required") => Some("`not` holds `required`"),
        Place::When | Place::Branch if object.is_empty() => {
            Some("`if`, `then` and `else` are not empty")
        }
        _ => None,
    };
    lacking.map_or(Ok(()), |reason| Err(refuse(pointer, reason)))
}

/// Refuses keywords written without what they go with, or beside what they do not: `oneOf`
/// beside any other keyword, `minProperties` and `maxProperties`
/// outside an object schema, `x-ceyx-code` without `enum`, `const`, `additionalProperties` or
/// `maxItems`.
pub fn combinations(object: &Map<String, Value>, pointer: &str) -> Result<(), Refusal> {
    if object.contains_key("oneOf") && object.len() > 1 {
        return Err(refuse(
            &child(pointer, "oneOf"),
            "`oneOf` is alone, with no other keyword",
        ));
    }
    let is_object = object.get("type").and_then(Value::as_str) == Some("object");
    for keyword in ["minProperties", "maxProperties"] {
        if object.contains_key(keyword) && !is_object {
            return Err(refuse(&child(pointer, keyword), "only on an object schema"));
        }
    }
    let carries = ["enum", "const", "additionalProperties", "maxItems"]
        .iter()
        .any(|keyword| object.contains_key(*keyword));
    if object.contains_key("x-ceyx-code") && !carries {
        return Err(refuse(
            &child(pointer, "x-ceyx-code"),
            "`x-ceyx-code` goes with `enum`, `const`, `additionalProperties` or `maxItems`",
        ));
    }
    Ok(())
}

/// Whether `inner` is a list of names of `fields`, of exactly one name when `one`.
pub fn names_of(inner: &Value, fields: &[String], one: bool) -> bool {
    inner.as_array().is_some_and(|names| {
        (!one || names.len() == 1)
            && names.iter().all(|name| {
                name.as_str()
                    .is_some_and(|name| fields.iter().any(|field| field == name))
            })
    })
}

/// Whether `inner` maps names of `fields` to lists of names of `fields`.
pub fn dependencies_valid(inner: &Value, fields: &[String]) -> bool {
    inner.as_object().is_some_and(|dependencies| {
        dependencies
            .iter()
            .all(|(name, needed)| fields.contains(name) && names_of(needed, fields, false))
    })
}
