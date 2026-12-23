//! The checks of a logout token that it shares with the ID token (SGN-7.2): SGN-3.9 to
//! SGN-3.13 and SGN-3.15, in that order, without `azp`, `nonce` and `sub`.

use std::fmt;

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::document::Node;
use ceyx_crypto::{JsonWebKeySet, SignatureAlgorithm};

use super::check::IdTokenRefusal;
use super::claim_checks::check_logout_claims;
use super::claims::{Claim, Claims};
use super::validation::{ExpectedNonce, IdTokenExpectations, MOST_TOKEN_BYTES, verified_claims};
use crate::attempt::{SecretText, from_base64url};

/// What a logout token is checked against: the configuration, the keys of the issuer and the
/// instant (SGN-7.2).
#[derive(Clone, Copy, Debug)]
pub struct LogoutTokenExpectations<'a> {
    /// The issuer of the entry the token is of (SGN-3.12).
    pub issuer: &'a str,
    /// The client identifier of Ceyx at that entry (SGN-3.13).
    pub client_id: &'a str,
    /// The signature algorithms the entry accepts (SGN-3.10).
    pub algorithms: &'a [SignatureAlgorithm],
    /// The keys of the issuer (SGN-3.11).
    pub keys: &'a JsonWebKeySet,
    /// Now, from the clock port (SGN-1.6, SGN-3.15).
    pub now: WallTime,
}

/// The claims of a logout token that passed SGN-3.9 to SGN-3.13 and SGN-3.15. The token itself
/// is not kept (SGN-1.3), and its `Debug` shows no claim.
#[derive(Clone, PartialEq, Eq)]
pub struct CheckedLogoutToken {
    /// The claims.
    claims: Claims,
}

impl CheckedLogoutToken {
    /// The value of the claim `name`, or `None` when the token has none.
    #[must_use]
    pub fn claim(&self, name: &str) -> Option<&Node> {
        self.claims.get(name)
    }
}

impl fmt::Debug for CheckedLogoutToken {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("CheckedLogoutToken(..)")
    }
}

/// The `iss` the logout token `token` states, not verified: it only picks the issuer entry the
/// token is then checked against, its signature and its `iss` included (REL-5.6). `None` when the
/// token is over 16 KiB, is not in compact form, or its payload is not a JSON object whose `iss` is
/// a text: such a token is of no issuer.
#[must_use]
pub fn stated_issuer(token: &SecretText) -> Option<String> {
    let token = token.expose();
    if token.len() > MOST_TOKEN_BYTES {
        return None;
    }
    let mut parts = token.split('.');
    let (Some(_), Some(payload), Some(_), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return None;
    };
    match Claims::read(&from_base64url(payload)?)?.text("iss") {
        Claim::Present(issuer) => Some(issuer.to_owned()),
        Claim::Absent | Claim::Other => None,
    }
}

/// Checks the logout token `token` against `expected` by SGN-3.9 to SGN-3.13 and SGN-3.15, in
/// that order (SGN-7.2): its size and form, its algorithm, its signature with the key of the
/// issuer found by `kid`, then `iss`, `aud` and the times. `azp`, `nonce` and `sub` are not
/// checked here, nor its `typ`: what a logout token carries is the back-channel sign-out's.
///
/// # Errors
///
/// The [`IdTokenRefusal`] of the first check that fails, with nothing of the token.
pub fn check_logout_token(
    token: &SecretText,
    expected: &LogoutTokenExpectations<'_>,
) -> Result<CheckedLogoutToken, IdTokenRefusal> {
    let claims = verified_claims(token, expected.algorithms, expected.keys)?;
    let as_id_token = IdTokenExpectations {
        issuer: expected.issuer,
        client_id: expected.client_id,
        algorithms: expected.algorithms,
        keys: expected.keys,
        nonce: ExpectedNonce::NotChecked,
        now: expected.now,
    };
    check_logout_claims(&claims, &as_id_token).map_err(IdTokenRefusal::by)?;
    Ok(CheckedLogoutToken { claims })
}
