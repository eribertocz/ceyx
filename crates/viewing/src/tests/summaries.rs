//! The laboratory with the signed summary of a session, which the version of Accipiter it answers as
//! does not publish yet: the test says what each session answers.

use std::sync::{Arc, Mutex};

use ceyx_accipiter_client::{
    Accipiter, BrakeShare, CallFailure, CallFuture, CallReport, Called, Caller, Catalog,
    CompactReceipt, News, OfferedValues, OpenedSession, PersonCapabilities, QueryAnswer,
    QueryRequest, RequestIdentifier, SessionOpening, SessionTicket, ValuesRequest,
};
use ceyx_contracts::error::Failure;
use ceyx_text::collation::InterfaceLanguage;

/// Accipiter with summaries.
pub(super) struct WithSummaries {
    /// The laboratory.
    pub(super) inner: Arc<dyn Accipiter>,
    /// What the summary of a session fails with; `None` while it lives.
    pub(super) ended: Arc<Mutex<Option<CallFailure>>>,
}

impl Accipiter for WithSummaries {
    fn takes_new_tokens(&self, share: BrakeShare) -> Result<(), Failure> {
        self.inner.takes_new_tokens(share)
    }

    fn ready(&self) -> CallFuture<'_, ()> {
        self.inner.ready()
    }

    fn receipt_keys(&self) -> CallFuture<'_, Vec<u8>> {
        self.inner.receipt_keys()
    }

    fn capabilities<'a>(&'a self, caller: &'a Caller) -> CallFuture<'a, PersonCapabilities> {
        self.inner.capabilities(caller)
    }

    fn catalog<'a>(
        &'a self,
        caller: &'a Caller,
        language: InterfaceLanguage,
    ) -> CallFuture<'a, Catalog> {
        self.inner.catalog(caller, language)
    }

    fn open_session<'a>(
        &'a self,
        caller: &'a Caller,
        opening: &'a SessionOpening,
    ) -> CallFuture<'a, OpenedSession> {
        self.inner.open_session(caller, opening)
    }

    fn news<'a>(&'a self, caller: &'a Caller, ticket: &'a SessionTicket) -> CallFuture<'a, News> {
        self.inner.news(caller, ticket)
    }

    fn query<'a>(
        &'a self,
        caller: &'a Caller,
        ticket: &'a SessionTicket,
        capabilities: &'a PersonCapabilities,
        query: &'a QueryRequest,
    ) -> CallFuture<'a, QueryAnswer> {
        self.inner.query(caller, ticket, capabilities, query)
    }

    fn values<'a>(
        &'a self,
        caller: &'a Caller,
        ticket: &'a SessionTicket,
        capabilities: &'a PersonCapabilities,
        values: &'a ValuesRequest,
    ) -> CallFuture<'a, OfferedValues> {
        self.inner.values(caller, ticket, capabilities, values)
    }

    fn receipt<'a>(
        &'a self,
        caller: &'a Caller,
        request: &'a RequestIdentifier,
    ) -> CallFuture<'a, Option<CompactReceipt>> {
        self.inner.receipt(caller, request)
    }

    fn session_summary<'a>(
        &'a self,
        _: &'a Caller,
        ticket: &'a SessionTicket,
    ) -> CallFuture<'a, CompactReceipt> {
        let ended = self.ended.lock().unwrap().clone();
        let outcome = ended.map_or_else(
            || {
                Ok(CompactReceipt(format!(
                    "summary.of.{}",
                    ticket.expose().len()
                )))
            },
            Err,
        );
        let report = CallReport::default();
        Box::pin(std::future::ready(Called { outcome, report }))
    }

    fn cancel<'a>(
        &'a self,
        caller: &'a Caller,
        request: &'a RequestIdentifier,
    ) -> CallFuture<'a, ()> {
        self.inner.cancel(caller, request)
    }
}
