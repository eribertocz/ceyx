//! Who asks: the access token of a request and the person it is of. The laboratory never checks
//! a signature and never keeps a token: a case says which one it expects.

use hyper::HeaderMap;
use serde_json::Value;

use crate::case::Case;
use crate::problem::Problem;
use crate::signing::from_base64url;

/// The person of a token that says no subject.
const ANYBODY: &str = "anybody";

/// The person who asks with `headers`, for a case that may expect a token of each one.
///
/// # Errors
///
/// The error Accipiter answers when there is no token, or it is not an expected one.
pub(crate) fn of(headers: &HeaderMap, case: &Case) -> Result<String, Problem> {
    let token = headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .ok_or_else(|| Problem::of("ACC_IDN_TOKEN_MISSING"))?;
    let expects = case.people.values().any(|person| person.token.is_some());
    if !expects {
        return Ok(subject_of(token).unwrap_or_else(|| ANYBODY.to_owned()));
    }
    case.people
        .iter()
        .find(|(_, person)| person.token.as_deref() == Some(token))
        .map(|(name, _)| name.clone())
        .ok_or_else(|| Problem::of("ACC_IDN_TOKEN_INVALID"))
}

/// The subject that `token`, a JWT, says; nothing when it is not one.
fn subject_of(token: &str) -> Option<String> {
    let payload = from_base64url(token.split('.').nth(1)?)?;
    let claims: Value = serde_json::from_slice(&payload).ok()?;
    claims.get("sub")?.as_str().map(str::to_owned)
}
