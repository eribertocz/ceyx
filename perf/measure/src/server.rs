//! What Viewing asks of the server it runs in, with nothing in between: the dashboard, the sessions and
//! the visits are in memory, so that what is measured is what a query costs (PRF-1.5).

use std::collections::BTreeMap;
use std::num::NonZeroU32;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ceyx_accipiter_client::{
    AccessToken, Accipiter, BrakeShare, CallReport, Caller, Catalog, RequestIdentifier,
    TokenStanding,
};
use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{Identity, Instant, Uuid};
use ceyx_delivery::{AskCatalog, CatalogFuture};
use ceyx_receipt_check::{KeysFuture, KeysUnavailable, ReceiptKeys};
use ceyx_roles::Person;
use ceyx_sign_in::session::{OpeningChange, StoredOpening};
use ceyx_storage::sequence::SequenceName;
use ceyx_storage::session::TokenGeneration;
use ceyx_text::collation::InterfaceLanguage;
use ceyx_viewing::{
    AccipiterPass, Dashboards, QueryOutcome, Reader, RecordFuture, ServerFuture, SessionsOfReaders,
    StoredDashboard, ViewingRecords, Visits,
};

/// What a server gives to Viewing.
pub(crate) struct InMemory {
    /// Accipiter.
    pub(crate) accipiter: Arc<dyn Accipiter>,
    /// The one dashboard.
    pub(crate) dashboard: StoredDashboard,
    /// The opening of each session.
    openings: Mutex<BTreeMap<SequenceName, StoredOpening>>,
}

/// The token of the person `subject`: a JWT that the laboratory reads and nobody signed.
fn token_of(subject: &str) -> AccessToken {
    AccessToken::new(format!("measure.{subject}"))
}

/// The caller with the token of `subject`.
fn caller_of(subject: &str) -> Caller {
    Caller {
        token: token_of(subject),
        standing: TokenStanding::Accepted,
        brake: BrakeShare(NonZeroU32::MIN),
    }
}

/// An answer known now.
fn now<'a, T: Send + 'a>(answer: Result<T, Failure>) -> ServerFuture<'a, T> {
    Box::pin(std::future::ready(answer))
}

impl InMemory {
    /// A server of `dashboard` over `accipiter`.
    pub(crate) fn new(accipiter: Arc<dyn Accipiter>, dashboard: StoredDashboard) -> Self {
        Self {
            accipiter,
            dashboard,
            openings: Mutex::default(),
        }
    }

    /// The openings.
    fn openings(&self) -> MutexGuard<'_, BTreeMap<SequenceName, StoredOpening>> {
        self.openings.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Dashboards for InMemory {
    fn published<'a>(
        &'a self,
        _: &'a Reader,
        _: &'a Identifier,
        _: Option<&'a Identity>,
    ) -> ServerFuture<'a, StoredDashboard> {
        now(Ok(self.dashboard.clone()))
    }
}

impl SessionsOfReaders for InMemory {
    fn pass<'a>(&'a self, session: &'a SequenceName) -> ServerFuture<'a, AccipiterPass> {
        let subject = session.as_str().rsplit('/').next().unwrap_or_default();
        now(Ok(AccipiterPass {
            caller: caller_of(subject),
            generation: TokenGeneration::FIRST,
        }))
    }

    fn renewed<'a>(
        &'a self,
        _: &'a SequenceName,
        _: &'a AccipiterPass,
    ) -> ServerFuture<'a, AccipiterPass> {
        now(Err(Failure::new(ErrorCode::SIGN_ACCIPITER_AUDIENCE)))
    }

    fn opening<'a>(
        &'a self,
        session: &'a SequenceName,
        _: &'a str,
    ) -> ServerFuture<'a, Option<StoredOpening>> {
        now(Ok(self.openings().get(session).cloned()))
    }

    fn keep<'a>(
        &'a self,
        session: &'a SequenceName,
        opening: StoredOpening,
    ) -> ServerFuture<'a, ()> {
        self.openings().insert(session.clone(), opening);
        now(Ok(()))
    }

    fn change_opening<'a>(
        &'a self,
        session: &'a SequenceName,
        _: &'a str,
        change: OpeningChange,
    ) -> ServerFuture<'a, ()> {
        if let Some(opening) = self.openings().get_mut(session) {
            change.apply(opening);
        }
        now(Ok(()))
    }

    fn forget<'a>(&'a self, session: &'a SequenceName, _: &'a str) -> ServerFuture<'a, ()> {
        self.openings().remove(session);
        now(Ok(()))
    }
}

impl Visits for InMemory {
    fn visit<'a>(
        &'a self,
        _: &'a Person,
        _: &'a Identifier,
        _: &'a str,
    ) -> ServerFuture<'a, Option<Instant>> {
        now(Ok(None))
    }
}

impl ViewingRecords for InMemory {
    fn receipt_refused<'a>(
        &'a self,
        _: &'a Person,
        _: &'a Uuid,
        _: &'a RequestIdentifier,
    ) -> RecordFuture<'a> {
        now(Ok(()))
    }

    fn query_ended(&self, _: QueryOutcome, _: &CallReport) {}

    fn query_defective(&self, _: &Uuid, _: &RequestIdentifier) {}
}

impl AskCatalog for InMemory {
    fn ask<'a>(
        &'a self,
        person: &'a Person,
        language: InterfaceLanguage,
        _: Option<Arc<Catalog>>,
    ) -> CatalogFuture<'a> {
        Box::pin(async move {
            let caller = caller_of(&person.subject);
            let catalog = self.accipiter.catalog(&caller, language).await.outcome;
            Ok(catalog.ok().map(Arc::new))
        })
    }
}

impl ReceiptKeys for InMemory {
    fn fetch(&self) -> KeysFuture<'_> {
        Box::pin(async move {
            let keys = self.accipiter.receipt_keys().await;
            keys.outcome.map_err(|_| KeysUnavailable)
        })
    }
}
