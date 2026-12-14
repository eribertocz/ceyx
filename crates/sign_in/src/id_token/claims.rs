//! The claims of a token: the members of its payload, picked by name (technology 9.2).

use ceyx_contracts::document::{
    DocumentLimits, MaxDepth, MaxDocumentBytes, Node, read_json_object,
};

/// The largest payload read: the 16 KiB of a whole token (SGN-3.9).
const LARGEST_PAYLOAD: u64 = 16 * 1024;

/// The deepest payload read.
const DEEPEST_PAYLOAD: u32 = 100;

/// What a claim holds.
pub(super) enum Claim<T> {
    /// The claim is absent.
    Absent,
    /// The claim holds a value of the kind asked for.
    Present(T),
    /// The claim holds a value of another kind.
    Other,
}

/// The claims of a token, in the order of its payload.
#[derive(Clone, PartialEq, Eq)]
pub(super) struct Claims(Vec<(String, Node)>);

impl Claims {
    /// The claims of the payload `payload`, or `None` when it is not read as one JSON object.
    pub(super) fn read(payload: &[u8]) -> Option<Self> {
        let limits = DocumentLimits {
            bytes: MaxDocumentBytes::new(LARGEST_PAYLOAD)?,
            depth: MaxDepth::new(DEEPEST_PAYLOAD)?,
        };
        match read_json_object(payload, limits) {
            Ok(Node::Object(members)) => Some(Self(members)),
            _ => None,
        }
    }

    /// The value of the claim `name`.
    pub(super) fn get(&self, name: &str) -> Option<&Node> {
        self.0
            .iter()
            .find(|(found, _)| found == name)
            .map(|(_, value)| value)
    }

    /// The text of the claim `name`.
    pub(super) fn text(&self, name: &str) -> Claim<&str> {
        match self.get(name) {
            None => Claim::Absent,
            Some(Node::Text(value)) => Claim::Present(value),
            Some(_) => Claim::Other,
        }
    }

    /// The integer of the claim `name`.
    pub(super) fn integer(&self, name: &str) -> Claim<i64> {
        match self.get(name) {
            None => Claim::Absent,
            Some(Node::Integer(value)) => Claim::Present(value.get()),
            Some(_) => Claim::Other,
        }
    }
}
