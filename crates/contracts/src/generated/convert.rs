//! The conversions the generated readers and writers share: a node to a value of a generated
//! type and back. A reader runs only on a tree its schema accepted.

use std::collections::BTreeMap;

use crate::document::{AccipiterValue, Identifier, Node, SafeInteger};

/// A present field whose value could not be converted.
pub(super) struct Unreadable;

/// The properties of `node`, when it is an object.
pub(super) fn object(node: &Node) -> Option<&[(String, Node)]> {
    match node {
        Node::Object(properties) => Some(properties),
        _ => None,
    }
}

/// The value of the field `name` of `fields`, converted by `read`; `None` when it is absent or
/// cannot be converted.
pub(super) fn required<T>(
    fields: &[(String, Node)],
    name: &str,
    read: impl Fn(&Node) -> Option<T>,
) -> Option<T> {
    field(fields, name).and_then(read)
}

/// The value of the field `name` of `fields`, converted by `read`, or `None` when it is absent.
pub(super) fn optional<T>(
    fields: &[(String, Node)],
    name: &str,
    read: impl Fn(&Node) -> Option<T>,
) -> Result<Option<T>, Unreadable> {
    field(fields, name).map_or(Ok(None), |node| read(node).map(Some).ok_or(Unreadable))
}

/// The value of the field `name` of `fields`.
fn field<'node>(fields: &'node [(String, Node)], name: &str) -> Option<&'node Node> {
    fields
        .iter()
        .find_map(|(field_name, value)| (field_name == name).then_some(value))
}

/// The text of `node`.
pub(super) fn read_text(node: &Node) -> Option<String> {
    match node {
        Node::Text(text) => Some(text.clone()),
        _ => None,
    }
}

/// The integer of `node`.
pub(super) const fn read_integer(node: &Node) -> Option<SafeInteger> {
    match node {
        Node::Integer(integer) => Some(*integer),
        _ => None,
    }
}

/// The boolean of `node`.
pub(super) const fn read_boolean(node: &Node) -> Option<bool> {
    match node {
        Node::Boolean(value) => Some(*value),
        _ => None,
    }
}

/// The identifier of `node` (CON-1.6).
pub(super) fn read_identifier(node: &Node) -> Option<Identifier> {
    match node {
        Node::Text(text) => Identifier::parse(text),
        _ => None,
    }
}

/// The items of `node`, each converted by `read`.
pub(super) fn read_list<T>(node: &Node, read: impl Fn(&Node) -> Option<T>) -> Option<Vec<T>> {
    match node {
        Node::List(items) => items.iter().map(read).collect(),
        _ => None,
    }
}

/// The entries of the map `node`, each name an identifier and each value converted by `read`.
#[cfg_attr(
    not(any(test, ceyx_contract_maps)),
    expect(
        dead_code,
        reason = "no schema of `contracts/schemas/` holds a map; the test schema `maps` does (CON-1.26)"
    )
)]
pub(super) fn read_map<T>(
    node: &Node,
    read: impl Fn(&Node) -> Option<T>,
) -> Option<BTreeMap<Identifier, T>> {
    object(node)?
        .iter()
        .map(|(name, value)| Some((Identifier::parse(name)?, read(value)?)))
        .collect()
}

/// The object of the map `entries`, each value written by `write`, its names in the order of
/// the identifiers, which is that of CON-1.5.
#[cfg_attr(
    not(any(test, ceyx_contract_maps)),
    expect(
        dead_code,
        reason = "no schema of `contracts/schemas/` holds a map; the test schema `maps` does (CON-1.26)"
    )
)]
pub(super) fn map_node<T>(entries: &BTreeMap<Identifier, T>, write: impl Fn(&T) -> Node) -> Node {
    Node::Object(
        entries
            .iter()
            .map(|(name, value)| (name.as_str().to_owned(), write(value)))
            .collect(),
    )
}

/// The value of Accipiter of `node`, at a place its schema marks (CON-1.27).
#[cfg_attr(
    not(any(test, ceyx_contract_values)),
    expect(
        dead_code,
        reason = "no schema of `contracts/schemas/` marks a value of Accipiter; the test schema `values` does (CON-1.27)"
    )
)]
pub(super) fn read_accipiter_value(node: &Node) -> Option<AccipiterValue> {
    match node {
        Node::Value(value) => Some(value.clone()),
        _ => None,
    }
}

/// The node of the value of Accipiter `value` (CON-1.27).
#[cfg_attr(
    not(any(test, ceyx_contract_values)),
    expect(
        dead_code,
        reason = "no schema of `contracts/schemas/` marks a value of Accipiter; the test schema `values` does (CON-1.27)"
    )
)]
pub(super) fn accipiter_value_node(value: &AccipiterValue) -> Node {
    Node::Value(value.clone())
}

/// The node of the text `text`.
pub(super) fn text_node(text: &str) -> Node {
    Node::Text(text.to_owned())
}

/// The node of the integer `integer`.
pub(super) const fn integer_node(integer: SafeInteger) -> Node {
    Node::Integer(integer)
}

/// The node of the identifier `identifier`.
pub(super) fn identifier_node(identifier: &Identifier) -> Node {
    Node::Text(identifier.as_str().to_owned())
}

/// The object of `fields`, leaving out those that are `None`.
pub(super) fn object_node(fields: Vec<(&str, Option<Node>)>) -> Node {
    Node::Object(present(fields))
}

/// The object kept as it was read, `as_read`, with its named fields `fields` written from their
/// values: a named field that is `None` is left out of the object.
pub(super) fn kept_object_node(as_read: &Node, fields: Vec<(&str, Option<Node>)>) -> Node {
    let mut properties: Vec<(String, Node)> = object(as_read)
        .unwrap_or_default()
        .iter()
        .filter(|(name, _)| !fields.iter().any(|(named, _)| named == name))
        .cloned()
        .collect();
    properties.extend(present(fields));
    Node::Object(properties)
}

/// The fields of `fields` that are not `None`, with their names.
fn present(fields: Vec<(&str, Option<Node>)>) -> Vec<(String, Node)> {
    fields
        .into_iter()
        .filter_map(|(name, value)| value.map(|value| (name.to_owned(), value)))
        .collect()
}
