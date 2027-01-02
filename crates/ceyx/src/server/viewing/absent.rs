//! The Accipiter of an installation that names none (REL-3.9): it answers nothing.

use ceyx_accipiter_client::{
    Accipiter, BrakeShare, CallFailure, CallFuture, CallReport, Called, Caller, Catalog,
    CompactReceipt, News, OfferedValues, OpenedSession, PersonCapabilities, QueryAnswer,
    QueryRequest, RequestIdentifier, SessionOpening, SessionTicket, ValuesRequest,
};
use ceyx_contracts::error::Failure;
use ceyx_text::collation::InterfaceLanguage;

use super::unavailable;

/// No Accipiter: every call fails as one to a neighbor that is down (ADM-4.3), and nothing leaves.
pub(super) struct NoNeighbor;

/// The answer to every call.
fn nobody<'a, T: Send + 'a>() -> CallFuture<'a, T> {
    Box::pin(std::future::ready(Called {
        outcome: Err(CallFailure::Call(unavailable())),
        report: CallReport::default(),
    }))
}

impl Accipiter for NoNeighbor {
    fn takes_new_tokens(&self, _: BrakeShare) -> Result<(), Failure> {
        Ok(())
    }

    fn ready(&self) -> CallFuture<'_, ()> {
        nobody()
    }

    fn receipt_keys(&self) -> CallFuture<'_, Vec<u8>> {
        nobody()
    }

    fn capabilities<'a>(&'a self, _: &'a Caller) -> CallFuture<'a, PersonCapabilities> {
        nobody()
    }

    fn catalog<'a>(&'a self, _: &'a Caller, _: InterfaceLanguage) -> CallFuture<'a, Catalog> {
        nobody()
    }

    fn open_session<'a>(
        &'a self,
        _: &'a Caller,
        _: &'a SessionOpening,
    ) -> CallFuture<'a, OpenedSession> {
        nobody()
    }

    fn news<'a>(&'a self, _: &'a Caller, _: &'a SessionTicket) -> CallFuture<'a, News> {
        nobody()
    }

    fn query<'a>(
        &'a self,
        _: &'a Caller,
        _: &'a SessionTicket,
        _: &'a PersonCapabilities,
        _: &'a QueryRequest,
    ) -> CallFuture<'a, QueryAnswer> {
        nobody()
    }

    fn values<'a>(
        &'a self,
        _: &'a Caller,
        _: &'a SessionTicket,
        _: &'a PersonCapabilities,
        _: &'a ValuesRequest,
    ) -> CallFuture<'a, OfferedValues> {
        nobody()
    }

    fn receipt<'a>(
        &'a self,
        _: &'a Caller,
        _: &'a RequestIdentifier,
    ) -> CallFuture<'a, Option<CompactReceipt>> {
        nobody()
    }

    fn session_summary<'a>(
        &'a self,
        _: &'a Caller,
        _: &'a SessionTicket,
    ) -> CallFuture<'a, CompactReceipt> {
        nobody()
    }

    fn cancel<'a>(&'a self, _: &'a Caller, _: &'a RequestIdentifier) -> CallFuture<'a, ()> {
        nobody()
    }
}
