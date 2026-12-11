//! The answer of the token service (STO-4.20): read by the XML reader of the store, its four
//! values each exactly once at their path; every other element skipped with what it holds.

use super::temporary_set::{AnswerValues, AttemptFailed, TemporarySet};
use super::xml_reader::{XmlEvent, read_events};

/// The root of the answer.
const ROOT: &str = "AssumeRoleWithWebIdentityResponse";

/// The element of the result, under the root.
const RESULT: &str = "AssumeRoleWithWebIdentityResult";

/// The element of the credentials, under the result.
const CREDENTIALS: &str = "Credentials";

/// The names of the four values, under the credentials, in the order of [`AnswerValues`].
const VALUES: [&str; 4] = [
    "AccessKeyId",
    "SecretAccessKey",
    "SessionToken",
    "Expiration",
];

/// The set of the answer `document`.
///
/// # Errors
///
/// [`AttemptFailed`] when the reader refuses `document`, its root is not
/// `AssumeRoleWithWebIdentityResponse`, a value is missing or repeated, or the set refuses a
/// value.
pub(super) fn read_web_identity_answer(document: &[u8]) -> Result<TemporarySet, AttemptFailed> {
    let mut path: Vec<String> = Vec::new();
    let mut values: [Option<String>; 4] = Default::default();
    for event in read_events(document).map_err(|_| AttemptFailed)? {
        match event {
            XmlEvent::Start(name) => {
                path.push(name);
                if path.len() == 1 && path[0] != ROOT {
                    return Err(AttemptFailed);
                }
                if let Some(index) = value_index(&path) {
                    let slot = &mut values[index];
                    if slot.is_some() {
                        return Err(AttemptFailed);
                    }
                    *slot = Some(String::new());
                }
            }
            XmlEvent::End => {
                path.pop();
            }
            XmlEvent::Text(text) => {
                if let Some(slot) = value_index(&path).and_then(|index| values[index].as_mut()) {
                    slot.push_str(&text);
                }
            }
        }
    }
    let [key_identifier, secret_key, session_token, expiry] = values;
    TemporarySet::new(AnswerValues {
        key_identifier: key_identifier.ok_or(AttemptFailed)?,
        secret_key: secret_key.ok_or(AttemptFailed)?,
        session_token: session_token.ok_or(AttemptFailed)?,
        expiry: expiry.ok_or(AttemptFailed)?,
    })
}

/// The index in [`VALUES`] of the element that ends `path`, when it is one of the four values.
fn value_index(path: &[String]) -> Option<usize> {
    match path {
        [root, result, credentials, value]
            if root == ROOT && result == RESULT && credentials == CREDENTIALS =>
        {
            VALUES.iter().position(|name| name == value)
        }
        _ => None,
    }
}
