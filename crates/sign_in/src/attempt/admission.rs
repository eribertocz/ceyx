//! The admission of a start by the limits, before the provider is asked for anything (SGN-3.19).

use std::net::IpAddr;
use std::sync::Mutex;
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, Randomness};
use ceyx_contracts::error::Failure;
use ceyx_crypto::sha256;
use ceyx_http_server::CookieValue;

use super::limits::StartLimits;
use super::values::AttemptValues;

/// A start the limits admitted, with the values of its attempt. It counts in the minute of its
/// client address whatever comes after; its attempt is pending until this is dropped, unless
/// [`super::SignInAttempts::start`] stores it (SGN-3.5).
pub struct AdmittedStart<'a> {
    /// The `state`, `nonce` and verifier of the attempt.
    pub(super) values: AttemptValues,
    /// The value of its cookie.
    pub(super) cookie: CookieValue,
    /// The limits.
    limits: &'a Mutex<StartLimits>,
    /// The SHA-256 of the `state`, by which the limits know the attempt.
    state_digest: [u8; 32],
    /// Whether the attempt was stored.
    is_stored: bool,
}

impl<'a> AdmittedStart<'a> {
    /// Admits a start from `client_address` by `limits`, its attempt kept for `life` once it is
    /// stored.
    ///
    /// # Errors
    ///
    /// `CYX_SIGN_TOO_MANY_ATTEMPTS` over a limit; the failure of the randomness port, unchanged.
    pub fn new(
        limits: &'a Mutex<StartLimits>,
        client_address: IpAddr,
        life: Duration,
        ports: (&dyn Clock, &dyn Randomness),
    ) -> Result<Self, Failure> {
        let (clock, randomness) = ports;
        let values = AttemptValues::new(randomness)?;
        let cookie = CookieValue::new(randomness)?;
        let state_digest = sha256(values.state.expose().as_bytes());
        let now = clock.monotonic();
        let expires = now.checked_add(life).ok_or_else(Failure::internal)?;
        limits.lock().map_err(|_| Failure::internal())?.admit(
            client_address,
            state_digest,
            now,
            expires,
        )?;
        Ok(Self {
            values,
            cookie,
            limits,
            state_digest,
            is_stored: false,
        })
    }

    /// Leaves the attempt, now stored, pending until it is used or expires.
    pub(super) fn stays_pending(mut self) {
        self.is_stored = true;
    }
}

impl Drop for AdmittedStart<'_> {
    fn drop(&mut self) {
        if !self.is_stored
            && let Ok(mut limits) = self.limits.lock()
        {
            limits.settle(&self.state_digest);
        }
    }
}
