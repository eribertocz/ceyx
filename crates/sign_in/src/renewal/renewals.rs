//! The renewals of one server: one at a time per session (SGN-5.4), refused or failed
//! (SGN-5.5), and the same person with their groups read again (SGN-6.5, SGN-6.6).

use ceyx_contracts::error::Failure;
use ceyx_crypto::{JsonWebKeySet, SignatureAlgorithm};
use ceyx_roles::RoleGrants;
use ceyx_storage::feed::FeedWriter;
use ceyx_storage::session::{HeldSessions, SessionIdentifier};

use super::outcome::{HeldClaim, Renewal, WatchedClaim};
use super::parts::RenewalStart;
use crate::accipiter_token::AccipiterTokens;
use crate::attempt::{ClientIdentity, GroupsSource, ProviderCalls, ProviderMetadata};
use crate::session::Sessions;

/// What a renewal needs of the configuration: the issuer entry of the session and the roles.
#[derive(Clone, Copy, Debug)]
pub struct RenewalSettings<'a> {
    /// The signature algorithms the entry accepts (SGN-3.10).
    pub algorithms: &'a [SignatureAlgorithm],
    /// The claim of the groups of the entry (SGN-2.4).
    pub groups_claim: &'a str,
    /// Where the groups of the entry are read (SGN-2.4).
    pub groups_from: GroupsSource,
    /// What is written before each group the entry sends, its `group_prefix` (REL-5.3).
    pub group_prefix: &'a str,
    /// The roles the groups give (SGN-6.2).
    pub grants: &'a RoleGrants,
}

/// The renewals of one server at one issuer entry: its sessions, the provider of the entry, its
/// keys and Ceyx as its client.
pub struct Renewals<'a> {
    /// The sessions of the server, with its clock and randomness ports (SGN-1.6).
    pub sessions: Sessions<'a>,
    /// The calls to the provider.
    pub calls: &'a dyn ProviderCalls,
    /// The provider, as discovered (SGN-2.2).
    pub provider: &'a ProviderMetadata,
    /// The signing keys of the provider (SGN-3.11).
    pub keys: &'a JsonWebKeySet,
    /// Ceyx as its client (SGN-1.1).
    pub client: &'a ClientIdentity,
    /// The settings.
    pub settings: &'a RenewalSettings<'a>,
    /// What finds out whether Accipiter takes a renewed token (SGN-5.2).
    pub accipiter: &'a dyn AccipiterTokens,
}

impl Renewals<'_> {
    /// Renews the access token of the session `identifier` when it is due (SGN-5.3), one
    /// renewal at a time (SGN-5.4): this server claims the renewal of the session's token
    /// generation, and renews only when it created the claim; otherwise it watches
    /// ([`Renewal::Watching`]). A claim that does not open ends the session (STO-7.6).
    ///
    /// # Errors
    ///
    /// `CYX_SIGN_REQUIRED` for a session no server gave; the failure of storage, of the
    /// randomness port or of the provider's caller, unchanged.
    pub async fn renew(
        &self,
        feed: &mut FeedWriter<'_>,
        memory: &mut HeldSessions,
        identifier: &SessionIdentifier,
    ) -> Result<Renewal, Failure> {
        let start = self.start_renew(feed, memory, identifier).await?;
        self.ask_and_keep(feed, memory, identifier, start).await
    }

    /// Waits for the result of the claim `watched` of another server (SGN-5.4): the session
    /// renewed or ended by it; or, when the claim has no result after 30 seconds, this server
    /// claims it again after the step it read and renews (STO-7.2).
    ///
    /// # Errors
    ///
    /// Those of [`Renewals::renew`].
    pub async fn watch(
        &self,
        feed: &mut FeedWriter<'_>,
        memory: &mut HeldSessions,
        identifier: &SessionIdentifier,
        watched: WatchedClaim,
    ) -> Result<Renewal, Failure> {
        let start = self.start_watch(feed, memory, identifier, watched).await?;
        self.ask_and_keep(feed, memory, identifier, start).await
    }

    /// Tries again the renewal of the claim `held`, after its pause, while the provider could
    /// not be reached (SGN-5.5): this server claims it again after its own step, so that the
    /// others go on waiting, and refreshes. A session renewed meanwhile by another server is
    /// answered as it is.
    ///
    /// # Errors
    ///
    /// Those of [`Renewals::renew`].
    pub async fn retry(
        &self,
        feed: &mut FeedWriter<'_>,
        memory: &mut HeldSessions,
        identifier: &SessionIdentifier,
        held: HeldClaim,
    ) -> Result<Renewal, Failure> {
        let start = self.start_retry(feed, memory, identifier, held).await?;
        self.ask_and_keep(feed, memory, identifier, start).await
    }

    /// What `start` leaves to do, done with the sessions held.
    async fn ask_and_keep(
        &self,
        feed: &mut FeedWriter<'_>,
        memory: &mut HeldSessions,
        identifier: &SessionIdentifier,
        start: RenewalStart,
    ) -> Result<Renewal, Failure> {
        match start {
            RenewalStart::Answered(renewal) => Ok(*renewal),
            RenewalStart::Ask(claimed) => {
                let asked = self.ask(*claimed).await?;
                self.keep(feed, memory, identifier, asked).await
            }
        }
    }
}
