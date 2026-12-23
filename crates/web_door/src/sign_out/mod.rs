//! The handlers of `POST /signout` and `POST /backchannel-logout` (SGN-7.1, SGN-7.2).
//!
//! [`SignOutHandler`] ends the session of the request's cookie through the
//! [`SignOutPorts`] the composition root gives, then answers as `ceyx-sign-in` says
//! (CON-45.6): 200 with `ceyx.sign_out` in the newest contract major (CON-45.9), whose
//! `address` is the sign-out of the provider of the session (REL-5.6), absent without its
//! `end_session_endpoint`, when discovery fails, or when no session says which of several issuers
//! it is; the cookie cleared in every case.
//!
//! [`BackChannelHandler`] reads the one form parameter `logout_token` of an
//! `application/x-www-form-urlencoded` body of at most 16 KiB with its name, and hands the token
//! to the [`BackChannelPorts`] (CON-45.7). A body that cannot be read, or that has no single
//! `logout_token`, answers `CYX_SIGN_TOKEN_INVALID` with 400, as a refused token does. Any
//! cookie of the request is taken away by the door before this handler (SGN-7.2).

mod form;
mod handlers;

pub use handlers::{
    BackChannelHandler, BackChannelPorts, SignOutFuture, SignOutHandler, SignOutPorts,
};

#[cfg(test)]
mod tests;
