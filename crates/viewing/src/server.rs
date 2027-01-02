//! What Viewing asks of the server it runs in: the published versions, the sessions of the readers
//! and their visits. The composition root wires each to the storage and to the sessions of the server.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use ceyx_accipiter_client::Caller;
use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{DashboardDocument, Identity, Instant};
use ceyx_roles::Person;
use ceyx_sign_in::session::{OpeningChange, StoredOpening};
use ceyx_storage::sequence::SequenceName;
use ceyx_storage::session::TokenGeneration;

use crate::port::Reader;

/// The future of an answer of the server.
pub type ServerFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, Failure>> + Send + 'a>>;

/// A published version of a dashboard, as it is stored: before Delivery.
#[derive(Clone, Debug)]
pub struct StoredDashboard {
    /// Its identity.
    pub version: Identity,
    /// Its definition.
    pub definition: Arc<DashboardDocument>,
}

/// Reads the published versions of dashboards.
pub trait Dashboards: Send + Sync {
    /// The version `version` of `dashboard`, or the published one, when `reader` may view it now: it
    /// is asked again at each call, so that who loses a folder loses its dashboards (ROL-9.2).
    ///
    /// # Errors
    ///
    /// `CYX_LIB_NOT_FOUND`, the same for one that does not exist, one that was never published and
    /// one the reader may not view (CON-13.4); the failure of storage.
    fn published<'a>(
        &'a self,
        reader: &'a Reader,
        dashboard: &'a Identifier,
        version: Option<&'a Identity>,
    ) -> ServerFuture<'a, StoredDashboard>;
}

/// What a session asks Accipiter with: its token now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccipiterPass {
    /// For whom Accipiter is called.
    pub caller: Caller,
    /// The generation of the token (STO-7.2).
    pub generation: TokenGeneration,
}

/// The sessions of the readers: the token of each, and the openings kept with it (CON-9.11).
pub trait SessionsOfReaders: Send + Sync {
    /// The token of `session` now.
    ///
    /// # Errors
    ///
    /// `CYX_SIGN_SESSION_ENDED` once the session ended; `CYX_SIGN_ACCIPITER_AUDIENCE` when its token
    /// is not one Accipiter takes (SGN-5.2); the failure of storage. A token known to have expired is
    /// never given (SGN-5.3).
    fn pass<'a>(&'a self, session: &'a SequenceName) -> ServerFuture<'a, AccipiterPass>;

    /// Accipiter refused the token of `refused`, which it had taken: the token that takes its place,
    /// after one renewal (ERR-3.4). The refused one is never sent again.
    ///
    /// # Errors
    ///
    /// Those of [`SessionsOfReaders::pass`], when no token takes its place.
    fn renewed<'a>(
        &'a self,
        session: &'a SequenceName,
        refused: &'a AccipiterPass,
    ) -> ServerFuture<'a, AccipiterPass>;

    /// The opening `open` of `session`, `None` when it has none that lives: one this server does not
    /// know is looked for in storage first (CON-9.11, STO-7.9).
    ///
    /// # Errors
    ///
    /// `CYX_SIGN_SESSION_ENDED` once the session ended; the failure of storage.
    fn opening<'a>(
        &'a self,
        session: &'a SequenceName,
        open: &'a str,
    ) -> ServerFuture<'a, Option<StoredOpening>>;

    /// Keeps `opening`, a new one, with `session`.
    ///
    /// # Errors
    ///
    /// As [`SessionsOfReaders::opening`].
    fn keep<'a>(
        &'a self,
        session: &'a SequenceName,
        opening: StoredOpening,
    ) -> ServerFuture<'a, ()>;

    /// Makes `change` in the opening `open` of `session`; nothing when it is no longer there.
    ///
    /// # Errors
    ///
    /// As [`SessionsOfReaders::opening`].
    fn change_opening<'a>(
        &'a self,
        session: &'a SequenceName,
        open: &'a str,
        change: OpeningChange,
    ) -> ServerFuture<'a, ()>;

    /// Forgets the opening `open` of `session`.
    ///
    /// # Errors
    ///
    /// As [`SessionsOfReaders::opening`].
    fn forget<'a>(&'a self, session: &'a SequenceName, open: &'a str) -> ServerFuture<'a, ()>;
}

/// The visits of people to dashboards (CON-19.7).
pub trait Visits: Send + Sync {
    /// Records that `person` opened `dashboard` now, on the publication `publication`, and gives the
    /// visit before this one, if any.
    ///
    /// # Errors
    ///
    /// The failure of storage: the opening goes on without it.
    fn visit<'a>(
        &'a self,
        person: &'a Person,
        dashboard: &'a Identifier,
        publication: &'a str,
    ) -> ServerFuture<'a, Option<Instant>>;
}
