//! The schema of a contract as the generated readers hold it: the keywords of the closed subset
//! of JSON Schema of CON-1.26, written by the build script as static values.

use crate::document::Node;
use crate::error::ErrorCode;

/// A `type` of CON-1.26.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ValueType {
    /// `object`.
    Object,
    /// `string`.
    Text,
    /// `integer`.
    Integer,
    /// `boolean`.
    Boolean,
    /// `array`.
    List,
}

impl ValueType {
    /// Whether `node` has this type.
    pub(super) const fn matches(self, node: &Node) -> bool {
        matches!(
            (self, node),
            (Self::Object, Node::Object(_))
                | (Self::Text, Node::Text(_))
                | (Self::Integer, Node::Integer(_))
                | (Self::Boolean, Node::Boolean(_))
                | (Self::List, Node::List(_))
        )
    }
}

/// The values of a `const` or an `enum`: texts, or the one boolean of a `const`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Closed {
    /// The texts, in their order.
    pub(super) texts: &'static [&'static str],
    /// The boolean of a `const` `true` or `false`.
    pub(super) boolean: Option<bool>,
}

impl Closed {
    /// No value: the keyword is absent.
    pub(super) const NONE: Self = Self {
        texts: &[],
        boolean: None,
    };

    /// Whether there is no value.
    pub(super) const fn is_empty(self) -> bool {
        self.texts.is_empty() && self.boolean.is_none()
    }

    /// Whether `node` is one of the values.
    pub(super) fn matches(self, node: &Node) -> bool {
        match node {
            Node::Text(text) => self.texts.contains(&text.as_str()),
            Node::Boolean(value) => self.boolean == Some(*value),
            _ => false,
        }
    }
}

/// The function of the table of patterns that matches one pattern.
pub(super) type Pattern = fn(&str) -> bool;

/// One schema: the keywords it holds. An absent keyword is `None` or empty.
#[derive(Debug)]
pub(super) struct Schema {
    /// `type`.
    pub(super) value_type: Option<ValueType>,
    /// The code of a wrong `type` or a broken `pattern`: `CYX_CON_ID_INVALID` for the form
    /// `id`, `CYX_CON_VALUE_INVALID` otherwise.
    pub(super) failure: ErrorCode,
    /// `x-ceyx-code`: the code the findings of `enum`, `const`, `additionalProperties` and
    /// `maxItems` take instead of theirs.
    pub(super) code: Option<ErrorCode>,
    /// `const` or `enum`: the accepted values, in their order.
    pub(super) accepted: Closed,
    /// `minLength`.
    pub(super) min_length: Option<u64>,
    /// `maxLength`.
    pub(super) max_length: Option<u64>,
    /// `pattern`.
    pub(super) pattern: Option<Pattern>,
    /// `minimum`.
    pub(super) minimum: Option<i64>,
    /// `maximum`.
    pub(super) maximum: Option<i64>,
    /// `minItems`.
    pub(super) min_items: Option<u64>,
    /// `maxItems`.
    pub(super) max_items: Option<u64>,
    /// `minProperties`.
    pub(super) min_properties: Option<u64>,
    /// `maxProperties`.
    pub(super) max_properties: Option<u64>,
    /// `items`.
    pub(super) items: Option<&'static Schema>,
    /// `properties`, by name.
    pub(super) properties: &'static [(&'static str, &'static Schema)],
    /// `additionalProperties: false`.
    pub(super) closed: bool,
    /// `additionalProperties` as a schema, beside `propertyNames` `id`: the object is a map,
    /// each name an identifier and each entry of this schema.
    pub(super) entries: Option<&'static Schema>,
    /// `propertyNames`: the schema of the name of each entry of a map, the common form `id`,
    /// whose `pattern` each name matches.
    pub(super) names: Option<&'static Schema>,
    /// `required`.
    pub(super) required: &'static [&'static str],
    /// `dependentRequired`: a field and the fields it needs.
    pub(super) dependent_required: &'static [(&'static str, &'static [&'static str])],
    /// The `if` of the schema and those of `allOf`, in order.
    pub(super) conditions: &'static [Condition],
    /// `oneOf`.
    pub(super) one_of: &'static [&'static Schema],
}

impl Schema {
    /// The schema without any keyword, to complete the others.
    pub(super) const EMPTY: Self = Self {
        value_type: None,
        failure: ErrorCode::CON_VALUE_INVALID,
        code: None,
        accepted: Closed::NONE,
        min_length: None,
        max_length: None,
        pattern: None,
        minimum: None,
        maximum: None,
        min_items: None,
        max_items: None,
        min_properties: None,
        max_properties: None,
        items: None,
        properties: &[],
        closed: false,
        entries: None,
        names: None,
        required: &[],
        dependent_required: &[],
        conditions: &[],
        one_of: &[],
    };
}

/// An `if` with its `then` and `else`.
#[derive(Debug)]
pub(super) struct Condition {
    /// The `required` of `if`.
    pub(super) when_present: &'static [&'static str],
    /// The `properties` of `if`: a field and the values of its `const` or `enum`.
    pub(super) when_values: &'static [(&'static str, Closed)],
    /// `then`.
    pub(super) then: Option<Branch>,
    /// `else`.
    pub(super) otherwise: Option<Branch>,
}

/// A `then` or an `else`.
#[derive(Debug)]
pub(super) struct Branch {
    /// A `$ref` alone: the schema it names, applied to the same value.
    pub(super) schema: Option<&'static Schema>,
    /// `required`.
    pub(super) required: &'static [&'static str],
    /// The field of `not: {"required": [field]}`.
    pub(super) forbidden: &'static [&'static str],
    /// `properties` whose schemas hold only `pattern`.
    pub(super) patterns: &'static [(&'static str, Pattern)],
}
