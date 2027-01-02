//! The calls to Accipiter.

use std::future::Future;
use std::pin::Pin;

use ceyx_contracts::error::Failure;
use ceyx_text::collation::InterfaceLanguage;

use crate::caller::{BrakeShare, Caller, SessionTicket};
use crate::capabilities::PersonCapabilities;
use crate::catalog::Catalog;
use crate::outcome::Called;
use crate::query::{
    CompactReceipt, OfferedValues, QueryAnswer, QueryRequest, RequestIdentifier, ValuesRequest,
};
use crate::session::{News, OpenedSession, SessionOpening};

/// The future of a call. Dropping it closes the call, which cancels in Accipiter what it had asked
/// (CON-9.5).
pub type CallFuture<'a, T> = Pin<Box<dyn Future<Output = Called<T>> + Send + 'a>>;

/// Every call Ceyx makes to Accipiter, each within its time limit (PRF-4) and with the retries of
/// PRF-5 and no other. A failure is always in [`Called::outcome`].
pub trait Accipiter: Send + Sync {
    /// Whether a token Accipiter has not yet accepted may be sent now, this server taking `share` of
    /// the brake (SGN-5.7): a sign-in and a renewal wait until it may. It calls nobody.
    ///
    /// # Errors
    ///
    /// `CYX_SIGN_TOO_MANY_FAILURES` or `CYX_SIGN_ACCIPITER_BRAKED`, with how long is left.
    fn takes_new_tokens(&self, share: BrakeShare) -> Result<(), Failure>;

    /// Whether Accipiter can be reached (`/readyz`, ADM-4.1): with no token, and it says nothing
    /// of its version.
    fn ready(&self) -> CallFuture<'_, ()>;

    /// The document of the keys that sign the receipts, as published, asked with no token
    /// (RCT-2.2).
    fn receipt_keys(&self) -> CallFuture<'_, Vec<u8>>;

    /// The capabilities of `caller` (ADM-4.1, SGN-5.2).
    fn capabilities<'a>(&'a self, caller: &'a Caller) -> CallFuture<'a, PersonCapabilities>;

    /// The catalog of `caller`, its texts in `language` (DSG-9.4).
    fn catalog<'a>(
        &'a self,
        caller: &'a Caller,
        language: InterfaceLanguage,
    ) -> CallFuture<'a, Catalog>;

    /// Opens a session for `caller` (CON-9.10).
    fn open_session<'a>(
        &'a self,
        caller: &'a Caller,
        opening: &'a SessionOpening,
    ) -> CallFuture<'a, OpenedSession>;

    /// The news of the session of `ticket` (CON-14.7).
    fn news<'a>(&'a self, caller: &'a Caller, ticket: &'a SessionTicket) -> CallFuture<'a, News>;

    /// Runs `query` in the session of `ticket`. Its time limit is that of the lane of
    /// `capabilities` (PRF-4.4).
    fn query<'a>(
        &'a self,
        caller: &'a Caller,
        ticket: &'a SessionTicket,
        capabilities: &'a PersonCapabilities,
        query: &'a QueryRequest,
    ) -> CallFuture<'a, QueryAnswer>;

    /// The values of a field in the session of `ticket` (CON-9.14), a query like any other, always
    /// in `json`.
    fn values<'a>(
        &'a self,
        caller: &'a Caller,
        ticket: &'a SessionTicket,
        capabilities: &'a PersonCapabilities,
        values: &'a ValuesRequest,
    ) -> CallFuture<'a, OfferedValues>;

    /// The receipt of the answer `request`, `None` when Accipiter has none (404, RCT-2.7).
    fn receipt<'a>(
        &'a self,
        caller: &'a Caller,
        request: &'a RequestIdentifier,
    ) -> CallFuture<'a, Option<CompactReceipt>>;

    /// The signed summary of the session of `ticket`, which Accipiter gives while it lives
    /// (RCT-4.4).
    fn session_summary<'a>(
        &'a self,
        caller: &'a Caller,
        ticket: &'a SessionTicket,
    ) -> CallFuture<'a, CompactReceipt>;

    /// Cancels the request `request` (CON-9.5); one that already ended is not a failure.
    fn cancel<'a>(
        &'a self,
        caller: &'a Caller,
        request: &'a RequestIdentifier,
    ) -> CallFuture<'a, ()>;
}
