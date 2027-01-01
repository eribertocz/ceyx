//! The provider as this server knows it: its discovery document and its keys, read at the first
//! sign-in and again with each refresh of the keys (SGN-2.2).

use std::sync::Arc;

use ceyx_clock_and_randomness::Clock;
use ceyx_contracts::error::{Failure, RetryAfterErrorCode, RetryAfterSeconds};
use ceyx_sign_in::attempt::{
    GroupsSource, ProviderCalls, ProviderKeys, ProviderMetadata, ProviderUnread,
};
use tokio::sync::Mutex;

/// The wait of `CYX_SIGN_PROVIDER_UNAVAILABLE` at the start of a sign-in, in seconds (SGN-3.5).
const UNAVAILABLE_WAIT_SECONDS: u32 = 30;

/// The discovery document of the provider and its keys, read together (SGN-2.2).
pub struct KnownProvider {
    /// The discovery document, checked.
    pub metadata: ProviderMetadata,
    /// The signing keys.
    pub keys: ProviderKeys,
}

/// Where the provider is read from: the calls to it, the configured issuer, where the groups
/// come from (SGN-2.4) and the clock port.
pub(super) struct ProviderSource<'a> {
    /// The calls to the provider.
    pub(super) calls: &'a dyn ProviderCalls,
    /// The configured issuer.
    pub(super) issuer: &'a str,
    /// Where the groups are read.
    pub(super) groups_from: GroupsSource,
    /// The clock port.
    pub(super) clock: &'a dyn Clock,
}

/// The provider this server knows, shared by its requests: none before the first read.
#[derive(Default)]
pub struct ProviderHolder {
    /// The provider last read.
    known: Mutex<Option<Arc<KnownProvider>>>,
}

impl ProviderHolder {
    /// A holder that knows no provider yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The provider: the one held while its keys need no refresh, otherwise its discovery
    /// document and keys read again (SGN-2.2).
    ///
    /// # Errors
    ///
    /// Why the read failed (SGN-12.2).
    pub(super) async fn current(
        &self,
        source: &ProviderSource<'_>,
    ) -> Result<Arc<KnownProvider>, ProviderUnread> {
        let mut known = self.known.lock().await;
        if let Some(provider) = known.as_ref()
            && !provider.keys.must_refresh(source.clock.monotonic())
        {
            return Ok(Arc::clone(provider));
        }
        let provider = Arc::new(read(source).await?);
        *known = Some(Arc::clone(&provider));
        Ok(provider)
    }

    /// The provider read again after an ID token was signed with a key `seen` does not hold:
    /// `None` when its keys were read less than 30 seconds ago (SGN-2.2).
    ///
    /// # Errors
    ///
    /// Why the read failed (SGN-12.2).
    pub(super) async fn after_unknown_key(
        &self,
        source: &ProviderSource<'_>,
        seen: &Arc<KnownProvider>,
    ) -> Result<Option<Arc<KnownProvider>>, ProviderUnread> {
        let mut known = self.known.lock().await;
        if let Some(provider) = known.as_ref()
            && !Arc::ptr_eq(provider, seen)
        {
            return Ok(Some(Arc::clone(provider)));
        }
        if !seen
            .keys
            .may_refresh_for_unknown_key(source.clock.monotonic())
        {
            return Ok(None);
        }
        let provider = Arc::new(read(source).await?);
        *known = Some(Arc::clone(&provider));
        Ok(Some(provider))
    }
}

/// The discovery document of `source` and the keys it names.
async fn read(source: &ProviderSource<'_>) -> Result<KnownProvider, ProviderUnread> {
    let (metadata, keys) = ProviderKeys::read_provider(
        source.calls,
        source.issuer,
        source.groups_from,
        source.clock,
    )
    .await?;
    Ok(KnownProvider { metadata, keys })
}

/// The failure of the start of a sign-in whose provider could not be read, whatever the failure
/// of the read: `CYX_SIGN_PROVIDER_UNAVAILABLE` with its wait of 30 seconds (SGN-3.5).
pub(super) fn unavailable_at_start() -> Failure {
    RetryAfterSeconds::new(UNAVAILABLE_WAIT_SECONDS).map_or_else(Failure::internal, |wait| {
        Failure::retry_after(RetryAfterErrorCode::SIGN_PROVIDER_UNAVAILABLE, wait)
    })
}
