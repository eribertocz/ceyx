//! What an access token says of itself (SGN-5.2): its audience and its times.

use std::cmp::Ordering;

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::document::Node;

use super::acceptance::TokenRefusal;
use crate::attempt::{SecretText, from_base64url};
use crate::id_token::{Claim, Claims, seconds_of};

/// The longest a token of Accipiter lives, in nanoseconds (Accipiter IDN-3.9).
const LONGEST_LIFE: i128 = 3_600 * 1_000_000_000;

/// Checks what `token` says for the Accipiter named `resource`, at `now`: `aud` contains that name,
/// a final `/` in one of them only being no difference; `exp` is not passed; and it lives at most an
/// hour.
///
/// # Errors
///
/// The first check it fails.
pub(super) fn check_claims(
    token: &SecretText,
    resource: &str,
    now: WallTime,
) -> Result<(), TokenRefusal> {
    let claims = claims_of(token).ok_or(TokenRefusal::NotReadable)?;
    let is_it = |node: &Node| matches!(node, Node::Text(text) if same_name(text, resource));
    let is_for_accipiter = match claims.get("aud") {
        Some(Node::List(items)) => items.iter().any(is_it),
        Some(node) => is_it(node),
        None => false,
    };
    if !is_for_accipiter {
        return Err(TokenRefusal::Audience);
    }
    let (Claim::Present(expires), Claim::Present(issued)) =
        (seconds_of(&claims, "exp"), seconds_of(&claims, "iat"))
    else {
        return Err(TokenRefusal::NotReadable);
    };
    if expires.compare_with_nanoseconds(now.unix_nanoseconds()) != Ordering::Greater {
        return Err(TokenRefusal::Expired);
    }
    let issued = issued.whole_nanoseconds();
    let latest = issued.and_then(|issued| issued.checked_add(LONGEST_LIFE));
    match latest {
        Some(latest) if expires.compare_with_nanoseconds(latest) != Ordering::Greater => Ok(()),
        _ => Err(TokenRefusal::TooLong),
    }
}

/// The claims of `token`, a compact JWS whose signature is Accipiter's to verify.
fn claims_of(token: &SecretText) -> Option<Claims> {
    let mut parts = token.expose().split('.');
    let (Some(_), Some(payload), Some(_), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return None;
    };
    Claims::read(&from_base64url(payload)?)
}

/// Whether `left` and `right` name the same resource.
fn same_name(left: &str, right: &str) -> bool {
    let without = |name: &str| name.strip_suffix('/').unwrap_or(name).to_owned();
    left == right || without(left) == right || left == without(right)
}
