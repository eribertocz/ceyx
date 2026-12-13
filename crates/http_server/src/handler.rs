//! The handler interface: what the server hands a request that passed the checks 1 to 5 of
//! CON-26.8, and what the handler answers.

use std::future::Future;
use std::net::IpAddr;
use std::pin::Pin;

use uuid::Uuid;

use crate::body::RequestBody;
use crate::reply::Reply;
use crate::request::{ContractMajor, RequestHead};
use crate::route::Route;

/// What a request that passed the checks found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FoundRoute {
    /// A route of the table.
    Route(Route),
    /// A screen path: the entry document of the browser application (CON-27.3).
    Screen,
}

/// A request that passed the checks 1 to 5 of CON-26.8. The checks of its route (step 6) are
/// the handler's: the session, the link, the token or the check of CON-29.2, then the role,
/// then the body.
#[derive(Debug)]
pub struct InboundRequest {
    /// The identifier of the request, which every answer carries (CON-29.5, ERR-6.1).
    pub request_id: Uuid,
    /// The head of the request.
    pub head: RequestHead,
    /// The route found.
    pub route: FoundRoute,
    /// The contract major used, under `/api` and `/program` only (CON-29.4).
    pub contract_major: Option<ContractMajor>,
    /// The address of the client (ADM-8.3).
    pub client_address: IpAddr,
    /// The body, read only when the route asks for it.
    pub body: RequestBody,
}

/// The future of a reply.
pub type ReplyFuture<'handler> = Pin<Box<dyn Future<Output = Reply> + Send + 'handler>>;

/// Answers the requests that passed the checks: one handler serves every route of the table.
pub trait Handler: Send + Sync {
    /// The reply to `request`. A failure is a reply ([`Reply::failure`]): the server writes
    /// its error answer (CON-30.1).
    fn handle(&self, request: InboundRequest) -> ReplyFuture<'_>;
}
