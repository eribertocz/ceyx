//! The reasons of a refused sign-in that whoever installs Ceyx can act on (SGN-12.2, SGN-12.3), and
//! a refusal as the log says it (SGN-12.1).

use super::said::ProviderSaid;

/// A reason the guide explains (SGN-12.7). Its names are those of the table of
/// `docs/installation.md`, which a check compares with this file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefusalReason {
    /// The person brought groups and none gives a role (SGN-3.8).
    NoRole,
    /// The claim of the groups is missing or is not a list of texts (SGN-6.3).
    NoGroups,
    /// The discovery document has no answer, an error answer or one that is not a document Ceyx can
    /// use (SGN-2.2).
    DiscoveryFailed,
    /// The keys of the provider cannot be read, and none kept serves (SGN-2.2).
    KeysFailed,
    /// The provider answered the pushed request with an error (SGN-3.4).
    PushedRequestRefused,
    /// The pushed request had no answer, or one without `request_uri` (SGN-3.4).
    PushedRequestFailed,
    /// The answer at the return address carries an error (SGN-3.5).
    ProviderError,
    /// The code could not be exchanged (SGN-3.5).
    ExchangeFailed,
}

impl RefusalReason {
    /// The name of the reason, for the log.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NoRole => "no_role",
            Self::NoGroups => "no_groups",
            Self::DiscoveryFailed => "discovery_failed",
            Self::KeysFailed => "keys_failed",
            Self::PushedRequestRefused => "pushed_request_refused",
            Self::PushedRequestFailed => "pushed_request_failed",
            Self::ProviderError => "provider_error",
            Self::ExchangeFailed => "exchange_failed",
        }
    }
}

/// A refused sign-in as the log says it (SGN-12.1): the name of the refusal, its level and what the
/// provider said. It holds no value of an answer of the provider.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SignInRefusal {
    /// The name.
    name: &'static str,
    /// Whether the installation has something wrong.
    is_warning: bool,
    /// What the provider said.
    said: ProviderSaid,
}

impl SignInRefusal {
    /// The refusal for `reason`, the provider having said `said`: a warning, unless it is something
    /// the person did or is (SGN-12.2, SGN-12.3).
    #[must_use]
    pub fn explained(reason: RefusalReason, said: ProviderSaid) -> Self {
        let is_warning = match reason {
            RefusalReason::NoRole => false,
            RefusalReason::ProviderError => !said.is_of_the_person(),
            _ => true,
        };
        Self {
            name: reason.as_str(),
            is_warning,
            said,
        }
    }

    /// The refusal by the check of Ceyx named `name`, the provider having said `said`.
    pub(crate) const fn by_check(name: &'static str, said: ProviderSaid) -> Self {
        Self {
            name,
            is_warning: false,
            said,
        }
    }

    /// The name of the refusal.
    #[must_use]
    pub const fn name(self) -> &'static str {
        self.name
    }

    /// Whether its line is at level `warn`; otherwise it is at level `info`.
    #[must_use]
    pub const fn is_warning(self) -> bool {
        self.is_warning
    }

    /// What the provider said.
    #[must_use]
    pub const fn said(self) -> ProviderSaid {
        self.said
    }
}
