//! An ID token received at renewal passes SGN-3.9 to SGN-3.15 and SGN-3.17, without SGN-3.16
//! (SGN-6.5).

use super::tokens::{EXPIRED, OTHER_NONCE, VALID, WITHOUT_NONCE, WITHOUT_SUBJECT};
use super::{after_now, expectations, issuer_keys, nonce};
use crate::attempt::SecretText;
use crate::id_token::{
    ExpectedNonce, IdTokenCheck, IdTokenExpectations, IdTokenRefusal, ValidatedIdToken,
    validate_id_token,
};

/// The validation of `token` as one received at renewal, now.
fn at_renewal(token: &str) -> Result<ValidatedIdToken, IdTokenRefusal> {
    let keys = issuer_keys();
    let nonce = nonce();
    let expected = IdTokenExpectations {
        nonce: ExpectedNonce::NotChecked,
        ..expectations(&keys, &nonce, after_now(0, 0))
    };
    validate_id_token(&SecretText::new(token.to_owned()), &expected)
}

#[test]
fn sgn_6_5_an_id_token_at_renewal_is_not_checked_for_a_nonce() {
    for token in [VALID, OTHER_NONCE, WITHOUT_NONCE] {
        let validated = at_renewal(token).expect("passes without SGN-3.16");
        assert_eq!(validated.subject(), Some("a1b2c3d4-person-0002"));
    }
}

#[test]
fn sgn_6_5_an_id_token_at_renewal_still_passes_the_other_checks() {
    let refusal = |token| at_renewal(token).map(|_| ()).unwrap_err().check();
    assert_eq!(refusal(EXPIRED), IdTokenCheck::Times);
    assert_eq!(refusal(WITHOUT_SUBJECT), IdTokenCheck::Subject);
}

#[test]
fn sgn_3_16_the_nonce_of_the_attempt_is_still_checked_at_sign_in() {
    let keys = issuer_keys();
    let nonce = nonce();
    let refusal = validate_id_token(
        &SecretText::new(WITHOUT_NONCE.to_owned()),
        &expectations(&keys, &nonce, after_now(0, 0)),
    )
    .map(|_| ())
    .unwrap_err();
    assert_eq!(refusal.check(), IdTokenCheck::Nonce);
}
