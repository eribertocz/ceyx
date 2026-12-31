//! The members of the parts of a document that are kept as they were read.

use ceyx_contracts::document::{Identifier, Node};

/// The members of `node`; none when it is not an object.
pub(crate) fn members(node: &Node) -> &[(String, Node)] {
    match node {
        Node::Object(members) => members,
        _ => &[],
    }
}

/// The member `name` of `node`.
pub(crate) fn member<'a>(node: &'a Node, name: &str) -> Option<&'a Node> {
    let mut members = members(node).iter();
    members.find_map(|(found, value)| (found == name).then_some(value))
}

/// The text of the member `name` of `node`.
pub(crate) fn text<'a>(node: &'a Node, name: &str) -> Option<&'a str> {
    match member(node, name)? {
        Node::Text(text) => Some(text),
        _ => None,
    }
}

/// The items of the member `name` of `node`; none when it is not a list.
pub(crate) fn items<'a>(node: &'a Node, name: &str) -> &'a [Node] {
    match member(node, name) {
        Some(Node::List(items)) => items,
        _ => &[],
    }
}

/// The identifier in the member `name` of `node`.
pub(crate) fn identifier(node: &Node, name: &str) -> Option<Identifier> {
    Identifier::parse(text(node, name)?)
}

/// The integer in the member `name` of `node`.
pub(crate) fn integer(node: &Node, name: &str) -> Option<i64> {
    match member(node, name)? {
        Node::Integer(integer) => Some(integer.get()),
        _ => None,
    }
}
