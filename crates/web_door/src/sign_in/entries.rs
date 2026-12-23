//! The issuer entries this server signs people in at (REL-5.1), each with its own client, return
//! address and provider, and which of them a request is about: the one a start names (REL-5.4), and
//! the one whose return address an answer arrived at (REL-5.5).

use ceyx_contracts::document::Identifier;
use ceyx_crypto::SignatureAlgorithm;
use ceyx_sign_in::attempt::{AttemptSettings, ClientIdentity, GroupsSource};

use super::provider::ProviderHolder;
use super::query::parameter;

/// The query parameter that names the entry of a start (REL-5.4).
const ISSUER_PARAMETER: &str = "issuer";

/// The settings of an issuer of people that sign-in reads (SGN-2.3, SGN-2.4).
#[derive(Debug)]
pub struct IdentitySettings {
    /// The issuer of the entry.
    pub issuer: String,
    /// Ceyx as a client of the provider (SGN-1.1).
    pub client: ClientIdentity,
    /// The signature algorithms the entry accepts (SGN-3.10).
    pub algorithms: Vec<SignatureAlgorithm>,
    /// Where the groups are read, the `groups_from` of the entry (SGN-2.4).
    pub groups_from: GroupsSource,
    /// The claim that carries the groups, the `groups_claim` of the entry (SGN-2.4).
    pub groups_claim: String,
    /// What is written before each group the issuer sends, the `group_prefix` of the entry
    /// (REL-5.3).
    pub group_prefix: String,
}

/// An issuer entry: what sign-in reads of it, and its provider as this server knows it. The failure
/// of one provider changes nothing for the others (REL-5.1).
pub struct SignInEntry {
    /// The settings of its issuer.
    pub identity: IdentitySettings,
    /// The settings of its attempts: its `id` and its return address (SGN-3.2, REL-5.5).
    pub attempts: AttemptSettings,
    /// Its provider (SGN-2.2).
    pub provider: ProviderHolder,
}

impl SignInEntry {
    /// The `id` of the entry.
    pub(super) const fn id(&self) -> &Identifier {
        &self.attempts.entry
    }
}

/// The entry of `entries` a sign-in started with the request target `target` is at (REL-5.4): the
/// only one, the parameter not read; with several, the one whose `id` the parameter `issuer` holds,
/// or `None` when it is absent, repeated or unknown.
pub(super) fn entry_to_start<'a>(
    entries: &'a [SignInEntry],
    target: &str,
) -> Option<&'a SignInEntry> {
    if let [only] = entries {
        return Some(only);
    }
    let asked = parameter(target, ISSUER_PARAMETER)?;
    entries.iter().find(|entry| entry.id().as_str() == asked)
}

/// The entry of `entries` whose return address is that of the request target `target` of the route
/// `/signin/return/{issuer}` (REL-5.5): one after the first, whose return address has no `id`.
/// `None` when no entry has that return address.
pub(super) fn entry_of_return<'a>(
    entries: &'a [SignInEntry],
    target: &str,
) -> Option<&'a SignInEntry> {
    let path = target.split('?').next().unwrap_or_default();
    let named = path.rsplit('/').next().unwrap_or_default();
    entries
        .iter()
        .skip(1)
        .find(|entry| entry.id().as_str() == named)
}
