//! The JSON of the answers, read through the door of the contracts, and written for the requests.

use ceyx_contracts::document::{
    DocumentLimits, MaxDepth, MaxDocumentBytes, Node, canonical_bytes, read_open_json_object,
};

/// The most bytes of a document read: a page of a list (CON-64.6).
const MOST_BYTES: u64 = 16 * 1_024 * 1_024;

/// The deepest document read.
const DEEPEST: u32 = 32;

/// The JSON object of `bytes`, or `None` when they hold none.
pub(crate) fn read(bytes: &[u8]) -> Option<Node> {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(MOST_BYTES)?,
        depth: MaxDepth::new(DEEPEST)?,
    };
    read_open_json_object(bytes, limits).ok()
}

/// The member `name` of the object `node`.
pub(crate) fn member<'a>(node: &'a Node, name: &str) -> Option<&'a Node> {
    let Node::Object(members) = node else {
        return None;
    };
    members
        .iter()
        .find_map(|(found, value)| (found == name).then_some(value))
}

/// The text of the member `name` of the object `node`.
pub(crate) fn text<'a>(node: &'a Node, name: &str) -> Option<&'a str> {
    match member(node, name)? {
        Node::Text(text) => Some(text),
        _ => None,
    }
}

/// The elements of the list `name` of the object `node`; none when it has no such list.
pub(crate) fn list<'a>(node: &'a Node, name: &str) -> &'a [Node] {
    match member(node, name) {
        Some(Node::List(elements)) => elements,
        _ => &[],
    }
}

/// The texts of the list `name` of the object `node`.
pub(crate) fn texts(node: &Node, name: &str) -> Vec<String> {
    list(node, name)
        .iter()
        .filter_map(|element| match element {
            Node::Text(text) => Some(text.clone()),
            _ => None,
        })
        .collect()
}

/// The member `name` with the text `value`.
pub(crate) fn with_text(name: &str, value: &str) -> (String, Node) {
    (name.to_owned(), Node::Text(value.to_owned()))
}

/// The member `name` with the texts `values`.
pub(crate) fn with_texts(name: &str, values: &[String]) -> (String, Node) {
    let values = values.iter().cloned().map(Node::Text).collect();
    (name.to_owned(), Node::List(values))
}

/// The bytes of the object of `members`.
pub(crate) fn written(members: Vec<(String, Node)>) -> Vec<u8> {
    canonical_bytes(&Node::Object(members))
}

/// The bytes of the `ceyx.library_request` `request` with `members` (CON-62.2).
pub(crate) fn library_request(request: &str, members: Vec<(String, Node)>) -> Vec<u8> {
    let mut all = vec![
        with_text("contract", "ceyx.library_request"),
        with_text("contract_version", "1.0.0"),
        with_text("request", request),
    ];
    all.extend(members);
    written(all)
}
