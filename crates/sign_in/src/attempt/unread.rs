//! The provider that could not be read: its discovery document or its keys (SGN-2.2, SGN-12.2).

use ceyx_contracts::error::Failure;

use super::provider::provider_unavailable;
use super::reason::{RefusalReason, SignInRefusal};
use super::said::ProviderSaid;

/// Why the provider could not be read, and the failure of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProviderUnread {
    /// The refusal of a sign-in that needed it.
    refusal: SignInRefusal,
    /// The failure.
    failure: Failure,
}

impl ProviderUnread {
    /// The provider gave no answer that serves, having said `said`: `CYX_SIGN_PROVIDER_UNAVAILABLE`.
    pub(super) fn by_provider(reason: RefusalReason, said: ProviderSaid) -> Self {
        Self {
            refusal: SignInRefusal::explained(reason, said),
            failure: provider_unavailable(),
        }
    }

    /// The call itself failed with `failure`, before any answer.
    pub(super) fn by_caller(reason: RefusalReason, failure: Failure) -> Self {
        Self {
            refusal: SignInRefusal::explained(reason, ProviderSaid::default()),
            failure,
        }
    }

    /// The refusal of a sign-in that needed the provider, for the log.
    #[must_use]
    pub const fn refusal(self) -> SignInRefusal {
        self.refusal
    }

    /// The failure: `CYX_SIGN_PROVIDER_UNAVAILABLE`, or that of the calls themselves, unchanged.
    #[must_use]
    pub const fn failure(self) -> Failure {
        self.failure
    }
}
