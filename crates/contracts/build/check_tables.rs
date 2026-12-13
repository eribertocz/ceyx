//! The tables of the check of CON-1.26: the patterns, the types, the keywords, where each
//! keyword may be written and what it goes with.

use serde_json::{Map, Value};

use super::{Refusal, child, refuse};

/// The table of patterns of CON-1.26, as JSON gives them, each with the function of
/// `crate::document::patterns` that matches it.
pub const PATTERNS: [(&str, &str); 14] = [
    ("^[a-z][a-z0-9_]{1,63}$", "is_identifier"),
    (
        "^(\\$[1-9][0-9]{0,3}|[a-z][a-z0-9_]{1,63})$",
        "is_draft_identifier",
    ),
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
    ("^[0-9a-f]{64}$", "is_sha256_hex"),
    ("^#[0-9a-f]{6}$", "is_color"),
    ("^/brand/[0-9a-f]{64}$", "is_brand_path"),
];

/// The common forms whose findings of a wrong `type` or a broken `pattern` are
/// `CYX_CON_ID_INVALID` whatever the value (CON-1.26): `id` and `draft_id`.
pub const IDENTIFIER_FAILURE_FORMS: [&str; 2] = ["id", "draft_id"];

/// The strict and reserved keywords of the Rust Reference for edition 2024 that a raw
/// identifier may write: a field so named is written `r#<word>` (CON-1.26).
pub const RAW_IDENTIFIER_KEYWORDS: [&str; 48] = [
    "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "do", "dyn",
    "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl", "in", "let",
    "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub", "ref", "return",
    "static", "struct", "trait", "true", "try", "type", "typeof", "unsafe", "unsized", "use",
    "virtual", "where", "while", "yield",
];

/// The keywords no raw identifier may write, which a field name cannot be (CON-1.26).
const REFUSED_FIELD_NAMES: [&str; 4] = ["crate", "self", "super", "Self"];

/// Refuses the field `name`, whose schema is at `pointer`, when it cannot be a Rust
/// identifier (CON-1.26).
pub fn field_name(name: &str, pointer: &str) -> Result<(), Refusal> {
    if REFUSED_FIELD_NAMES.contains(&name) {
        return Err(refuse(
            pointer,
            &format!("the field name `{name}` cannot be a Rust identifier"),
        ));
    }
    Ok(())
}

/// The one `$ref` `propertyNames` may hold: the common form `id`.
const IDENTIFIER_REFERENCE: &str = "common.schema.json#/$defs/id";

/// The keyword that marks a value of Accipiter (CON-1.27).
pub const VALUES_KEYWORD: &str = "x-ceyx-values";

/// The one form of [`VALUES_KEYWORD`].
pub const VALUES_FORM: &str = "accipiter";

/// The values of `type`.
pub const TYPES: [&str; 5] = ["object", "string", "integer", "boolean", "array"];

/// The keywords of a schema of a value, wherever it is.
const VALUE_KEYWORDS: [&str; 24] = [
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
            Self::Form | Self::Inner => {
                VALUE_KEYWORDS.contains(&keyword) || keyword == VALUES_KEYWORD
            }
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
/// outside an object schema, a map that is not whole, `x-ceyx-code` without `enum`, `const`,
/// `additionalProperties` `false` or `maxItems`.
pub fn combinations(object: &Map<String, Value>, pointer: &str) -> Result<(), Refusal> {
    map_form(object, pointer)?;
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
    let closed = object.get("additionalProperties") == Some(&Value::Bool(false));
    let carries = closed
        || ["enum", "const", "maxItems"]
            .iter()
            .any(|keyword| object.contains_key(*keyword));
    if object.contains_key("x-ceyx-code") && !carries {
        return Err(refuse(
            &child(pointer, "x-ceyx-code"),
            "`x-ceyx-code` goes with `enum`, `const`, `additionalProperties` `false` or `maxItems`",
        ));
    }
    Ok(())
}

/// Whether `inner` is the one accepted form of `propertyNames`: a `$ref` alone to the common
/// form `id`.
pub fn is_identifier_names(inner: &Value) -> bool {
    inner.as_object().is_some_and(|names| {
        names.len() == 1 && names.get("$ref").and_then(Value::as_str) == Some(IDENTIFIER_REFERENCE)
    })
}

/// Refuses a map that is not whole: `propertyNames` without an `additionalProperties` schema
/// beside it, or an `additionalProperties` schema without `propertyNames`, outside an object
/// schema or beside a keyword that names fields.
fn map_form(object: &Map<String, Value>, pointer: &str) -> Result<(), Refusal> {
    let entries = object
        .get("additionalProperties")
        .is_some_and(Value::is_object);
    if object.contains_key("propertyNames") && !entries {
        return Err(refuse(
            &child(pointer, "propertyNames"),
            "`propertyNames` goes with an `additionalProperties` schema",
        ));
    }
    let is_object = object.get("type").and_then(Value::as_str) == Some("object");
    let beside = ["properties", "required", "dependentRequired", "allOf"]
        .iter()
        .any(|keyword| object.contains_key(*keyword));
    if entries && (!object.contains_key("propertyNames") || !is_object || beside) {
        return Err(refuse(
            &child(pointer, "additionalProperties"),
            "an `additionalProperties` schema is a map: in an object schema with `propertyNames` and without `properties`, `required`, `dependentRequired` or `allOf`",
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
