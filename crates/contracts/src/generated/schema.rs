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

/// The function of the table of patterns that matches one pattern.
pub(super) type Pattern = fn(&str) -> bool;

/// One schema: the keywords it holds. An absent keyword is `None` or empty.
#[derive(Debug)]
pub(super) struct Schema {
    /// `$ref` to `#`: the schema of the contract itself.
    pub(super) contract_root: bool,
    /// `type`.
    pub(super) value_type: Option<ValueType>,
    /// The code of a wrong `type` or a broken `pattern`: `CYX_CON_ID_INVALID` for the form
    /// `id`, `CYX_CON_VALUE_INVALID` otherwise.
    pub(super) failure: ErrorCode,
    /// `const` or `enum`: the accepted texts, in their order.
    pub(super) accepted: &'static [&'static str],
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
    /// `maxItems`.
    pub(super) max_items: Option<u64>,
    /// `items`.
    pub(super) items: Option<&'static Schema>,
    /// `properties`, by name.
    pub(super) properties: &'static [(&'static str, &'static Schema)],
    /// `additionalProperties: false`.
    pub(super) closed: bool,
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
        contract_root: false,
        value_type: None,
        failure: ErrorCode::CON_VALUE_INVALID,
        accepted: &[],
        min_length: None,
        max_length: None,
        pattern: None,
        minimum: None,
        maximum: None,
        max_items: None,
        items: None,
        properties: &[],
        closed: false,
        required: &[],
        dependent_required: &[],
        conditions: &[],
        one_of: &[],
    };

    /// The schema `{"$ref": "#"}`.
    pub(super) const CONTRACT_ROOT: Self = Self {
        contract_root: true,
        ..Self::EMPTY
    };
}

/// An `if` with its `then` and `else`.
#[derive(Debug)]
pub(super) struct Condition {
    /// The `required` of `if`.
    pub(super) when_present: &'static [&'static str],
    /// The `properties` of `if`: a field and the values of its `const` or `enum`.
    pub(super) when_values: &'static [(&'static str, &'static [&'static str])],
    /// `then`.
    pub(super) then: Option<Branch>,
    /// `else`.
    pub(super) otherwise: Option<Branch>,
}

/// A `then` or an `else`.
#[derive(Debug)]
pub(super) struct Branch {
    /// `required`.
    pub(super) required: &'static [&'static str],
    /// The field of `not: {"required": [field]}`.
    pub(super) forbidden: &'static [&'static str],
    /// `properties` whose schemas hold only `pattern`.
    pub(super) patterns: &'static [(&'static str, Pattern)],
}
