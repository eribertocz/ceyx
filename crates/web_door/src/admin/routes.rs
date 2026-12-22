//! What the routes of Administration use, and the handler that serves them (CON-67.1).

use std::time::Duration;

use ceyx_activity_log::record::Recorder;
use ceyx_clock_and_randomness::{Clock, Randomness};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::Uuid;
use ceyx_crypto::JsonWebKeySet;
use ceyx_http_server::{FoundRoute, Handler, InboundRequest, Reply, ReplyFuture};
use ceyx_index::library::{Freshness, LibraryIndex};
use ceyx_roles::Action;
use ceyx_storage::feed::FeedWriter;
use ceyx_storage::removal::CondemnedContent;
use ceyx_storage::sequence::StepWriter;
use ceyx_storage::store::ObjectStore;
use ceyx_storage::tree::NameForm;

use super::asker::{AdminAsker, AdminSessions};
use super::groups::NamedGroups;
use super::health::HealthPorts;
use super::path::AdminRoute;
use crate::cursor::CursorKeys;

/// The handler of the routes under `/api/v1/admin` of one server: what they read and write,
/// each shared with the rest of the server.
pub struct AdminRoutes<'a, 'feed> {
    /// The store, which a download keeps while it is streamed (CON-67.7).
    pub store: &'static dyn ObjectStore,
    /// The clock port (ENG-4.2).
    pub clock: &'a dyn Clock,
    /// The randomness port (ENG-4.2).
    pub randomness: &'a dyn Randomness,
    /// The feed identity of the server (STO-5.1).
    pub server: Uuid,
    /// The feed of the server (STO-5.1).
    pub feed: &'a tokio::sync::Mutex<FeedWriter<'feed>>,
    /// The recorder of the server (CON-15.4, ADM-1.2).
    pub recorder: &'a Recorder<'a>,
    /// The sessions of the server.
    pub sessions: &'a dyn AdminSessions,
    /// The index of the library, for the personal folders (ROL-8.3).
    pub library: &'a LibraryIndex,
    /// Whether the index may answer (STO-5.10).
    pub freshness: &'a (dyn Freshness + Sync),
    /// The form of CNV-4.2 of the names of folders (STO-3.13).
    pub forms: &'a dyn NameForm,
    /// The condemned content the index holds (STO-9.6).
    pub condemned: &'a dyn CondemnedContent,
    /// The depth of folders (CON-17.8).
    pub levels: usize,
    /// How long an item stays in the trash bin: `keep.trash` (CON-66.1).
    pub keep_trash: Duration,
    /// When a personal folder is unused: `keep.unused_personal_folders` (CFG-6.10).
    pub keep_unused: Duration,
    /// How long the activity records are kept: `keep.activity`, in days (CON-67.6).
    pub keep_activity_days: u32,
    /// The groups the configuration names (CON-67.3).
    pub groups: &'a NamedGroups,
    /// The keys of the cursors (CON-31.2).
    pub cursors: &'a CursorKeys,
    /// What Health reads (CON-67.5).
    pub health: &'a dyn HealthPorts,
    /// The published keys the digests of the log are verified with (CON-15.12).
    pub published_keys: &'a JsonWebKeySet,
}

impl AdminRoutes<'_, '_> {
    /// The writer of the plain steps of the server.
    pub(super) fn step_writer(&self) -> StepWriter<'_> {
        StepWriter {
            store: self.store,
            clock: self.clock,
            randomness: self.randomness,
            server: self.server.clone(),
        }
    }

    /// The reply to `request`, by its route.
    async fn reply(&self, request: InboundRequest) -> Reply {
        let FoundRoute::Route(route) = &request.route else {
            return Reply::failure(Failure::internal());
        };
        let Some(admin) = AdminRoute::of(route.method, &request.head.target) else {
            return Reply::failure(Failure::new(ErrorCode::HTTP_ROUTE_NOT_FOUND));
        };
        let asker = match self.sessions.asker_of(&request.head).await {
            Ok(asker) => asker,
            Err(failure) => return Reply::failure(failure),
        };
        if !asker.may(admin.action()) {
            return self.refused(&asker, &admin, request.request_id).await;
        }
        self.serve(&asker, admin, request).await
    }

    /// The answer of the route `admin` to `request` of `asker`, who holds its action.
    async fn serve(&self, asker: &AdminAsker, admin: AdminRoute, request: InboundRequest) -> Reply {
        let target = request.head.target.clone();
        let answer = match admin {
            AdminRoute::People => self.people(asker, &target).await,
            AdminRoute::Sessions(person) => self.person_sessions(asker, person.as_ref()).await,
            AdminRoute::EndSession(person, handle) => {
                self.end_person_session(asker, person.as_ref(), &handle, request.request_id)
                    .await
            }
            AdminRoute::Forget(person) => {
                self.forget(asker, person.as_ref(), request.request_id)
                    .await
            }
            AdminRoute::PersonalFolders => self.personal_folders(asker, &target).await,
            AdminRoute::Health => self.health_reply().await,
            AdminRoute::Verify => self.verify(request).await,
            AdminRoute::Download => self.download(&target),
        };
        answer.unwrap_or_else(Reply::failure)
    }
}

impl AdminRoute {
    /// The action of the route (CON-67.1).
    pub(super) const fn action(&self) -> Action {
        match self {
            Self::People | Self::Sessions(_) | Self::EndSession(..) | Self::Forget(_) => {
                Action::People
            }
            Self::PersonalFolders => Action::LibraryAdmin,
            Self::Health => Action::Operate,
            Self::Verify | Self::Download => Action::Activity,
        }
    }
}

impl Handler for AdminRoutes<'_, '_> {
    fn handle(&self, request: InboundRequest) -> ReplyFuture<'_> {
        Box::pin(self.reply(request))
    }
}
