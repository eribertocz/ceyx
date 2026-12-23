//! Sign-out on every server and back-channel sign-out (SGN-7.1, SGN-7.2).
//!
//! [`Sessions::sign_out`] ends the session of a request's cookie when it is valid, on every
//! server, as any end does: its step and its notice in the feed (SGN-7.1, SGN-4.10).
//! [`sign_out_reply`] answers it (CON-45.6): the cookie cleared in every case, and 200 with
//! `ceyx.sign_out` (CON-45.9). Its `address` is the provider's `end_session_endpoint` with
//! `client_id`, `post_logout_redirect_uri` and, with a valid session and a provider that accepts
//! it, `logout_hint` with the `sid` ([`provider_sign_out_address`], [`SignOutSettings`]), all of
//! the entry of the session (REL-5.6); it has no `address` without that endpoint or when
//! discovery fails. Never `id_token_hint`: no token
//! goes in an address.
//!
//! [`BackChannel::sign_out`] reads a logout token ([`read_logout_token`]): the checks it shares
//! with the ID token (SGN-3.9 to SGN-3.13 and SGN-3.15), the back-channel event in `events`, a
//! `jti`, a `sub` or a `sid`, and no `nonce` (SGN-7.2, CON-45.7). It ends the sessions of that
//! issuer with that `sid`, or of that person without `sid` (REL-5.6), found in the index (SGN-4.10)
//! and ended by the name of their sequence. A pair (`iss`, `jti`) already seen by this server within 10 minutes is
//! ignored ([`SeenLogoutTokens`], CON-45.8). [`back_channel_reply`] answers 200 with no body,
//! or `CYX_SIGN_TOKEN_INVALID` with 400 for a refused token (CON-45.7).
//!
//! SGN-8.8 is built for its 0.2.0 part: there are no program tokens yet, so nothing is marked.
//!
//! Nothing here logs or prints a token, a cookie, a `sid` or a `sub` (SGN-1.3, ENG-3.10).

mod address;
mod back_channel;
mod ending;
mod logout_token;
mod seen;
mod signing_out;

pub use address::{SignOutSettings, provider_sign_out_address, sign_out_reply};
pub use back_channel::{BackChannel, BackChannelOutcome, back_channel_reply};
pub use logout_token::{BACK_CHANNEL_EVENT, LogoutTarget, LogoutToken, read_logout_token};
pub use seen::{SEEN_FOR, SeenLogoutTokens};
pub use signing_out::SignedOut;

#[cfg(doc)]
use crate::session::Sessions;

#[cfg(test)]
mod tests;
