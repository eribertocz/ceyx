//! The handler of `GET /api/v1/capabilities` (CON-12.1, CON-29.6): the document of the role
//! that asks, with its identity, or 304 when the request names that identity.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, WallTime};
use ceyx_contracts::document::DocumentIdentity;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::Instant;
use ceyx_http_server::{
    ContractMajor, Handler, InboundRequest, Reply, ReplyBody, ReplyFuture, RequestHead, Status,
};
use ceyx_roles::Role;

use super::document::{capabilities_bytes, capabilities_document};
use super::held::{HeldDocument, HeldDocuments};
use super::values::CapabilitiesValues;

/// The header of a conditional request (CON-29.6).
const IF_NONE_MATCH_HEADER: &str = "If-None-Match";

/// The nanoseconds of a millisecond.
const NANOSECONDS_PER_MILLISECOND: i128 = 1_000_000;

/// The future of the role of a request.
pub type RoleFuture<'request> =
    Pin<Box<dyn Future<Output = Result<Role, Failure>> + Send + 'request>>;

/// The role of the session of a request, which the composition root gives (SGN-4.5).
pub trait RoleOfRequest: Send + Sync {
    /// The role of the session of `head`.
    ///
    /// # Errors
    ///
    /// The failure of the session check of the request: `not_signed_in` without a valid
    /// session (SGN-4.5), or the failure of storage.
    fn role_of<'request>(&'request self, head: &'request RequestHead) -> RoleFuture<'request>;
}

/// The handler of `GET /api/v1/capabilities`.
pub struct CapabilitiesHandler {
    /// What the document is built from.
    values: CapabilitiesValues,
    /// The clock port (ENG-4.2).
    clock: Arc<dyn Clock>,
    /// The role of the session of a request.
    roles: Arc<dyn RoleOfRequest>,
    /// The documents kept until their `keep_until`.
    held: HeldDocuments,
}

impl CapabilitiesHandler {
    /// The handler that builds the document from `values`, at the time of `clock`, for the
    /// role `roles` gives.
    #[must_use]
    pub fn new(
        values: CapabilitiesValues,
        clock: Arc<dyn Clock>,
        roles: Arc<dyn RoleOfRequest>,
    ) -> Self {
        Self {
            values,
            clock,
            roles,
            held: HeldDocuments::default(),
        }
    }

    /// The reply to `request`.
    async fn reply(&self, request: InboundRequest) -> Reply {
        let role = match self.roles.role_of(&request.head).await {
            Ok(role) => role,
            Err(failure) => return Reply::failure(failure),
        };
        let major = request.contract_major.unwrap_or(ContractMajor::NEWEST);
        let now = self.clock.wall_time();
        let held = self.held.current(role, major, now, || {
            made_document(&self.values, role, major, now)
        });
        match held {
            Ok(held) => document_reply(&request.head, held),
            Err(failure) => Reply::failure(failure),
        }
    }
}

impl Handler for CapabilitiesHandler {
    fn handle(&self, request: InboundRequest) -> ReplyFuture<'_> {
        Box::pin(self.reply(request))
    }
}

/// The document of `role` in `major`, made at `now`, kept until `values.keep` later, in whole
/// milliseconds (CON-1.12, CON-12.3).
///
/// # Errors
///
/// `CYX_INTERNAL` when that instant cannot be written, or when the document is over a limit
/// of CON-12.9.
pub(super) fn made_document(
    values: &CapabilitiesValues,
    role: Role,
    major: ContractMajor,
    now: WallTime,
) -> Result<HeldDocument, Failure> {
    let keep_until = later(now, values.keep).ok_or_else(Failure::internal)?;
    let instant = keep_until
        .rfc3339()
        .and_then(|text| Instant::parse(&text))
        .ok_or_else(Failure::internal)?;
    let document = capabilities_document(values, role, major, instant)?;
    let bytes = capabilities_bytes(&document)?;
    let identity = DocumentIdentity::of(&bytes, &ceyx_crypto::sha256);
    Ok(HeldDocument {
        bytes,
        identity,
        keep_until,
    })
}

/// `keep` after `now`, rounded toward the past to a whole millisecond, or `None` when it does
/// not fit.
fn later(now: WallTime, keep: Duration) -> Option<WallTime> {
    let kept = i128::try_from(keep.as_nanos()).ok()?;
    let until = now.unix_nanoseconds().checked_add(kept)?;
    let whole = until.div_euclid(NANOSECONDS_PER_MILLISECOND) * NANOSECONDS_PER_MILLISECOND;
    Some(WallTime::from_unix_nanoseconds(whole))
}

/// The answer for `document` to the request `head`: 304 with no body when `If-None-Match` names
/// its identity, the document otherwise; both with the identity (CON-29.6).
fn document_reply(head: &RequestHead, document: HeldDocument) -> Reply {
    let reply = if names_identity(head, &document.identity) {
        Reply::new(Status::NotModified, ReplyBody::Empty)
    } else {
        Reply::new(Status::Ok, ReplyBody::Json(document.bytes))
    };
    reply.with_identity(document.identity)
}

/// Whether an `If-None-Match` of `head` lists the entity tag of `identity`, written exactly as
/// the `ETag` that carries it.
fn names_identity(head: &RequestHead, identity: &DocumentIdentity) -> bool {
    let entity_tag = format!("\"{}\"", identity.as_str());
    head.headers
        .iter()
        .filter(|(name, _)| name.eq_ignore_ascii_case(IF_NONE_MATCH_HEADER))
        .filter_map(|(_, value)| std::str::from_utf8(value).ok())
        .flat_map(|value| value.split(','))
        .any(|tag| tag.trim() == entity_tag)
}
