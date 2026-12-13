//! The ID token validated, the person and its record at sign-in, and the roles before the
//! session; closed on any doubt (SGN-3.6 to SGN-3.17).
//!
//! [`validate_id_token`] makes the nine checks SGN-3.9 to SGN-3.17 on the ID token of an
//! accepted attempt, in their order, before anything else is done with it (SGN-3.6): the
//! first that fails ends the attempt with `CYX_SIGN_FAILED` and names the check for the log
//! ([`IdTokenRefusal`], [`IdTokenCheck`]). What passes is a [`ValidatedIdToken`], which holds
//! the claims and never the token (SGN-1.3).
//!
//! [`person_at_sign_in`] gives the person, the pair of the issuer and `sub` (SGN-3.7,
//! [`PersonIdentity`]), and works out their role from their groups before any session exists:
//! someone in no configured group gets `CYX_SIGN_NO_ROLE` ([`NoRoleAtSignIn`], SGN-3.8).
//!
//! Closed by default (SGN-1.2): a [`SignedInPerson`] is made only by passing the nine checks
//! and holding a role, so no failure here ends in a session.
//!
//! Nothing here logs or prints a token or a claim (SGN-1.3, ENG-3.10).

mod check;
mod claim_checks;
mod claims;
mod person;
mod validation;

pub use check::{IdTokenCheck, IdTokenRefusal};
pub use person::{NoRoleAtSignIn, PersonIdentity, SignedInPerson, person_at_sign_in};
pub use validation::{IdTokenExpectations, MOST_TOKEN_BYTES, ValidatedIdToken, validate_id_token};

#[cfg(test)]
mod tests;
