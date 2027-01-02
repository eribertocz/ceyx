//! One case of STO-12.12 on two servers: both renewing one session at once, or the claimant
//! stopped after its claim and the other taking it over (SGN-5.4, STO-7.2).

use std::time::Duration;

use ceyx_clock_and_randomness::MonotonicInstant;
use ceyx_contracts::error::Failure;
use ceyx_sign_in::accipiter_token::NoAccipiter;
use ceyx_sign_in::renewal::{Renewal, RenewalSettings, Renewals};
use ceyx_storage::feed::FeedWriter;
use ceyx_storage::session::HeldSessions;

use crate::installation::Installation;
use crate::provider::TestProvider;
use crate::servers::Server;
use crate::signed::{SignedIn, generation, sign_in};

/// The time between two reads of a session whose renewal another server claimed.
pub(crate) const WATCH_PERIOD: Duration = Duration::from_millis(500);

/// The longest a server watches a claim before the case gives up: twice the 30 seconds of
/// STO-7.2, and more.
const WATCH_LIMIT: Duration = Duration::from_secs(90);

/// What a case of two servers renewing one session at once gave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct AtOnce {
    /// The refreshes the provider was sent, by both servers.
    pub(crate) refreshes: u32,
    /// The generation of the session's tokens at the end; `None` when it ended.
    pub(crate) generation: Option<u64>,
}

/// What a case of a claimant stopped gave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Stopped {
    /// The refreshes the stopped server sent before it stopped.
    pub(crate) claimant_refreshes: u32,
    /// The refreshes the other server sent.
    pub(crate) refreshes: u32,
    /// How long the other server watched the claim before it renewed; `None` when it did not.
    pub(crate) waited: Option<Duration>,
    /// The generation of the session's tokens at the end; `None` when it ended.
    pub(crate) generation: Option<u64>,
}

/// The two servers of a case, the first signing the session in, and the installation.
pub(crate) struct Pair<'a> {
    /// The first server.
    pub(crate) first: &'a Server,
    /// The second server.
    pub(crate) second: &'a Server,
    /// The installation.
    pub(crate) installation: &'a Installation,
    /// The settings of the renewals.
    pub(crate) settings: &'a RenewalSettings<'a>,
}

impl Pair<'_> {
    /// The renewals of `server` with `provider`.
    fn renewals<'a>(&'a self, server: &'a Server, provider: &'a TestProvider) -> Renewals<'a> {
        Renewals {
            sessions: server.sessions(),
            calls: provider,
            provider: &self.installation.provider,
            keys: &self.installation.keys,
            client: &self.installation.client,
            settings: self.settings,
            accipiter: &NoAccipiter,
        }
    }

    /// A session signed in on the first server, renewed by both servers at once, each with its
    /// feed of `feeds`; each one that watches a claim reads the session until it is renewed.
    ///
    /// # Errors
    ///
    /// The failure of storage, of the feed or of the ports.
    pub(crate) async fn at_once(
        &self,
        feeds: (&mut FeedWriter<'_>, &mut FeedWriter<'_>),
    ) -> Result<AtOnce, Failure> {
        let signed = sign_in(self.first).await?;
        let identifier = signed.identifier();
        let providers = (TestProvider::answering(), TestProvider::answering());
        let first = self.renewals(self.first, &providers.0);
        let second = self.renewals(self.second, &providers.1);
        let mut memories = (HeldSessions::new(), HeldSessions::new());
        let (first_feed, second_feed) = feeds;
        let (first_answer, second_answer) = tokio::join!(
            first.renew(first_feed, &mut memories.0, &identifier),
            second.renew(second_feed, &mut memories.1, &identifier),
        );
        let first_answer = settle(&first, first_feed, &mut memories.0, &signed, first_answer?);
        let second_answer = settle(
            &second,
            second_feed,
            &mut memories.1,
            &signed,
            second_answer?,
        );
        let (first_answer, second_answer) = tokio::join!(first_answer, second_answer);
        first_answer?;
        second_answer?;
        Ok(AtOnce {
            refreshes: providers.0.refreshes() + providers.1.refreshes(),
            generation: generation(self.first, &signed).await?,
        })
    }

    /// A session signed in on the first server, whose renewal it claims and then stops, at its
    /// refresh; the second server, with its feed of `feeds`, renews it and watches the claim
    /// until it renews.
    ///
    /// # Errors
    ///
    /// The failure of storage, of the feed or of the ports.
    pub(crate) async fn stopped(
        &self,
        feeds: (&mut FeedWriter<'_>, &mut FeedWriter<'_>),
    ) -> Result<Stopped, Failure> {
        let signed = sign_in(self.first).await?;
        let identifier = signed.identifier();
        let (claimant, other) = (TestProvider::never_answering(), TestProvider::answering());
        let stopping = self.renewals(self.first, &claimant);
        let renewals = self.renewals(self.second, &other);
        let (first_feed, second_feed) = feeds;
        let mut claimant_memory = HeldSessions::new();
        tokio::select! {
            answer = stopping.renew(first_feed, &mut claimant_memory, &identifier) => {
                answer?;
            }
            () = claimant.first_refresh() => {}
        }
        let mut memory = HeldSessions::new();
        let answer = renewals
            .renew(second_feed, &mut memory, &identifier)
            .await?;
        let since = self.second.ports.clock.monotonic();
        let answer = settle(&renewals, second_feed, &mut memory, &signed, answer).await?;
        let waited = matches!(answer, Renewal::Renewed(_))
            .then(|| self.second.ports.clock.monotonic().duration_since(since))
            .flatten();
        Ok(Stopped {
            claimant_refreshes: claimant.refreshes(),
            refreshes: other.refreshes(),
            waited,
            generation: generation(self.first, &signed).await?,
        })
    }
}

/// The answer of `renewals` for `signed` once it no longer watches a claim: `answer` itself, or
/// the answer of watching it every [`WATCH_PERIOD`], for at most [`WATCH_LIMIT`].
///
/// # Errors
///
/// Those of [`Renewals::watch`].
async fn settle(
    renewals: &Renewals<'_>,
    feed: &mut FeedWriter<'_>,
    memory: &mut HeldSessions,
    signed: &SignedIn,
    answer: Renewal,
) -> Result<Renewal, Failure> {
    let clock = renewals.sessions.steps.clock;
    let start: MonotonicInstant = clock.monotonic();
    let mut answer = answer;
    while let Renewal::Watching(watched) = answer {
        let watched_for = clock.monotonic().duration_since(start).unwrap_or_default();
        if watched_for > WATCH_LIMIT {
            return Ok(Renewal::Watching(watched));
        }
        clock.sleep(WATCH_PERIOD).await;
        answer = renewals
            .watch(feed, memory, &signed.identifier(), watched)
            .await?;
    }
    Ok(answer)
}
