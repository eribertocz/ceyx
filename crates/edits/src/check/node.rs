//! The members of the parts of a definition that are kept as they were read, and their places.

use ceyx_contracts::document::{Identifier, JsonPointer, Node};

/// The member `name` of `node`, when it is an object that has it.
pub(super) fn member<'a>(node: &'a Node, name: &str) -> Option<&'a Node> {
    let Node::Object(members) = node else {
        return None;
    };
    members
        .iter()
        .find_map(|(key, value)| (key == name).then_some(value))
}

/// The member at the end of `path`, one name after the other.
pub(super) fn member_at<'a>(node: &'a Node, path: &[&str]) -> Option<&'a Node> {
    path.iter().try_fold(node, |node, name| member(node, name))
}

/// The text of the member `name` of `node`.
pub(super) fn text<'a>(node: &'a Node, name: &str) -> Option<&'a str> {
    match member(node, name) {
        Some(Node::Text(text)) => Some(text),
        _ => None,
    }
}

/// Whether the member `name` of `node` is a text of one character or more.
pub(super) fn has_text(node: &Node, name: &str) -> bool {
    text(node, name).is_some_and(|text| !text.trim().is_empty())
}

/// The items of the list at the end of `path`; none when there is no such list.
pub(super) fn items_at<'a>(node: &'a Node, path: &[&str]) -> &'a [Node] {
    match member_at(node, path) {
        Some(Node::List(items)) => items,
        _ => &[],
    }
}

/// The identifier in the member `name` of `node`.
pub(super) fn identifier_in(node: &Node, name: &str) -> Option<Identifier> {
    text(node, name).and_then(Identifier::parse)
}

/// The place at the end of `path` in the part at `base`.
pub(super) fn at(base: &JsonPointer, path: &[&str]) -> JsonPointer {
    path.iter()
        .fold(base.clone(), |pointer, name| pointer.property(name))
}

/// Calls `found` with every object of `node`, a part at `base`, its place and the name of the member
/// that holds it, in the order of the document.
pub(super) fn walk<'a>(
    node: &'a Node,
    base: &JsonPointer,
    name: &'a str,
    found: &mut dyn FnMut(&'a Node, &JsonPointer, &'a str),
) {
    match node {
        Node::Object(members) => {
            found(node, base, name);
            for (name, value) in members {
                walk(value, &base.property(name), name, found);
            }
        }
        Node::List(items) => {
            for (index, item) in items.iter().enumerate() {
                walk(item, &base.index(index), name, found);
            }
        }
        _ => {}
    }
}
