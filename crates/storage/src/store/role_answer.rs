//! The last answer of the role endpoint (STO-4.21): a JSON object read by Contracts, whose
//! members `AccessKeyId`, `SecretAccessKey`, `Token` and `Expiration` are texts; every other
//! member is ignored.

use ceyx_contracts::document::{
    DocumentLimits, MaxDepth, MaxDocumentBytes, Node, read_json_object,
};

use super::temporary_set::{AnswerValues, AttemptFailed, TemporarySet};

/// The largest answer of the role endpoint, in bytes (STO-4.21).
pub(super) const LARGEST_ANSWER: u64 = 64 * 1024;

/// The deepest answer read.
const DEEPEST: u32 = 4;

/// The set of the answer `body`.
///
/// # Errors
///
/// [`AttemptFailed`] when the reader refuses `body`, a member is missing or not a text, or the
/// set refuses a value.
pub(super) fn read_role_answer(body: &[u8]) -> Result<TemporarySet, AttemptFailed> {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(LARGEST_ANSWER).ok_or(AttemptFailed)?,
        depth: MaxDepth::new(DEEPEST).ok_or(AttemptFailed)?,
    };
    let Ok(Node::Object(members)) = read_json_object(body, limits) else {
        return Err(AttemptFailed);
    };
    let text = |name: &str| {
        members
            .iter()
            .find_map(|(member, value)| match value {
                Node::Text(text) if member == name => Some(text.clone()),
                _ => None,
            })
            .ok_or(AttemptFailed)
    };
    TemporarySet::new(AnswerValues {
        key_identifier: text("AccessKeyId")?,
        secret_key: text("SecretAccessKey")?,
        session_token: text("Token")?,
        expiry: text("Expiration")?,
    })
}
