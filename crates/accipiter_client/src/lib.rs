//! Accipiter client (8.5, number 14): the only module that talks to Accipiter.
//!
//! - [`Accipiter`]: every call Ceyx makes to it. The modules above ask through this port, so that
//!   each is tested without Accipiter.
//! - [`Caller`]: for whom a call is made: their token, whether Accipiter already accepted it and
//!   the share of this server of the brake of SGN-5.7. A token and a ticket show nothing when
//!   printed (ENG-3.10).
//! - [`Called`]: what came of a call, with what its metrics count (ADM-6.11): this module
//!   publishes none.
//! - [`CallFailure`]: an error of Accipiter, kept whole and never renamed (ERR-3.1), or a failure
//!   of the call itself.
//! - [`PersonCapabilities`], [`Catalog`], [`OpenedSession`], [`News`], [`QueryAnswer`]: what
//!   Accipiter answers.

mod caller;
mod capabilities;
mod catalog;
mod failure;
mod outcome;
mod port;
mod query;
mod session;

pub use caller::{AccessToken, BrakeShare, Caller, SessionTicket, TokenStanding};
pub use capabilities::{LaneLimits, PersonCapabilities};
pub use catalog::{Catalog, CatalogIdentity, CatalogItem, CatalogItemKind, PermissionScope};
pub use failure::{CallFailure, NeighborError};
pub use outcome::{CallReport, Called, Retries};
pub use port::{Accipiter, CallFuture};
pub use query::{
    ByteFuture, CompactReceipt, JsonResult, QueryAnswer, QueryRequest, RequestIdentifier,
    ResultBytes, ResultFormat, ResultStream, ValuesRequest,
};
pub use session::{News, OpenedSession, SessionIdentifier, SessionMoment, SessionOpening};

#[cfg(test)]
mod tests;
