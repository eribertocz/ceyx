//! The Accipiter of the tests of the server: one that answers only what the test tells it.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use ceyx_accipiter_client::{
    Accipiter, BrakeShare, CallFailure, CallFuture, CallReport, Called, Caller, Catalog, Changed,
    CompactReceipt, News, OfferedValues, OpenedSession, PersonCapabilities, QueryAnswer,
    QueryRequest, RequestIdentifier, SessionOpening, SessionTicket, ValuesRequest,
};
use ceyx_contracts::error::Failure;
use ceyx_text::collation::InterfaceLanguage;

/// An Accipiter that opens nothing.
#[derive(Default)]
pub(in crate::server) struct Told {
    /// Whether it is ready.
    pub(in crate::server) is_ready: AtomicBool,
    /// How many times it was asked whether it is.
    pub(in crate::server) asked: AtomicUsize,
    /// The news it gives; none fails.
    pub(in crate::server) news: Mutex<Option<Changed>>,
    /// The ticket of each request of news.
    pub(in crate::server) tickets: Mutex<Vec<String>>,
    /// The language of each catalog asked for.
    pub(in crate::server) languages: Mutex<Vec<InterfaceLanguage>>,
}

/// One that answers nothing.
pub(in crate::server) fn silent() -> Arc<dyn Accipiter> {
    Arc::new(Told::default())
}

/// The call that ended with `outcome`.
fn ended<'a, T: Send + 'a>(outcome: Option<T>) -> CallFuture<'a, T> {
    Box::pin(std::future::ready(Called {
        outcome: outcome.ok_or(CallFailure::Call(Failure::internal())),
        report: CallReport::default(),
    }))
}

impl Accipiter for Told {
    fn takes_new_tokens(&self, _: BrakeShare) -> Result<(), Failure> {
        Ok(())
    }

    fn ready(&self) -> CallFuture<'_, ()> {
        self.asked.fetch_add(1, Ordering::SeqCst);
        ended(self.is_ready.load(Ordering::SeqCst).then_some(()))
    }

    fn receipt_keys(&self) -> CallFuture<'_, Vec<u8>> {
        ended(None)
    }

    fn capabilities<'a>(&'a self, _: &'a Caller) -> CallFuture<'a, PersonCapabilities> {
        ended(None)
    }

    fn catalog<'a>(
        &'a self,
        _: &'a Caller,
        language: InterfaceLanguage,
    ) -> CallFuture<'a, Catalog> {
        self.languages.lock().unwrap().push(language);
        ended(None)
    }

    fn open_session<'a>(
        &'a self,
        _: &'a Caller,
        _: &'a SessionOpening,
    ) -> CallFuture<'a, OpenedSession> {
        ended(None)
    }

    fn news<'a>(&'a self, _: &'a Caller, ticket: &'a SessionTicket) -> CallFuture<'a, News> {
        self.tickets
            .lock()
            .unwrap()
            .push(ticket.expose().to_owned());
        let changed = *self.news.lock().unwrap();
        ended(changed.map(|changed| News {
            changed,
            usable: true,
        }))
    }

    fn query<'a>(
        &'a self,
        _: &'a Caller,
        _: &'a SessionTicket,
        _: &'a PersonCapabilities,
        _: &'a QueryRequest,
    ) -> CallFuture<'a, QueryAnswer> {
        ended(None)
    }

    fn values<'a>(
        &'a self,
        _: &'a Caller,
        _: &'a SessionTicket,
        _: &'a PersonCapabilities,
        _: &'a ValuesRequest,
    ) -> CallFuture<'a, OfferedValues> {
        ended(None)
    }

    fn receipt<'a>(
        &'a self,
        _: &'a Caller,
        _: &'a RequestIdentifier,
    ) -> CallFuture<'a, Option<CompactReceipt>> {
        ended(None)
    }

    fn session_summary<'a>(
        &'a self,
        _: &'a Caller,
        _: &'a SessionTicket,
    ) -> CallFuture<'a, CompactReceipt> {
        ended(None)
    }

    fn cancel<'a>(&'a self, _: &'a Caller, _: &'a RequestIdentifier) -> CallFuture<'a, ()> {
        ended(None)
    }
}
