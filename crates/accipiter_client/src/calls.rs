//! Each call of the port, as the requests of Accipiter's API that answer it.

use ceyx_contracts::document::{Node, canonical_bytes};
use ceyx_contracts::error::Failure;
use ceyx_http_client::{Method, OpenAnswer, OutboundCall, ResultTimeLimit};
use ceyx_text::collation::InterfaceLanguage;

use crate::ask::{Ask, path_of};
use crate::caller::{BrakeShare, Caller, SessionTicket};
use crate::capabilities::{PersonCapabilities, read_capabilities};
use crate::catalog::Catalog;
use crate::client::AccipiterClient;
use crate::course::{Course, unreadable};
use crate::document::{MOST_LARGE_BYTES, without};
use crate::failure::CallFailure;
use crate::outcome::Called;
use crate::port::{Accipiter, CallFuture};
use crate::query::{
    CompactReceipt, OfferedValues, QueryAnswer, QueryRequest, RequestIdentifier, ResultFormat,
    ResultStream, ValuesRequest,
};
use crate::result::{read_result, read_values};
use crate::session::{News, OpenedSession, SessionOpening, opening_body, read_news, read_session};
use crate::stream::ArrivingResult;

/// The member of a query that names the format of its result (Accipiter REC-2.8).
const RESULT_FORMAT: &str = "result_format";

/// The code of a receipt that does not exist, or is not of the caller (Accipiter API-4.2).
const RECEIPT_NOT_FOUND: &str = "ACC_RCP_NOT_FOUND";

/// The code of a request that ended long ago (Accipiter API-6.4).
const REQUEST_NOT_FOUND: &str = "ACC_REC_REQUEST_NOT_FOUND";

/// The most times the catalog is asked from its first page, because it changed between two pages
/// (Accipiter DIS-2.4b).
const MOST_CATALOG_READS: u32 = 3;

/// The code of a page that is no longer one of the catalog in force.
const CURSOR_INVALID: &str = "ACC_DIS_CURSOR_INVALID";

impl Accipiter for AccipiterClient {
    fn takes_new_tokens(&self, share: BrakeShare) -> Result<(), Failure> {
        self.brake.admit_new(share, self.clock.monotonic())
    }

    fn ready(&self) -> CallFuture<'_, ()> {
        let ask = small(Method::Get, "/readyz", None);
        Box::pin(self.read(Ok(ask), |_| Some(())))
    }

    fn receipt_keys(&self) -> CallFuture<'_, Vec<u8>> {
        let path = "/.well-known/accipiter-receipt-keys".to_owned();
        let ask = Ask::new(OutboundCall::AccipiterReceiptKeys, Method::Get, path, None);
        Box::pin(self.read(Ok(ask), |body| Some(body.to_vec())))
    }

    fn capabilities<'a>(&'a self, caller: &'a Caller) -> CallFuture<'a, PersonCapabilities> {
        let ask = small(Method::Get, "/v1/capabilities", Some(caller));
        Box::pin(self.read(Ok(ask), read_capabilities))
    }

    fn catalog<'a>(
        &'a self,
        caller: &'a Caller,
        language: InterfaceLanguage,
    ) -> CallFuture<'a, Catalog> {
        Box::pin(async move {
            let mut course = Course::new(self);
            let mut outcome = self.catalog_pages(&mut course, caller, language).await;
            for _ in 1..MOST_CATALOG_READS {
                if !matches!(&outcome, Err(failure) if is_code(failure, CURSOR_INVALID)) {
                    break;
                }
                outcome = self.catalog_pages(&mut course, caller, language).await;
            }
            course.end(outcome)
        })
    }

    fn open_session<'a>(
        &'a self,
        caller: &'a Caller,
        opening: &'a SessionOpening,
    ) -> CallFuture<'a, OpenedSession> {
        let ask = small(Method::Post, "/v1/sessions", Some(caller));
        Box::pin(self.read(Ok(ask.with_body(opening_body(opening))), read_session))
    }

    fn news<'a>(&'a self, caller: &'a Caller, ticket: &'a SessionTicket) -> CallFuture<'a, News> {
        let ask = small(Method::Get, "/v1/sessions/current/news", Some(caller));
        Box::pin(self.read(Ok(ask.in_session(ticket)), read_news))
    }

    fn query<'a>(
        &'a self,
        caller: &'a Caller,
        ticket: &'a SessionTicket,
        capabilities: &'a PersonCapabilities,
        query: &'a QueryRequest,
    ) -> CallFuture<'a, QueryAnswer> {
        Box::pin(async move {
            let path = "/v1/query".to_owned();
            let call = result_call(capabilities);
            let ask = Ask::new(call, Method::Post, path, Some(caller))
                .in_session(ticket)
                .with_body(query_body(query));
            let mut course = Course::new(self);
            let outcome = answer_of(&mut course, ask, query.format).await;
            course.end(outcome)
        })
    }

    fn values<'a>(
        &'a self,
        caller: &'a Caller,
        ticket: &'a SessionTicket,
        capabilities: &'a PersonCapabilities,
        values: &'a ValuesRequest,
    ) -> CallFuture<'a, OfferedValues> {
        let path = "/v1/values".to_owned();
        let call = result_call(capabilities);
        let ask = Ask::new(call, Method::Post, path, Some(caller))
            .in_session(ticket)
            .with_body(canonical_bytes(&values.body))
            .at_most(MOST_LARGE_BYTES);
        Box::pin(self.read(Ok(ask), read_values))
    }

    fn receipt<'a>(
        &'a self,
        caller: &'a Caller,
        request: &'a RequestIdentifier,
    ) -> CallFuture<'a, Option<CompactReceipt>> {
        let ask = of_request(Method::Get, "/v1/receipts", request, caller);
        Box::pin(async move {
            let answered = self.read(ask, |body| read_receipt(body).map(Some)).await;
            Called {
                outcome: unless(answered.outcome, RECEIPT_NOT_FOUND, None),
                ..answered
            }
        })
    }

    fn session_summary<'a>(
        &'a self,
        caller: &'a Caller,
        ticket: &'a SessionTicket,
    ) -> CallFuture<'a, CompactReceipt> {
        let ask = small(Method::Get, "/v1/sessions/current/summary", Some(caller));
        Box::pin(self.read(Ok(ask.in_session(ticket)), read_receipt))
    }

    fn cancel<'a>(
        &'a self,
        caller: &'a Caller,
        request: &'a RequestIdentifier,
    ) -> CallFuture<'a, ()> {
        let ask = of_request(Method::Delete, "/v1/requests", request, caller);
        Box::pin(async move {
            let answered = self.read(ask, |_| Some(())).await;
            Called {
                outcome: unless(answered.outcome, REQUEST_NOT_FOUND, ()),
                ..answered
            }
        })
    }
}

/// The request `method` of `path` for `caller`, whose answer is a small document (PRF-4.3).
fn small<'a>(method: Method, path: &str, caller: Option<&'a Caller>) -> Ask<'a> {
    Ask::new(OutboundCall::Accipiter, method, path.to_owned(), caller)
}

/// The request `method` about `request`, in `folder`, for `caller`.
fn of_request<'a>(
    method: Method,
    folder: &str,
    request: &RequestIdentifier,
    caller: &'a Caller,
) -> Result<Ask<'a>, CallFailure> {
    let path = path_of(folder, request).map_err(CallFailure::Call)?;
    Ok(small(method, &path, Some(caller)))
}

/// The receipt `body` is: a compact JWS, which is text and is not verified here (RCT-1.2).
fn read_receipt(body: &[u8]) -> Option<CompactReceipt> {
    let text = std::str::from_utf8(body).ok()?;
    let is_compact = text.split('.').count() == 3 && text.is_ascii();
    is_compact.then(|| CompactReceipt(text.to_owned()))
}

/// Whether `failure` is the error `code` of Accipiter.
fn is_code(failure: &CallFailure, code: &str) -> bool {
    matches!(failure, CallFailure::Neighbor(error) if error.upstream.code == code)
}

/// `outcome` with `instead` in the place of the error `code`: an answer, not a failure (RCT-2.7,
/// CON-9.5).
fn unless<T>(outcome: Result<T, CallFailure>, code: &str, instead: T) -> Result<T, CallFailure> {
    match outcome {
        Err(failure) if is_code(&failure, code) => Ok(instead),
        other => other,
    }
}

/// The call of one result for a person with `capabilities` (PRF-4.4).
const fn result_call(capabilities: &PersonCapabilities) -> OutboundCall {
    let lane = capabilities.interactive;
    OutboundCall::AccipiterResult(ResultTimeLimit::of_lane(lane.time_limit, lane.longest_wait))
}

/// The body of `query` with the format of its result.
fn query_body(query: &QueryRequest) -> Vec<u8> {
    let format = match query.format {
        ResultFormat::Json => "json",
        ResultFormat::Arrow => "arrow",
    };
    let mut body = without(&query.body, &[RESULT_FORMAT]);
    if let Node::Object(members) = &mut body {
        members.push((RESULT_FORMAT.to_owned(), Node::Text(format.to_owned())));
    }
    canonical_bytes(&body)
}

/// Runs the query of `ask` and gives its result, whole or as it arrives.
async fn answer_of(
    course: &mut Course<'_>,
    ask: Ask<'_>,
    format: ResultFormat,
) -> Result<QueryAnswer, CallFailure> {
    match format {
        ResultFormat::Json => {
            let ask = ask.at_most(MOST_LARGE_BYTES);
            let body = course.whole(&ask).await?;
            let result = read_result(&body).ok_or_else(|| unreadable(ask.call))?;
            Ok(QueryAnswer::Json(result))
        }
        ResultFormat::Arrow => {
            let ask = ask.at_most(u64::MAX);
            let answer = course.open(&ask).await?;
            let request_id = request_identifier(&answer).ok_or_else(|| unreadable(ask.call))?;
            Ok(QueryAnswer::Arrow(ResultStream {
                request_id,
                bytes: Box::new(ArrivingResult::new(ask.call, answer)),
            }))
        }
    }
}

/// The identifier Accipiter gave `answer` (Accipiter API-1.3).
fn request_identifier(answer: &OpenAnswer) -> Option<RequestIdentifier> {
    let identifier = std::str::from_utf8(answer.header("accipiter-request-id")?).ok()?;
    (!identifier.is_empty()).then(|| RequestIdentifier(identifier.to_owned()))
}
