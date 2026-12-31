//! When the access token of a session is renewed, and when it may be sent (SGN-5.3).

use std::time::Duration;

use ceyx_clock_and_randomness::WallTime;

use crate::accipiter_token::TokenAcceptance;
use crate::session::SessionTokens;

/// How long before the access token expires it is renewed: 60 seconds (SGN-5.3).
pub const RENEWAL_AHEAD: Duration = Duration::from_mins(1);

/// Whether the access token of `tokens` is due for renewal at `now`: 60 seconds or less before
/// it expires (SGN-5.3), and at once when Accipiter refused one it had taken (ERR-3.4). A token whose
/// expiry the provider did not give is never due by time.
#[must_use]
pub fn renewal_due(tokens: &SessionTokens, now: WallTime) -> bool {
    tokens.acceptance == TokenAcceptance::RefusedInUse
        || tokens
            .access_expires
            .is_some_and(|expires| (expires - RENEWAL_AHEAD).is_none_or(|due| due <= now))
}

/// Whether the access token of `tokens` may be sent at `now`: not when Ceyx knows it has
/// expired, from its expiry on (SGN-5.3).
#[must_use]
pub fn access_token_sendable(tokens: &SessionTokens, now: WallTime) -> bool {
    tokens.access_expires.is_none_or(|expires| now < expires)
}
