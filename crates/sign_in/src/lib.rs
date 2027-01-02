//! Sign-in (8.5, number 18): `OpenID Connect` with authorization code and PKCE; Ceyx sessions;
//! token renewal; program tokens.
//!
//! - [`accipiter_token`]: whether Accipiter takes an access token.
//! - [`attempt`]: discovery and the sign-in attempt.
//! - [`id_token`]: the ID token validated and the person at sign-in.
//! - [`session`]: Ceyx sessions and the checks of every request.
//! - [`renewal`]: renewal of the access token.
//! - [`sign_out`]: sign-out on every server and back-channel sign-out.

pub mod accipiter_token;
pub mod attempt;
pub mod id_token;
pub mod renewal;
pub mod session;
pub mod sign_out;
