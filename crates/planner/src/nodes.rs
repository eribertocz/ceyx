//! What a document holds, read by the names of its members. The documents were checked by their
//! schemas: a member that is not there, or is something else, is only absent.

use ceyx_contracts::document::Node;

/// The member `name` of the object `node`.
pub(crate) fn member<'a>(node: &'a Node, name: &str) -> Option<&'a Node> {
    let Node::Object(members) = node else {
        return None;
    };
    let found = members.iter().find(|(member, _)| member == name);
    found.map(|(_, value)| value)
}

/// The text of the member `name` of `node`.
pub(crate) fn text<'a>(node: &'a Node, name: &str) -> Option<&'a str> {
    match member(node, name)? {
        Node::Text(text) => Some(text),
        _ => None,
    }
}

/// The items of the list `name` of `node`, none when it has no such list.
pub(crate) fn items<'a>(node: &'a Node, name: &str) -> &'a [Node] {
    match member(node, name) {
        Some(Node::List(items)) => items,
        _ => &[],
    }
}

/// The boolean `name` of `node`.
pub(crate) fn boolean(node: &Node, name: &str) -> Option<bool> {
    match member(node, name)? {
        Node::Boolean(value) => Some(*value),
        _ => None,
    }
}

/// The integer `name` of `node`, when it is not negative.
pub(crate) fn count(node: &Node, name: &str) -> Option<usize> {
    match member(node, name)? {
        Node::Integer(value) => usize::try_from(value.get()).ok(),
        _ => None,
    }
}

/// An object of `members`.
pub(crate) fn object<const COUNT: usize>(members: [(&str, Node); COUNT]) -> Node {
    let owned = members.into_iter();
    Node::Object(
        owned
            .map(|(name, value)| (name.to_owned(), value))
            .collect(),
    )
}

/// The text `text`.
pub(crate) fn written(text: &str) -> Node {
    Node::Text(text.to_owned())
}
