//! The ID token validated, the person and its record at sign-in, and the roles before the
//! session; closed on any doubt (SGN-3.6 to SGN-3.17, SGN-3.20).
//!
//! [`validate_id_token`] makes the nine checks SGN-3.9 to SGN-3.17 on the ID token of an
//! accepted attempt, in their order, before anything else is done with it (SGN-3.6): the
//! first that fails ends the attempt with `CYX_SIGN_FAILED` and names the check for the log
//! ([`IdTokenRefusal`], [`IdTokenCheck`]). What passes is a [`ValidatedIdToken`], which holds
//! the claims and never the token (SGN-1.3). An ID token received at renewal is validated by
//! the same checks but SGN-3.16, since a session keeps no `nonce` ([`ExpectedNonce`], SGN-6.5).
//!
//! [`person_at_sign_in`] gives the person, the pair of the issuer and `sub` (SGN-3.7,
//! [`PersonIdentity`]), with the name and e-mail copied for display only, and works out their
//! role from their groups before any session exists: someone in no configured group gets
//! `CYX_SIGN_NO_ROLE` ([`NoRoleAtSignIn`], SGN-3.8). The groups are read with the prefix of the
//! issuer entry that sent them ([`prefixed_groups`], REL-5.3).
//!
//! [`sign_in_person`] does that, then keeps the minimum of the person (ROL-8.4, CON-19) in the
//! sequence [`person_sequence`] names (STO-2.3): after the roles, so that someone without a
//! role leaves no record, and only when the record changes (SGN-3.20).
//!
//! Closed by default (SGN-1.2): a [`SignedInPerson`] is made only by passing the nine checks
//! and holding a role, and [`sign_in_person`] gives one only once its record is kept, so no
//! failure here ends in a session.
//!
//! [`check_logout_token`] makes on a logout token the checks it shares with the ID token,
//! SGN-3.9 to SGN-3.13 and SGN-3.15, without `azp`, `nonce` and `sub` (SGN-7.2): what passes is
//! a [`CheckedLogoutToken`], whose other claims the back-channel sign-out reads. The issuer it is
//! checked against is the entry its `iss` names ([`stated_issuer`], REL-5.6).
//!
//! Nothing here logs or prints a token or a claim (SGN-1.3, ENG-3.10).

mod check;
mod claim_checks;
mod claim_times;
mod claims;
mod display;
mod logout;
mod person;
mod record;
mod validation;

pub use check::{IdTokenCheck, IdTokenRefusal};
pub(crate) use claim_times::seconds_of;
pub(crate) use claims::{Claim, Claims};
pub use logout::{CheckedLogoutToken, LogoutTokenExpectations, check_logout_token, stated_issuer};
pub(crate) use person::is_list_of_texts;
pub use person::{
    NoRoleAtSignIn, PersonIdentity, SignedInPerson, person_at_sign_in, prefixed_groups,
};
pub use record::{person_sequence, sign_in_person};
pub use validation::{
    ExpectedNonce, IdTokenExpectations, MOST_TOKEN_BYTES, ValidatedIdToken, validate_id_token,
};

#[cfg(test)]
mod tests;
