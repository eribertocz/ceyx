//! The members of a JSON object that Accipiter publishes.

use ceyx_contracts::document::{
    AccipiterValue, DocumentLimits, MaxDepth, MaxDocumentBytes, Node, read_open_json_object,
};

/// The most bytes of a document of keys (SGN-2.2) and of a receipt (CON-10.15): 1 MiB.
const MOST_BYTES: u64 = 1_024 * 1_024;

/// The deepest of them that is read.
const DEEPEST: u32 = 32;

/// The object `bytes` hold.
pub(crate) fn read(bytes: &[u8]) -> Option<Node> {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(MOST_BYTES)?,
        depth: MaxDepth::new(DEEPEST)?,
    };
    read_open_json_object(bytes, limits).ok()
}

/// The member `name` of the object `node`; `None` when it has none, or it is `null`.
pub(crate) fn member<'node>(node: &'node Node, name: &str) -> Option<&'node Node> {
    let Node::Object(members) = node else {
        return None;
    };
    members
        .iter()
        .find(|(member, _)| member == name)
        .map(|(_, value)| value)
        .filter(|value| **value != Node::Value(AccipiterValue::Null))
}

/// Whether the object `node` has the member `name`, `null` or not.
pub(crate) fn has_member(node: &Node, name: &str) -> bool {
    matches!(node, Node::Object(members) if members.iter().any(|(member, _)| member == name))
}

/// The text of the member `name` of the object `node`.
pub(crate) fn text<'node>(node: &'node Node, name: &str) -> Option<&'node str> {
    match member(node, name)? {
        Node::Text(text) => Some(text),
        _ => None,
    }
}
