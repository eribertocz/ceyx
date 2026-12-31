//! The paths of the schema check and of the conversions that no schema of `contracts/schemas/`
//! and no test schema takes, on schemas written here (CON-1.26).

mod cells;
mod forms;
mod results;
mod viewing;

use super::check::{holds, read_tree};
use super::convert;
use super::schema::{Branch, Closed, Condition, Schema, ValueType};
use crate::document::patterns::is_identifier;
use crate::document::{
    AccipiterValue, ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes,
    Node, ReadDocument, SafeInteger, read_document,
};

/// A text.
static TEXT: Schema = Schema {
    value_type: Some(ValueType::Text),
    ..Schema::EMPTY
};

/// An object, with no other keyword.
static AN_OBJECT: Schema = Schema {
    value_type: Some(ValueType::Object),
    ..Schema::EMPTY
};

/// An object whose `value` is one of a text.
static ONE_OF_TEXT: Schema = Schema {
    value_type: Some(ValueType::Object),
    properties: &[(
        "value",
        &Schema {
            one_of: &[&TEXT],
            ..Schema::EMPTY
        },
    )],
    ..Schema::EMPTY
};

/// An object whose `value` is a list without `items`.
static LIST_WITHOUT_ITEMS: Schema = Schema {
    value_type: Some(ValueType::Object),
    properties: &[(
        "value",
        &Schema {
            value_type: Some(ValueType::List),
            ..Schema::EMPTY
        },
    )],
    ..Schema::EMPTY
};

/// An object whose `value` is one of two texts, with no `type`.
static CLOSED_WITHOUT_TYPE: Schema = Schema {
    value_type: Some(ValueType::Object),
    properties: &[(
        "value",
        &Schema {
            accepted: Closed {
                texts: &["chart", "table"],
                boolean: None,
            },
            ..Schema::EMPTY
        },
    )],
    ..Schema::EMPTY
};

/// When `kind` is present, `value` has the pattern of an identifier.
const KIND_NEEDS_AN_IDENTIFIER: Condition = Condition {
    when_present: &["kind"],
    when_values: &[],
    then: Some(Branch {
        schema: None,
        required: &[],
        forbidden: &[],
        patterns: &[("value", is_identifier)],
    }),
    otherwise: None,
};

/// An object with the condition `KIND_NEEDS_AN_IDENTIFIER`.
static PATTERN_IN_THEN: Schema = Schema {
    value_type: Some(ValueType::Object),
    conditions: &[KIND_NEEDS_AN_IDENTIFIER],
    ..Schema::EMPTY
};

/// The document `{<rest>}` with the envelope of `ceyx.error`, which the test knows to be read.
fn document(rest: &str) -> ReadDocument {
    let body = format!(r#"{{"contract":"ceyx.error","contract_version":"1.0.0",{rest}}}"#);
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(4096).unwrap(),
        depth: MaxDepth::new(8).unwrap(),
    };
    let versions = [ContractVersion::parse("1.0.0").unwrap()];
    read_document(
        body.as_bytes(),
        ContractName::Error,
        &versions,
        limits,
        &|_| true,
    )
    .unwrap()
}

/// A conversion that always succeeds.
#[expect(clippy::unnecessary_wraps, reason = "it has the type of a conversion")]
const fn converted(_: &Node) -> Option<()> {
    Some(())
}

/// A conversion that always fails, as a defect of the generator would.
const fn never_converted(_: &Node) -> Option<()> {
    None
}

/// The findings of `{<rest>}` read with `schema`, as (code, place); empty when it is accepted.
fn findings_of(schema: &'static Schema, rest: &str) -> Vec<(&'static str, String)> {
    let document = document(rest);
    let position_of = |place: &_| document.position_of(place);
    match read_tree(document.tree(), &position_of, schema, converted) {
        Ok(()) => Vec::new(),
        Err(rejection) => rejection
            .findings()
            .as_slice()
            .iter()
            .map(|finding| (finding.code().as_str(), finding.place().as_str().to_owned()))
            .collect(),
    }
}

#[test]
fn con_1_26_a_tree_the_schema_accepts_and_the_conversion_refuses_is_invalid_at_the_root() {
    let document = document(r#""value":"a""#);
    let position_of = |place: &_| document.position_of(place);
    let rejection =
        read_tree(document.tree(), &position_of, &AN_OBJECT, never_converted).expect_err("refused");
    let finding = &rejection.findings().as_slice()[0];
    assert_eq!(finding.code().as_str(), "CYX_CON_VALUE_INVALID");
    assert_eq!(finding.place().as_str(), "");
}

#[test]
fn con_1_26_one_of_without_an_alternative_of_the_type_of_the_value_is_its_failure() {
    let expected = [("CYX_CON_VALUE_INVALID", "/value".to_owned())];
    assert_eq!(findings_of(&ONE_OF_TEXT, r#""value":1"#), expected);
    assert!(findings_of(&ONE_OF_TEXT, r#""value":"a""#).is_empty());
}

#[test]
fn con_1_26_a_list_without_items_accepts_items_of_any_type() {
    assert!(findings_of(&LIST_WITHOUT_ITEMS, r#""value":[1,"a",true]"#).is_empty());
}

#[test]
fn con_1_26_an_enum_without_a_type_refuses_an_integer() {
    let expected = [("CYX_CON_VALUE_INVALID", "/value".to_owned())];
    assert_eq!(findings_of(&CLOSED_WITHOUT_TYPE, r#""value":1"#), expected);
    assert_eq!(findings_of(&CLOSED_WITHOUT_TYPE, r#""value":[]"#), expected);
}

#[test]
fn con_1_26_a_pattern_of_then_refuses_its_field_when_the_condition_holds() {
    let expected = [("CYX_CON_VALUE_INVALID", "/value".to_owned())];
    let broken = r#""kind":"a","value":"Not an identifier""#;
    assert_eq!(findings_of(&PATTERN_IN_THEN, broken), expected);
    assert!(findings_of(&PATTERN_IN_THEN, r#""kind":"a","value":"an_id""#).is_empty());
    assert!(findings_of(&PATTERN_IN_THEN, r#""value":"Not an identifier""#).is_empty());
}

#[test]
fn con_1_26_a_condition_on_a_value_that_is_not_an_object_finds_no_field() {
    assert!(!holds(
        &KIND_NEEDS_AN_IDENTIFIER,
        &Node::Text("kind".to_owned())
    ));
}

#[test]
fn con_1_26_a_conversion_of_a_node_of_another_kind_gives_nothing() {
    let text = Node::Text("a".to_owned());
    let integer = Node::Integer(SafeInteger::new(1).unwrap());
    assert!(convert::object(&text).is_none());
    assert!(convert::read_text(&integer).is_none());
    assert!(convert::read_integer(&text).is_none());
    assert!(convert::read_boolean(&text).is_none());
    assert!(convert::read_identifier(&integer).is_none());
    assert!(convert::read_list(&text, convert::read_text).is_none());
    assert!(convert::read_accipiter_value(&text).is_none());
    let value = Node::Value(AccipiterValue::Null);
    assert_eq!(
        convert::read_accipiter_value(&value),
        Some(AccipiterValue::Null)
    );
}
