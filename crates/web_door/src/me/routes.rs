//! What the four routes of the person use, and the handler that serves them.

use ceyx_clock_and_randomness::{Clock, Randomness};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::Uuid;
use ceyx_http_server::{
    FoundRoute, Handler, HttpMethod, InboundRequest, Reply, ReplyFuture, RequestHead,
};
use ceyx_index::session::SessionIndex;
use ceyx_roles::RoleGrants;
use ceyx_sign_in::session::{ConfiguredIssuers, SessionLimits, Sessions, ValidSession};
use ceyx_storage::feed::FeedWriter;
use ceyx_storage::sequence::StepWriter;
use ceyx_storage::session::{HeldSessions, SealedSteps, SessionKeys};
use ceyx_storage::store::ObjectStore;
use ceyx_storage::tree::{KeptTree, NameForm};

/// The end of the path of `GET` and `PATCH /me` (CON-27.3).
const PERSON_PATH: &str = "/me";

/// The end of the path of `GET /me/sessions` (CON-27.3).
const SESSIONS_PATH: &str = "/me/sessions";

/// The end of the pattern of `DELETE /me/sessions/{session}` (CON-27.3).
const SESSION_PATH: &str = "/me/sessions/{session}";

/// The handler of `GET /me`, `PATCH /me`, `GET /me/sessions` and
/// `DELETE /me/sessions/{session}` of one server: what it reads and writes, each shared with
/// the rest of the server.
pub struct MeRoutes<'a, 'feed> {
    /// The store.
    pub store: &'a dyn ObjectStore,
    /// The keys of `keys.sessions` (SGN-4.12).
    pub keys: &'a SessionKeys,
    /// The clock port (ENG-4.2).
    pub clock: &'a dyn Clock,
    /// The randomness port (ENG-4.2).
    pub randomness: &'a dyn Randomness,
    /// The feed identity of the server (STO-5.1).
    pub server: Uuid,
    /// The index of sessions of the server (SGN-4.10).
    pub index: &'a SessionIndex,
    /// The feed of the server (STO-5.1).
    pub feed: &'a tokio::sync::Mutex<FeedWriter<'feed>>,
    /// The sessions the server holds in memory (STO-7.7).
    pub memory: &'a tokio::sync::Mutex<HeldSessions>,
    /// The times a session lives, from the configuration (SGN-2.10, SGN-4.3).
    pub session_limits: SessionLimits,
    /// The issuers configured, those a session may be of (REL-5.6).
    pub issuers: &'a ConfiguredIssuers,
    /// The form of CNV-4.2 of the names of folders, to read the tree (STO-3.13).
    pub forms: &'a dyn NameForm,
    /// Which group grants which role, to know what the person may see (ROL-1.2, CON-19.4).
    pub roles: &'a RoleGrants,
    /// What the server keeps of the folder tree (STO-3.13).
    pub kept: &'a KeptTree,
}

impl MeRoutes<'_, '_> {
    /// The sessions of the server (SGN-4).
    pub(super) fn sessions(&self) -> Sessions<'_> {
        Sessions {
            steps: SealedSteps {
                store: self.store,
                keys: self.keys,
                clock: self.clock,
                randomness: self.randomness,
                server: self.server.clone(),
            },
            index: self.index,
            limits: self.session_limits,
            issuers: self.issuers,
        }
    }

    /// The writer of the plain steps of the server, for the person's record (CON-19.9).
    pub(super) fn step_writer(&self) -> StepWriter<'_> {
        StepWriter {
            store: self.store,
            clock: self.clock,
            randomness: self.randomness,
            server: self.server.clone(),
        }
    }

    /// The session of the request `head`: a valid session is all the four routes ask, since
    /// every role a person signs in with holds `own_activity` (ROL-2.5, CON-44.1).
    ///
    /// # Errors
    ///
    /// Those of [`Sessions::of_request`]: `not_signed_in` without a valid session (SGN-4.5).
    pub(super) async fn session_of(&self, head: &RequestHead) -> Result<ValidSession, Failure> {
        let mut feed = self.feed.lock().await;
        let mut memory = self.memory.lock().await;
        self.sessions()
            .of_request(&mut feed, &mut memory, head)
            .await
    }

    /// The reply to `request`, by its route.
    async fn reply(&self, request: InboundRequest) -> Reply {
        let FoundRoute::Route(route) = &request.route else {
            return Reply::failure(Failure::internal());
        };
        let pattern = route.pattern.as_str();
        match route.method {
            HttpMethod::Get if pattern.ends_with(PERSON_PATH) => self.read(&request.head).await,
            HttpMethod::Patch if pattern.ends_with(PERSON_PATH) => self.change(request).await,
            HttpMethod::Get if pattern.ends_with(SESSIONS_PATH) => {
                self.list_sessions(&request.head).await
            }
            HttpMethod::Delete if pattern.ends_with(SESSION_PATH) => {
                self.end_session(&request.head).await
            }
            _ => Reply::failure(Failure::internal()),
        }
    }
}

impl Handler for MeRoutes<'_, '_> {
    fn handle(&self, request: InboundRequest) -> ReplyFuture<'_> {
        Box::pin(self.reply(request))
    }
}
