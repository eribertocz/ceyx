//! What the routes of sign-in use, and the handler that serves them.

use ceyx_telemetry::{Metrics, Outcome};
use std::sync::Mutex;

use ceyx_activity_log::record::Recording;
use ceyx_clock_and_randomness::{Clock, Randomness};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::Uuid;
use ceyx_http_server::{FoundRoute, Handler, InboundRequest, Reply, ReplyFuture};
use ceyx_index::session::SessionIndex;
use ceyx_roles::RoleGrants;
use ceyx_sign_in::accipiter_token::AccipiterTokens;
use ceyx_sign_in::attempt::{ArrivedAt, ProviderCalls, SignInAttempts, StartLimits};
use ceyx_sign_in::session::{ConfiguredIssuers, SessionLimits, Sessions};
use ceyx_storage::feed::FeedWriter;
use ceyx_storage::sequence::StepWriter;
use ceyx_storage::session::{HeldSessions, SealedSteps, SessionKeys};
use ceyx_storage::store::ObjectStore;

use super::entries::{SignInEntry, entry_of_return};
use super::provider::{KnownProvider, ProviderSource};

/// The path of the start of a sign-in (CON-27.3).
const START_PATH: &str = "/signin";

/// The path of the return address of the first issuer entry (CON-27.3, SGN-3.3, REL-5.5).
const RETURN_PATH: &str = "/signin/return";

/// The path of the return address of every other entry (CON-27.3, REL-5.5).
const RETURN_PATH_OF_ENTRY: &str = "/signin/return/{issuer}";

/// The handler of the start and of the returns of sign-in of one server: what it reads and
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
    /// The issuer entries, in the order of the configuration (REL-5.1).
    pub entries: &'a [SignInEntry],
    /// The limits of starting, which the entries share (SGN-3.19).
    pub limits: &'a Mutex<StartLimits>,
    /// Whether Accipiter takes a new access token (SGN-5.2).
    pub accipiter: &'a dyn AccipiterTokens,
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
    /// The issuers configured, those of `entries` (REL-5.6).
    pub issuers: &'a ConfiguredIssuers,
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
    /// Where the provider of `entry` is read from.
    pub(super) fn provider_source<'b>(&'b self, entry: &'b SignInEntry) -> ProviderSource<'b> {
        ProviderSource {
            calls: self.calls,
            issuer: &entry.identity.issuer,
            groups_from: entry.identity.groups_from,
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
            issuers: self.issuers,
        }
    }

    /// The attempts of the server at `entry`, against its provider `provider` (SGN-3).
    pub(super) fn attempts<'b>(
        &'b self,
        entry: &'b SignInEntry,
        provider: &'b KnownProvider,
    ) -> SignInAttempts<'b> {
        SignInAttempts {
            steps: self.sealed_steps(),
            calls: self.calls,
            provider: &provider.metadata,
            client: &entry.identity.client,
            settings: &entry.attempts,
        }
    }

    /// What an answer that arrived at the return address of `entry` is accepted against (REL-5.5).
    pub(super) fn arrived_at<'b>(&'b self, entry: &'b SignInEntry) -> ArrivedAt<'b> {
        ArrivedAt {
            steps: self.sealed_steps(),
            limits: self.limits,
            entry: entry.id(),
            issuer: &entry.identity.issuer,
            is_only_entry: self.entries.len() == 1,
        }
    }

    /// The answer of a return at the return address of `entry`, or that of an unknown path when no
    /// entry has it (REL-5.5, CON-26.5).
    async fn returned(&self, entry: Option<&SignInEntry>, request: &InboundRequest) -> Reply {
        match entry {
            Some(entry) => self.finish(entry, request).await,
            None => Reply::failure(Failure::new(ErrorCode::HTTP_ROUTE_NOT_FOUND)),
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
                RETURN_PATH => self.returned(self.entries.first(), &request).await,
                RETURN_PATH_OF_ENTRY => {
                    let entry = entry_of_return(self.entries, &request.head.target);
                    self.returned(entry, &request).await
                }
                _ => Reply::failure(Failure::internal()),
            }
        })
    }
}
