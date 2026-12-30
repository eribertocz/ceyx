//! The provider's keys, kept and refreshed as Accipiter keeps them (SGN-2.2, Accipiter IDN-4):
//! read again at least every 24 hours, and at most once every 30 seconds for an unknown key.

use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, MonotonicInstant};
use ceyx_crypto::JsonWebKeySet;
use ceyx_http_client::Method;

use super::discovery::{GroupsSource, ProviderMetadata, discover_or_say_why};
use super::provider::{ProviderCalls, ProviderRequest};
use super::reason::RefusalReason;
use super::said::ProviderSaid;
use super::unread::ProviderUnread;

/// The longest the keys are kept before they are read again: 24 hours (SGN-2.2).
pub const KEYS_LONGEST_KEPT: Duration = Duration::from_hours(24);

/// The shortest time between two reads for an unknown key: 30 seconds (SGN-2.2).
pub const UNKNOWN_KEY_PAUSE: Duration = Duration::from_secs(30);

/// The keys of the provider and the instant they were read.
pub struct ProviderKeys {
    /// The signing keys.
    set: JsonWebKeySet,
    /// The monotonic instant of the read.
    read_at: MonotonicInstant,
}

impl ProviderKeys {
    /// Reads the keys at the `jwks_uri` of `metadata`: one `GET`, at most the time of PRF-4
    /// and 1 MiB, no redirect followed (SGN-2.2).
    ///
    /// # Errors
    ///
    /// `keys_failed` (SGN-12.2): `CYX_SIGN_PROVIDER_UNAVAILABLE` when the call gives no answer, the
    /// answer is not 200 or it is not a JSON Web Key Set; the failure of `calls` itself, unchanged.
    pub async fn read(
        calls: &dyn ProviderCalls,
        metadata: &ProviderMetadata,
        clock: &dyn Clock,
    ) -> Result<Self, ProviderUnread> {
        let reason = RefusalReason::KeysFailed;
        let request = ProviderRequest {
            method: Method::Get,
            address: metadata.jwks_uri().to_owned(),
            headers: vec![("Accept".to_owned(), b"application/json".to_vec())],
            body: Vec::new(),
        };
        let outcome = calls
            .call(request)
            .await
            .map_err(|failure| ProviderUnread::by_caller(reason, failure))?;
        let set = match &outcome {
            Ok(reply) if reply.status == 200 => JsonWebKeySet::read(&reply.body).ok(),
            _ => None,
        };
        let set = set
            .ok_or_else(|| ProviderUnread::by_provider(reason, ProviderSaid::in_call(&outcome)))?;
        Ok(Self {
            set,
            read_at: clock.monotonic(),
        })
    }

    /// Reads the discovery document of the configured issuer `issuer`, whose groups are read
    /// from `groups_from`, then the keys it names: at start, and again at each refresh of the
    /// keys (SGN-2.2, SGN-3.21).
    ///
    /// # Errors
    ///
    /// Those of [`discover_or_say_why`] and of [`ProviderKeys::read`].
    pub async fn read_provider(
        calls: &dyn ProviderCalls,
        issuer: &str,
        groups_from: GroupsSource,
        clock: &dyn Clock,
    ) -> Result<(ProviderMetadata, Self), ProviderUnread> {
        let metadata = discover_or_say_why(calls, issuer, groups_from).await?;
        let keys = Self::read(calls, &metadata, clock).await?;
        Ok((metadata, keys))
    }

    /// The signing keys.
    #[must_use]
    pub const fn set(&self) -> &JsonWebKeySet {
        &self.set
    }

    /// Whether the keys must be read again at `now`: 24 hours or more after their read.
    #[must_use]
    pub fn must_refresh(&self, now: MonotonicInstant) -> bool {
        self.age(now) >= KEYS_LONGEST_KEPT
    }

    /// Whether a token signed with a key the set does not hold may have the keys read again
    /// at `now`: 30 seconds or more after their read.
    #[must_use]
    pub fn may_refresh_for_unknown_key(&self, now: MonotonicInstant) -> bool {
        self.age(now) >= UNKNOWN_KEY_PAUSE
    }

    /// The time since the read, at `now`; zero when `now` is not after it.
    fn age(&self, now: MonotonicInstant) -> Duration {
        now.duration_since(self.read_at).unwrap_or_default()
    }
}
