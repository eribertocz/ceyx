//! What the two routes of sign-in use, and the handler that serves them.

use ceyx_telemetry::{Metrics, Outcome};
use std::sync::Mutex;

use ceyx_activity_log::record::Recording;
use ceyx_clock_and_randomness::{Clock, Randomness};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::Uuid;
use ceyx_crypto::SignatureAlgorithm;
use ceyx_http_server::{FoundRoute, Handler, InboundRequest, Reply, ReplyFuture};
use ceyx_index::session::SessionIndex;
use ceyx_roles::RoleGrants;
use ceyx_sign_in::attempt::{
    AttemptSettings, ClientIdentity, GroupsSource, ProviderCalls, SignInAttempts, StartLimits,
};
use ceyx_sign_in::session::{SessionLimits, Sessions};
use ceyx_storage::feed::FeedWriter;
use ceyx_storage::sequence::StepWriter;
use ceyx_storage::session::{HeldSessions, SealedSteps, SessionKeys};
use ceyx_storage::store::ObjectStore;

use super::provider::{KnownProvider, ProviderHolder, ProviderSource};

/// The path of the start of a sign-in (CON-27.3).
const START_PATH: &str = "/signin";

/// The path of the return address (CON-27.3, SGN-3.3).
const RETURN_PATH: &str = "/signin/return";

/// The settings of the issuer of people that sign-in reads (SGN-2.3, SGN-2.4).
#[derive(Debug)]
pub struct IdentitySettings {
    /// The configured issuer, `identity.issuer`.
    pub issuer: String,
    /// Ceyx as a client of the provider (SGN-1.1).
    pub client: ClientIdentity,
    /// The signature algorithms the configuration accepts, `identity.algorithms` (SGN-3.10).
    pub algorithms: Vec<SignatureAlgorithm>,
    /// Where the groups are read, `identity.groups_from` (SGN-2.4).
    pub groups_from: GroupsSource,
    /// The claim that carries the groups, `identity.groups_claim` (SGN-2.4).
    pub groups_claim: String,
}

/// The handler of `GET /signin` and `GET /signin/return` of one server: what it reads and
/// writes, each shared with the rest of the server.
pub struct SignInRoutes<'a, 'feed> {
    /// The store.
    pub store: &'a dyn ObjectStore,
    /// The keys of `keys.sessions` (SGN-4.12).
    pub keys: &'a SessionKeys,
    /// The clock port (SGN-1.6).
    pub clock: &'a dyn Clock,
    /// The randomness port (SGN-1.6).
    pub randomness: &'a dyn Randomness,
    /// The feed identity of the server (STO-5.1).
    pub server: Uuid,
    /// The calls to the provider (SGN-2.2).
    pub calls: &'a dyn ProviderCalls,
    /// The provider as this server knows it (SGN-2.2).
    pub provider: &'a ProviderHolder,
    /// The settings of the issuer of people.
    pub identity: &'a IdentitySettings,
    /// The settings of the attempts (SGN-3.2, SGN-3.3).
    pub attempts: &'a AttemptSettings,
    /// The limits of starting (SGN-3.19).
    pub limits: &'a Mutex<StartLimits>,
    /// Which group gives which role (SGN-6).
    pub grants: &'a RoleGrants,
    /// The index of sessions of the server (SGN-4.10).
    pub index: &'a SessionIndex,
    /// The feed of the server (STO-5.1).
    pub feed: &'a tokio::sync::Mutex<FeedWriter<'feed>>,
    /// The sessions the server holds in memory (STO-7.7).
    pub memory: &'a tokio::sync::Mutex<HeldSessions>,
    /// The times a session lives, from the configuration (SGN-2.10, SGN-4.3).
    pub session_limits: SessionLimits,
    /// The recorder of the activity log of the server (ROL-7.1).
    pub recorder: &'a dyn Recording,
    /// Counts one refused `GET /signin/return` in `ceyx_refusals_without_session_total`
    /// (CON-15.9), and each sign-in in `ceyx_sign_ins_total`.
    pub refusals: &'a dyn RefusalCount,
}

/// What counts the refusals of requests without a session (CON-15.9) and the sign-ins (ADM-6.11).
pub trait RefusalCount: Sync {
    /// Counts one more refusal.
    fn refused(&self);

    /// Counts one sign-in that ended with `outcome` in `ceyx_sign_ins_total`: at its return, or
    /// at its start when that failed.
    fn signed_in(&self, outcome: Outcome);
}

impl RefusalCount for Metrics {
    fn refused(&self) {
        self.refusal_without_session();
    }

    fn signed_in(&self, outcome: Outcome) {
        self.sign_in_done(outcome);
    }
}

impl SignInRoutes<'_, '_> {
    /// Where the provider is read from.
    pub(super) fn provider_source(&self) -> ProviderSource<'_> {
        ProviderSource {
            calls: self.calls,
            issuer: &self.identity.issuer,
            groups_from: self.identity.groups_from,
            clock: self.clock,
        }
    }

    /// The sealed steps of the server (STO-7.6).
    pub(super) fn sealed_steps(&self) -> SealedSteps<'_> {
        SealedSteps {
            store: self.store,
            keys: self.keys,
            clock: self.clock,
            randomness: self.randomness,
            server: self.server.clone(),
        }
    }

    /// The writer of the plain steps of the server, for the person's record (SGN-3.20).
    pub(super) fn step_writer(&self) -> StepWriter<'_> {
        StepWriter {
            store: self.store,
            clock: self.clock,
            randomness: self.randomness,
            server: self.server.clone(),
        }
    }

    /// The sessions of the server (SGN-4).
    pub(super) fn sessions(&self) -> Sessions<'_> {
        Sessions {
            steps: self.sealed_steps(),
            index: self.index,
            limits: self.session_limits,
        }
    }

    /// The attempts of the server, against the provider `provider` (SGN-3).
    pub(super) fn attempts<'b>(&'b self, provider: &'b KnownProvider) -> SignInAttempts<'b> {
        SignInAttempts {
            steps: self.sealed_steps(),
            calls: self.calls,
            provider: &provider.metadata,
            client: &self.identity.client,
            settings: self.attempts,
            limits: self.limits,
        }
    }
}

impl Handler for SignInRoutes<'_, '_> {
    fn handle(&self, request: InboundRequest) -> ReplyFuture<'_> {
        Box::pin(async move {
            let path = match &request.route {
                FoundRoute::Route(route) => route.pattern.as_str(),
                FoundRoute::Screen => "",
            };
            match path {
                START_PATH => self.start(&request).await,
                RETURN_PATH => self.finish(&request).await,
                _ => Reply::failure(Failure::internal()),
            }
        })
    }
}
