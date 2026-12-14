//! The checks every request passes, in the order of CON-26.8: the limits, the anti-forgery
//! header and the origin, the route, the contract version and the version of the route.

use ceyx_contracts::error::{ErrorClass, ErrorCode, Failure};
use uuid::Uuid;

use crate::answer::{AnswerFrame, CONTRACT_VERSION_HEADER, ErrorDetail, bare_answer, error_answer};
use crate::request::{Accepted, AcceptedRoute, Answer, ContractMajor, RequestHead};
use crate::table::{RouteFound, RouteTable, path_of};
use crate::version::CURRENT_VERSION;

/// The longest path, in characters (CON-29.11).
const MAX_PATH_CHARACTERS: usize = 2_048;

/// The longest header line, in bytes: its name, `: ` and its value (CON-29.11).
const MAX_HEADER_LINE_BYTES: usize = 8_192;

/// The most bytes of all the header lines of a request together (CON-29.11).
const MAX_HEADER_BYTES: usize = 32_768;

/// The bytes between the name and the value of a header line.
const HEADER_SEPARATOR_BYTES: usize = 2;

/// The status of a path over its limit.
const URI_TOO_LONG: u16 = 414;

/// The status of header lines over their limits.
const HEADER_FIELDS_TOO_LARGE: u16 = 431;

/// The anti-forgery header (CON-29.1).
const REQUEST_HEADER: &str = "Ceyx-Request";
/// The values of the anti-forgery header (CON-29.1).
const REQUEST_HEADER_VALUES: [&[u8]; 2] = [b"act", b"auto"];

/// The header whose presence makes the origin checked (CON-29.3).
const COOKIE_HEADER: &str = "Cookie";
/// The origin of the page that sent the request.
const ORIGIN_HEADER: &str = "Origin";
/// The relation of the sending page to the server, as the browser states it.
const FETCH_SITE_HEADER: &str = "Sec-Fetch-Site";
/// The values of `Sec-Fetch-Site` that are not another site.
const SAME_SITE_VALUES: [&[u8]; 2] = [b"same-origin", b"none"];

/// The first segment of the API of the browser application (CON-27.1).
const API_SEGMENT: &str = "/api";
/// The first segment of the program door (CON-28).
const PROGRAM_SEGMENT: &str = "/program";

/// The answer to `head` of the checks 1 to 5 of CON-26.8, in their order; the first that
/// fails gives the answer. A request that passes them all is handed back with its route.
///
/// `own_origin` is the origin of `server.address`, as a browser writes `Origin`;
/// `request_id` is the identifier of the request (ERR-6.1), which the caller makes.
///
/// # Errors
///
/// The answer of the first check that fails: 414 or 431 with no body (CON-29.11), or the
/// error of `CYX_HTTP_HEADER_MISSING`, `CYX_HTTP_ORIGIN`, `CYX_HTTP_ROUTE_NOT_FOUND`,
/// `CYX_HTTP_VERSION_UNSUPPORTED` or `CYX_NOT_YET_AVAILABLE` (CON-30.1).
pub fn check<'table>(
    table: &'table RouteTable,
    head: &RequestHead,
    own_origin: &str,
    request_id: Uuid,
) -> Result<Accepted<'table>, Answer> {
    check_request(table, head, own_origin, request_id).map_err(|refusal| refusal.answer)
}

/// The refusal of a check: its answer, and the class of its error, the outcome of the
/// request (ADM-6.11).
#[derive(Debug)]
pub(crate) struct Refusal {
    /// The answer.
    pub(crate) answer: Answer,
    /// The class of the error; `limit` for an answer of CON-29.11.
    pub(crate) class: ErrorClass,
}

/// The refusal of the error `code` with `detail`.
fn refusal(frame: AnswerFrame, code: ErrorCode, detail: ErrorDetail) -> Refusal {
    Refusal {
        answer: error_answer(frame, Failure::new(code), detail),
        class: code.class(),
    }
}

/// What [`check`] does, with the class of a refusal.
pub(crate) fn check_request<'table>(
    table: &'table RouteTable,
    head: &RequestHead,
    own_origin: &str,
    request_id: Uuid,
) -> Result<Accepted<'table>, Refusal> {
    let path = path_of(&head.target);
    let under_api = is_under(path, API_SEGMENT);
    let frame = AnswerFrame {
        request_id,
        under_contract: under_api || is_under(path, PROGRAM_SEGMENT),
    };
    let refuse = |code| Err(refusal(frame, code, ErrorDetail::Nothing));
    if let Some(status) = limit_breached(path, head) {
        let answer = bare_answer(frame, status);
        return Err(Refusal {
            answer,
            class: ErrorClass::Limit,
        });
    }
    if under_api {
        if !has_request_header(head) {
            return refuse(ErrorCode::HTTP_HEADER_MISSING);
        }
        if comes_from_another_origin(head, own_origin) {
            return refuse(ErrorCode::HTTP_ORIGIN);
        }
    }
    let (route, from) = match table.find(&head.method, path) {
        RouteFound::Route(route) => (AcceptedRoute::Route(route), route.from),
        RouteFound::Screen => (AcceptedRoute::Screen, table.screens_from()),
        RouteFound::NotFound => return refuse(ErrorCode::HTTP_ROUTE_NOT_FOUND),
    };
    let contract_major = if frame.under_contract {
        let Some(major) = contract_major(head) else {
            let code = ErrorCode::HTTP_VERSION_UNSUPPORTED;
            return Err(refusal(frame, code, ErrorDetail::AcceptedMajors));
        };
        Some(major)
    } else {
        None
    };
    if from > CURRENT_VERSION {
        let detail = ErrorDetail::AvailableIn(from);
        return Err(refusal(frame, ErrorCode::NOT_YET_AVAILABLE, detail));
    }
    Ok(Accepted {
        route,
        contract_major,
    })
}

/// Whether `path` is `segment` alone or starts with it and `/`.
fn is_under(path: &str, segment: &str) -> bool {
    path.strip_prefix(segment)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// The status of the first limit of CON-29.11 that `head` breaks, in their order: the path,
/// each header line, all the lines together.
fn limit_breached(path: &str, head: &RequestHead) -> Option<u16> {
    if path.chars().count() > MAX_PATH_CHARACTERS {
        return Some(URI_TOO_LONG);
    }
    let line_bytes =
        |(name, value): &(String, Vec<u8>)| name.len() + HEADER_SEPARATOR_BYTES + value.len();
    if head
        .headers
        .iter()
        .any(|line| line_bytes(line) > MAX_HEADER_LINE_BYTES)
    {
        return Some(HEADER_FIELDS_TOO_LARGE);
    }
    let total: usize = head.headers.iter().map(line_bytes).sum();
    (total > MAX_HEADER_BYTES).then_some(HEADER_FIELDS_TOO_LARGE)
}

/// Whether `head` has exactly one `Ceyx-Request`, of value `act` or `auto` (CON-29.1).
fn has_request_header(head: &RequestHead) -> bool {
    head.only_value(REQUEST_HEADER)
        .is_some_and(|value| REQUEST_HEADER_VALUES.contains(&value))
}

/// Whether `head` has a cookie and comes from another origin than `own_origin` (CON-29.3).
fn comes_from_another_origin(head: &RequestHead, own_origin: &str) -> bool {
    if !head.has(COOKIE_HEADER) {
        return false;
    }
    let other_origin = head
        .values(ORIGIN_HEADER)
        .any(|origin| origin != own_origin.as_bytes());
    let other_site = head
        .values(FETCH_SITE_HEADER)
        .any(|site| !SAME_SITE_VALUES.contains(&site));
    other_origin || other_site
}

/// The contract major `head` asks for: the newest when it names none, the one it names in
/// exactly one header of its decimal digits, else `None` (CON-29.4).
fn contract_major(head: &RequestHead) -> Option<ContractMajor> {
    if !head.has(CONTRACT_VERSION_HEADER) {
        return Some(ContractMajor::NEWEST);
    }
    let value = head.only_value(CONTRACT_VERSION_HEADER)?;
    ContractMajor::SUPPORTED
        .into_iter()
        .find(|major| major.number().to_string().as_bytes() == value)
}
