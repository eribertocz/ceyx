//! The six checks of the claims of an ID token, SGN-3.12 to SGN-3.17, in their order
//! (SGN-3.6). A claim that is not of the kind its check reads fails that check (SGN-1.2).

use std::cmp::Ordering;

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::document::Node;

use super::check::IdTokenCheck;
use super::claim_times::seconds_of;
use super::claims::{Claim, Claims};
use super::validation::{ExpectedNonce, IdTokenExpectations};

/// The tolerance of the times of a token, in seconds (SGN-3.15).
const TOLERANCE_SECONDS: i128 = 60;

/// The nanoseconds of one second.
const NANOSECONDS_PER_SECOND: i128 = 1_000_000_000;

/// The fewest characters of `sub` (SGN-3.17).
const FEWEST_SUBJECT_CHARACTERS: usize = 1;

/// The most characters of `sub` (SGN-3.17).
const MOST_SUBJECT_CHARACTERS: usize = 200;

/// Makes the checks SGN-3.12 to SGN-3.17 on `claims`, in that order (SGN-3.6); SGN-3.16 passes
/// when the `nonce` is not checked (SGN-6.5).
///
/// # Errors
///
/// The first check that fails.
pub(super) fn check_claims(
    claims: &Claims,
    expected: &IdTokenExpectations<'_>,
) -> Result<(), IdTokenCheck> {
    let checks = [
        (IdTokenCheck::Issuer, issuer_is_expected(claims, expected)),
        (
            IdTokenCheck::Audience,
            audience_holds_client(claims, expected),
        ),
        (
            IdTokenCheck::AuthorizedParty,
            authorized_party_is_client(claims, expected),
        ),
        (IdTokenCheck::Times, times_hold(claims, expected.now)),
        (IdTokenCheck::Nonce, nonce_is_expected(claims, expected)),
        (IdTokenCheck::Subject, subject_of(claims).is_some()),
    ];
    checks
        .into_iter()
        .find(|(_, passed)| !passed)
        .map_or(Ok(()), |(check, _)| Err(check))
}

/// Makes the checks SGN-3.12, SGN-3.13 and SGN-3.15 on the claims of a logout token, in that
/// order (SGN-7.2).
///
/// # Errors
///
/// The first check that fails.
pub(super) fn check_logout_claims(
    claims: &Claims,
    expected: &IdTokenExpectations<'_>,
) -> Result<(), IdTokenCheck> {
    let checks = [
        (IdTokenCheck::Issuer, issuer_is_expected(claims, expected)),
        (
            IdTokenCheck::Audience,
            audience_holds_client(claims, expected),
        ),
        (IdTokenCheck::Times, times_hold(claims, expected.now)),
    ];
    checks
        .into_iter()
        .find(|(_, passed)| !passed)
        .map_or(Ok(()), |(check, _)| Err(check))
}

/// SGN-3.12: `iss` equals the configured issuer, by exact text.
fn issuer_is_expected(claims: &Claims, expected: &IdTokenExpectations<'_>) -> bool {
    issuer_of(claims) == Some(expected.issuer)
}

/// The `iss` of `claims`, when it is a text: the issuer of the person (SGN-3.7, SGN-3.12).
pub(super) fn issuer_of(claims: &Claims) -> Option<&str> {
    let Claim::Present(issuer) = claims.text("iss") else {
        return None;
    };
    Some(issuer)
}

/// SGN-3.13: `aud`, one text or a list of texts, contains the client identifier.
fn audience_holds_client(claims: &Claims, expected: &IdTokenExpectations<'_>) -> bool {
    let is_client = |item: &Node| matches!(item, Node::Text(text) if text == expected.client_id);
    match claims.get("aud") {
        Some(Node::List(items)) => {
            items.iter().all(|item| matches!(item, Node::Text(_))) && items.iter().any(is_client)
        }
        Some(single) => is_client(single),
        None => false,
    }
}

/// SGN-3.14: `azp`, when present, equals the client identifier.
fn authorized_party_is_client(claims: &Claims, expected: &IdTokenExpectations<'_>) -> bool {
    match claims.text("azp") {
        Claim::Absent => true,
        Claim::Present(party) => party == expected.client_id,
        Claim::Other => false,
    }
}

/// SGN-3.15: `exp` is present and not passed; `iat` and `nbf`, when present, are not in the
/// future; each with 60 seconds of tolerance, each a JSON number compared exactly. `exp` is
/// passed from its instant on (RFC 7519 section 4.1.4), so with the tolerance from 60 seconds
/// after it on.
fn times_hold(claims: &Claims, now: WallTime) -> bool {
    let now = now.unix_nanoseconds();
    let tolerance = TOLERANCE_SECONDS * NANOSECONDS_PER_SECOND;
    let not_passed = matches!(
        seconds_of(claims, "exp"),
        Claim::Present(end) if end.compare_with_nanoseconds(now.saturating_sub(tolerance)) == Ordering::Greater
    );
    let not_ahead = |name| match seconds_of(claims, name) {
        Claim::Absent => true,
        Claim::Present(instant) => {
            instant.compare_with_nanoseconds(now.saturating_add(tolerance)) != Ordering::Greater
        }
        Claim::Other => false,
    };
    not_passed && not_ahead("iat") && not_ahead("nbf")
}

/// SGN-3.16: `nonce` equals the attempt's; at renewal it is not checked (SGN-6.5).
fn nonce_is_expected(claims: &Claims, expected: &IdTokenExpectations<'_>) -> bool {
    match expected.nonce {
        ExpectedNonce::OfAttempt(attempt) => {
            matches!(claims.text("nonce"), Claim::Present(nonce) if nonce == attempt.expose())
        }
        ExpectedNonce::NotChecked => true,
    }
}

/// SGN-3.17: the `sub` of `claims`, when it is present, of 1 to 200 characters.
pub(super) fn subject_of(claims: &Claims) -> Option<&str> {
    let Claim::Present(subject) = claims.text("sub") else {
        return None;
    };
    let characters = subject.chars().count();
    (FEWEST_SUBJECT_CHARACTERS..=MOST_SUBJECT_CHARACTERS)
        .contains(&characters)
        .then_some(subject)
}
