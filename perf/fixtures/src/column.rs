//! The columns of a result, as `accipiter.result` describes them.

use serde_json::{Map, Value, json};

/// The logical types the fixtures have, with the parameters Accipiter writes of each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogicalType {
    /// A text.
    Text,
    /// An integer of 64 bits, with sign.
    Integer,
    /// A decimal of 18 digits, 2 of them after the point.
    Decimal,
    /// A float of 64 bits.
    Float,
    /// A day.
    Date,
}

/// The digits of a decimal of the fixtures.
pub(crate) const DECIMAL_PRECISION: u8 = 18;

/// How many of them are after the point.
pub(crate) const DECIMAL_SCALE: u8 = 2;

impl LogicalType {
    /// The members that say the type in a column of `accipiter.result`.
    pub(crate) fn members(self) -> Map<String, Value> {
        let members = match self {
            Self::Text => json!({"type": "text"}),
            Self::Integer => json!({"type": "integer", "bits": 64, "signed": true}),
            Self::Decimal => {
                json!({"type": "decimal", "precision": DECIMAL_PRECISION, "scale": DECIMAL_SCALE})
            }
            Self::Float => json!({"type": "float", "bits": 64}),
            Self::Date => json!({"type": "date"}),
        };
        match members {
            Value::Object(members) => members,
            _ => Map::new(),
        }
    }

    /// The type as the catalog says it, by its `kind`.
    pub(crate) fn in_catalog(self) -> Value {
        let mut members = self.members();
        if let Some(kind) = members.remove("type") {
            members.insert("kind".to_owned(), kind);
        }
        Value::Object(members)
    }
}

/// A column of a result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Column {
    /// Its name.
    pub name: String,
    /// Its logical type.
    pub logical_type: LogicalType,
    /// Whether it may hold a null.
    pub nullable: bool,
}

impl Column {
    /// A column that holds no null.
    #[must_use]
    pub fn required(name: &str, logical_type: LogicalType) -> Self {
        Self {
            name: name.to_owned(),
            logical_type,
            nullable: false,
        }
    }

    /// A column that may hold a null.
    #[must_use]
    pub fn nullable(name: &str, logical_type: LogicalType) -> Self {
        Self {
            nullable: true,
            ..Self::required(name, logical_type)
        }
    }

    /// The column as `accipiter.result` writes it.
    #[must_use]
    pub fn document(&self) -> Value {
        let mut members = self.logical_type.members();
        members.insert("name".to_owned(), json!(self.name));
        members.insert("nullable".to_owned(), json!(self.nullable));
        Value::Object(members)
    }
}
