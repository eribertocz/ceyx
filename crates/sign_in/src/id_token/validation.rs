//! The validation of the ID token (SGN-3.6): the nine checks SGN-3.9 to SGN-3.17, in their
//! order, before anything else is done with it.

use std::fmt;

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::document::Node;
use ceyx_crypto::{JsonWebKeySet, JwsRefusal, SignatureAlgorithm, verify_compact_jws};

use super::check::{IdTokenCheck, IdTokenRefusal};
use super::claim_checks::check_claims;
use super::claims::Claims;
use crate::attempt::SecretText;

/// The most bytes of an ID token: 16 KiB (SGN-3.9).
pub const MOST_TOKEN_BYTES: usize = 16 * 1024;

/// The `nonce` an ID token is checked against (SGN-3.16).
#[derive(Clone, Copy, Debug)]
pub enum ExpectedNonce<'a> {
    /// At sign-in: the `nonce` of the attempt, which the token's must equal (SGN-3.16).
    OfAttempt(&'a SecretText),
    /// At renewal: no `nonce` is checked, since a session keeps none; the other eight checks
    /// are made (SGN-6.5).
    NotChecked,
}

/// What an ID token is checked against: the configuration, the keys of the issuer, the
/// attempt and the instant.
#[derive(Clone, Copy, Debug)]
pub struct IdTokenExpectations<'a> {
    /// The configured issuer, `identity.issuer` (SGN-3.12).
    pub issuer: &'a str,
    /// The client identifier of Ceyx, `identity.client_id` (SGN-3.13, SGN-3.14).
    pub client_id: &'a str,
    /// The signature algorithms the configuration accepts, `identity.algorithms` (SGN-3.10).
    pub algorithms: &'a [SignatureAlgorithm],
    /// The keys of the issuer (SGN-3.11).
    pub keys: &'a JsonWebKeySet,
    /// The `nonce` of the attempt at sign-in, or none at renewal (SGN-3.16, SGN-6.5).
    pub nonce: ExpectedNonce<'a>,
    /// Now, from the clock port (SGN-1.6, SGN-3.15).
    pub now: WallTime,
}

/// The claims of an ID token that passed the nine checks. The token itself is not kept
/// (SGN-1.3), and its `Debug` shows no claim.
#[derive(Clone, PartialEq, Eq)]
pub struct ValidatedIdToken {
    /// The claims.
    claims: Claims,
}

impl ValidatedIdToken {
    /// The value of the claim `name`, or `None` when the token has none.
    #[must_use]
    pub fn claim(&self, name: &str) -> Option<&Node> {
        self.claims.get(name)
    }

    /// The claims.
    pub(super) const fn claims(&self) -> &Claims {
        &self.claims
    }
}

impl fmt::Debug for ValidatedIdToken {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("ValidatedIdToken(..)")
    }
}

/// Validates the ID token `token` against `expected` by the nine checks SGN-3.9 to SGN-3.17,
/// in that order (SGN-3.6): its size and form, its algorithm, its signature with the key of
/// the issuer found by `kid`, then `iss`, `aud`, `azp`, the times, `nonce` and `sub`. With
/// [`ExpectedNonce::NotChecked`], at renewal, the `nonce` is not checked (SGN-6.5). A header
/// with `crit` fails SGN-3.11, and a payload that is not read as one JSON object fails
/// SGN-3.9: it is not a JWT.
///
/// # Errors
///
/// The [`IdTokenRefusal`] of the first check that fails: `CYX_SIGN_FAILED`, with the check for
/// the log and nothing of the token.
pub fn validate_id_token(
    token: &SecretText,
    expected: &IdTokenExpectations<'_>,
) -> Result<ValidatedIdToken, IdTokenRefusal> {
    let claims = verified_claims(token, expected.algorithms, expected.keys)?;
    check_claims(&claims, expected).map_err(IdTokenRefusal::by)?;
    Ok(ValidatedIdToken { claims })
}

/// The claims of `token` once it passes SGN-3.9 to SGN-3.11, in that order: its size and form,
/// its algorithm among `algorithms`, and its signature with the key of `keys` found by `kid`.
///
/// # Errors
///
/// The [`IdTokenRefusal`] of the first of these checks that fails.
pub(super) fn verified_claims(
    token: &SecretText,
    algorithms: &[SignatureAlgorithm],
    keys: &JsonWebKeySet,
) -> Result<Claims, IdTokenRefusal> {
    let token = token.expose();
    if token.len() > MOST_TOKEN_BYTES {
        return Err(IdTokenRefusal::by(IdTokenCheck::SizeAndForm));
    }
    let verified = verify_compact_jws(token, algorithms, keys).map_err(refusal_of)?;
    Claims::read(verified.payload()).ok_or(IdTokenRefusal::by(IdTokenCheck::SizeAndForm))
}

/// The refusal of a token whose JWS was refused as `refusal`: by SGN-3.9, SGN-3.10 or
/// SGN-3.11.
const fn refusal_of(refusal: JwsRefusal) -> IdTokenRefusal {
    match refusal {
        JwsRefusal::NotCompact => IdTokenRefusal::by(IdTokenCheck::SizeAndForm),
        JwsRefusal::AlgorithmNotAccepted => IdTokenRefusal::by(IdTokenCheck::Algorithm),
        JwsRefusal::UnknownKey => IdTokenRefusal::by_unknown_key(),
        JwsRefusal::CriticalHeader | JwsRefusal::KeyDoesNotFit | JwsRefusal::SignatureInvalid => {
            IdTokenRefusal::by(IdTokenCheck::Signature)
        }
    }
}
