//! Reading the documents of Accipiter: a member Ceyx does not know is ignored, one it needs and does
//! not find makes the answer no document of Accipiter.

use ceyx_contracts::document::{
    DocumentLimits, MaxDepth, MaxDocumentBytes, Node, read_open_json_object,
};

/// The largest document read but a result or a page of the catalog, in bytes.
pub(crate) const MOST_BYTES: u64 = 1_048_576;

/// The largest result in `json` or page of the catalog read, in bytes: Accipiter gives at most
/// 10 000 rows in `json` (Accipiter REC-2.8) and 500 elements in a page (Accipiter DIS-2.4a).
pub(crate) const MOST_LARGE_BYTES: u64 = 67_108_864;

/// The deepest document read (CON-1.13).
const DEEPEST: u32 = 100;

/// The major version of the contracts of Accipiter that Ceyx reads, and the point after it.
const MAJOR: &str = "1.";

/// The JSON object `body` holds; `None` when it holds none.
pub(crate) fn object(body: &[u8]) -> Option<Node> {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(MOST_LARGE_BYTES)?,
        depth: MaxDepth::new(DEEPEST)?,
    };
    read_open_json_object(body, limits).ok()
}

/// The document of the contract `contract` that `body` holds, of any version of the major Ceyx
/// reads.
pub(crate) fn of_contract(body: &[u8], contract: &str) -> Option<Node> {
    let document = object(body)?;
    let is_read = text(&document, "contract") == Some(contract)
        && text(&document, "contract_version")?.starts_with(MAJOR);
    is_read.then_some(document)
}

/// The member `name` of the object `node`.
pub(crate) fn field<'node>(node: &'node Node, name: &str) -> Option<&'node Node> {
    let Node::Object(members) = node else {
        return None;
    };
    members
        .iter()
        .find_map(|(found, value)| (found == name).then_some(value))
}

/// The text of the member `name` of `node`.
pub(crate) fn text<'node>(node: &'node Node, name: &str) -> Option<&'node str> {
    match field(node, name)? {
        Node::Text(text) => Some(text),
        _ => None,
    }
}

/// The integer of the member `name` of `node`.
pub(crate) fn integer(node: &Node, name: &str) -> Option<i64> {
    match field(node, name)? {
        Node::Integer(integer) => Some(integer.get()),
        _ => None,
    }
}

/// The boolean of the member `name` of `node`.
pub(crate) fn boolean(node: &Node, name: &str) -> Option<bool> {
    match field(node, name)? {
        Node::Boolean(value) => Some(*value),
        _ => None,
    }
}

/// The items of the list of the member `name` of `node`.
pub(crate) fn list<'node>(node: &'node Node, name: &str) -> Option<&'node [Node]> {
    match field(node, name)? {
        Node::List(items) => Some(items),
        _ => None,
    }
}

/// The object `node` without its members `names`.
pub(crate) fn without(node: &Node, names: &[&str]) -> Node {
    match node {
        Node::Object(members) => {
            let kept = members
                .iter()
                .filter(|(name, _)| !names.contains(&name.as_str()));
            Node::Object(kept.cloned().collect())
        }
        other => other.clone(),
    }
}
