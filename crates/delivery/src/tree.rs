//! The members of the parts of a definition that are kept as they were read.

use ceyx_contracts::document::{Identifier, Node};

/// The member `name` of `node`, when it is an object that has it.
pub(crate) fn member<'a>(node: &'a Node, name: &str) -> Option<&'a Node> {
    let Node::Object(members) = node else {
        return None;
    };
    members
        .iter()
        .find_map(|(key, value)| (key == name).then_some(value))
}

/// The member at the end of `path`, one name after the other.
pub(crate) fn member_at<'a>(node: &'a Node, path: &[&str]) -> Option<&'a Node> {
    path.iter().try_fold(node, |node, name| member(node, name))
}

/// The text of the member `name` of `node`.
pub(crate) fn text<'a>(node: &'a Node, name: &str) -> Option<&'a str> {
    match member(node, name) {
        Some(Node::Text(text)) => Some(text),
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

/// The identifier `node` is.
pub(crate) fn identifier(node: &Node) -> Option<Identifier> {
    match node {
        Node::Text(text) => Identifier::parse(text),
        _ => None,
    }
}

/// The identifier in the member `name` of `node`.
pub(crate) fn identifier_in(node: &Node, name: &str) -> Option<Identifier> {
    member(node, name).and_then(identifier)
}

/// Changes the member `name` of `node` by `change`, which answers what stands in its place, or
/// `None` to leave it out.
pub(crate) fn change(node: &mut Node, name: &str, change: impl FnOnce(Node) -> Option<Node>) {
    let Node::Object(members) = node else {
        return;
    };
    let Some(at) = members.iter().position(|(key, _)| key == name) else {
        return;
    };
    let (key, value) = members.remove(at);
    if let Some(value) = change(value) {
        members.insert(at, (key, value));
    }
}

/// Leaves out the member `name` of `node`.
pub(crate) fn remove(node: &mut Node, name: &str) {
    change(node, name, |_| None);
}

/// Keeps of the list in the member `name` of `node` only the items `keep` accepts, and leaves the
/// member out when none is left (CON-2.2). A list that loses nothing stays as it was.
pub(crate) fn retain(node: &mut Node, name: &str, keep: impl Fn(&Node) -> bool) {
    change(node, name, |value| {
        let Node::List(mut items) = value else {
            return Some(value);
        };
        let before = items.len();
        items.retain(keep);
        (items.len() == before || !items.is_empty()).then_some(Node::List(items))
    });
}

/// Whether `node` is an object with no member.
pub(crate) fn is_empty_object(node: &Node) -> bool {
    matches!(node, Node::Object(members) if members.is_empty())
}
