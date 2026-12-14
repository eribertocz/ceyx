//! Reading the JSON answers of the provider, which are not contracts: their members are
//! picked by name and the others ignored (technology 9.2).

use ceyx_contracts::document::{
    DocumentLimits, MaxDepth, MaxDocumentBytes, Node, read_json_object,
};

use super::provider::MOST_ANSWER_BYTES;

/// The deepest answer read.
const DEEPEST_ANSWER: u32 = 32;

/// The members of the JSON object `bytes`, or `None` when it is not one within 1 MiB.
pub(super) fn members(bytes: &[u8]) -> Option<Vec<(String, Node)>> {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(MOST_ANSWER_BYTES)?,
        depth: MaxDepth::new(DEEPEST_ANSWER)?,
    };
    match read_json_object(bytes, limits) {
        Ok(Node::Object(members)) => Some(members),
        _ => None,
    }
}

/// The member `name` of `members`.
pub(super) fn member<'a>(members: &'a [(String, Node)], name: &str) -> Option<&'a Node> {
    members
        .iter()
        .find(|(found, _)| found == name)
        .map(|(_, value)| value)
}

/// What a member holds when the member is present.
pub(super) enum Member<T> {
    /// The member is absent.
    Absent,
    /// The member holds a value of the kind asked for.
    Present(T),
    /// The member holds a value of another kind.
    Other,
}

/// The text of the member `name`.
pub(super) fn text<'a>(members: &'a [(String, Node)], name: &str) -> Member<&'a str> {
    match member(members, name) {
        None => Member::Absent,
        Some(Node::Text(value)) => Member::Present(value),
        Some(_) => Member::Other,
    }
}

/// The boolean of the member `name`.
pub(super) fn boolean(members: &[(String, Node)], name: &str) -> Member<bool> {
    match member(members, name) {
        None => Member::Absent,
        Some(Node::Boolean(value)) => Member::Present(*value),
        Some(_) => Member::Other,
    }
}

/// The integer of the member `name`.
pub(super) fn integer(members: &[(String, Node)], name: &str) -> Member<i64> {
    match member(members, name) {
        None => Member::Absent,
        Some(Node::Integer(value)) => Member::Present(value.get()),
        Some(_) => Member::Other,
    }
}

/// The texts of the list of the member `name`; [`Member::Other`] when an item is not a text.
pub(super) fn texts<'a>(members: &'a [(String, Node)], name: &str) -> Member<Vec<&'a str>> {
    match member(members, name) {
        None => Member::Absent,
        Some(Node::List(items)) => items
            .iter()
            .map(|item| match item {
                Node::Text(value) => Some(value.as_str()),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()
            .map_or(Member::Other, Member::Present),
        Some(_) => Member::Other,
    }
}
