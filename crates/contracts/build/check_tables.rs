//! The tables of the check of CON-1.26: the patterns, the types, the keywords and where each
//! keyword may be written.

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
const VALUE_KEYWORDS: [&str; 20] = [
    "title",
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
    /// A `then` or an `else`.
    Branch,
    /// A property of a `then` or an `else`.
    BranchProperty,
    /// A `not`.
    Negation,
}

impl Place {
    /// Whether `keyword` may be written here; `common` tells that the file is the common one.
    pub fn allows(self, keyword: &str, common: bool) -> bool {
        match self {
            Self::Root => {
                VALUE_KEYWORDS.contains(&keyword)
                    || matches!(keyword, "$schema" | "$id")
                    || (common && keyword == "$defs")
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

    /// Whether this is the schema of a value, whose `required` names its own properties.
    pub fn is_value(self) -> bool {
        matches!(self, Self::Root | Self::Form | Self::Inner)
    }
}
