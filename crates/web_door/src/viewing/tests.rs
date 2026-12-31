//! The routes of an opening: what each one reads and what it answers (CON-27.1, CON-30.4).

use std::net::{IpAddr, Ipv4Addr};
use std::sync::{Arc, Mutex};

use ceyx_accipiter_client::{CompactReceipt, NeighborError};
use ceyx_contracts::error::{ErrorClass, ErrorCode, Failure};
use ceyx_contracts::generated::{
    ErrorUpstream, ErrorUpstreamClass, OpeningDocument, PanelRequestDocument, PanelRequestScreen,
    Uuid,
};
use ceyx_http_server::{
    FoundRoute, Handler, InboundRequest, Reply, ReplyBody, RequestBody, RequestHead, RouteFound,
    Status,
};
use ceyx_roles::{Groups, Person, Role};
use ceyx_storage::sequence::SequenceName;
use ceyx_text::collation::InterfaceLanguage;
use ceyx_viewing::{
    AcceptedCall, CallName, OpenRequest, Reader, Viewing, ViewingFailure, ViewingFuture,
};

use super::{ReaderFuture, Readers, VIEWING_ROUTES, ViewingRoutes};
use crate::route_table;

/// The version of the dashboard.
const VERSION: &str = "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

/// The error every opening answers.
fn withdrawn() -> ViewingFailure {
    ViewingFailure::Neighbor {
        error: Box::new(NeighborError {
            class: ErrorClass::NotAllowed,
            upstream: ErrorUpstream {
                class: ErrorUpstreamClass::Forbidden,
                code: "ACC_AUT_SCOPE_MISSING".to_owned(),
                diagnostics: None,
                location: None,
                request_id: "0193a1b2-7c3d-7e4f-8a5b-6c7d8e9f0a1b".to_owned(),
            },
            message: "A scope is missing.".to_owned(),
            retry_after: None,
            defective_query: false,
        }),
        place: None,
        is_retried: false,
    }
}

/// Viewing that writes down what it is asked.
#[derive(Default)]
struct Told {
    /// What was asked, in order.
    asked: Mutex<Vec<String>>,
    /// The dashboards opened.
    opened: Mutex<Vec<OpenRequest>>,
}

impl Told {
    /// Writes down `asked`.
    fn note(&self, asked: String) {
        self.asked.lock().unwrap().push(asked);
    }
}

/// An answer that is ready.
fn ready<'a, T: Send + 'a>(answer: Result<T, ViewingFailure>) -> ViewingFuture<'a, T> {
    Box::pin(std::future::ready(answer))
}

impl Viewing for Told {
    fn open<'a>(
        &'a self,
        _: &'a Reader,
        request: OpenRequest,
    ) -> ViewingFuture<'a, OpeningDocument> {
        self.opened.lock().unwrap().push(request);
        ready(Err(withdrawn()))
    }

    fn close<'a>(&'a self, _: &'a Reader, open: &'a str) -> ViewingFuture<'a, ()> {
        self.note(format!("close {open}"));
        ready(Ok(()))
    }

    fn call<'a>(
        &'a self,
        _: &'a Reader,
        call: CallName,
        request: PanelRequestDocument,
    ) -> ViewingFuture<'a, AcceptedCall> {
        self.note(format!("call {} {}", call.as_str(), request.asks.len()));
        ready(Err(Failure::new(ErrorCode::VIEW_TOO_MANY_ASKS).into()))
    }

    fn summary<'a>(&'a self, _: &'a Reader, open: &'a str) -> ViewingFuture<'a, CompactReceipt> {
        self.note(format!("summary {open}"));
        ready(Ok(CompactReceipt("a.b.c".to_owned())))
    }

    fn cancel<'a>(
        &'a self,
        _: &'a Reader,
        open: &'a str,
        call: &'a CallName,
        ask: &'a str,
    ) -> ViewingFuture<'a, ()> {
        self.note(format!("cancel {open} {} {ask}", call.as_str()));
        ready(Ok(()))
    }
}

/// The session of every request, unless it has none.
struct Session(bool);

impl Readers for Session {
    fn reader_of<'request>(
        &'request self,
        _: &'request RequestHead,
        request_id: Uuid,
    ) -> ReaderFuture<'request> {
        let reader = Reader {
            person: Person {
                issuer: "https://id.company.example".to_owned(),
                subject: "ana".to_owned(),
            },
            role: Role::Reader,
            groups: Groups::default(),
            is_screen: false,
            language: InterfaceLanguage::English,
            session: SequenceName::new("session/ana").unwrap(),
            request_id,
        };
        let refused = Failure::new(ErrorCode::SIGN_REQUIRED);
        Box::pin(std::future::ready(self.0.then_some(reader).ok_or(refused)))
    }
}

/// The answer to `method target` with `headers` and `body`, and what Viewing was asked.
async fn asked(
    method: &str,
    target: &str,
    headers: &[(&str, &str)],
    body: &str,
) -> (Reply, Arc<Told>) {
    let told = Arc::new(Told::default());
    let routes = ViewingRoutes::new(told.clone(), Arc::new(Session(true)));
    let reply = routes.handle(request(method, target, headers, body)).await;
    (reply, told)
}

/// The request `method target` with `headers` and the JSON `body`.
fn request(method: &str, target: &str, headers: &[(&str, &str)], body: &str) -> InboundRequest {
    let table = route_table().unwrap();
    let RouteFound::Route(route) = table.find(method, target) else {
        panic!("no route of {method} {target}");
    };
    let json = ("Content-Type", "application/json");
    let headers = headers.iter().chain([&json]);
    InboundRequest {
        request_id: uuid::Uuid::from_u128(0x0190_a000_0000_7000_8000_0000_0000_0009),
        head: RequestHead {
            method: method.to_owned(),
            target: target.to_owned(),
            headers: headers
                .map(|(name, value)| ((*name).to_owned(), value.as_bytes().to_vec()))
                .collect(),
        },
        route: FoundRoute::Route(route.clone()),
        contract_major: None,
        client_address: IpAddr::V4(Ipv4Addr::new(192, 0, 2, 9)),
        body: RequestBody::from_bytes(body.as_bytes().to_vec()),
    }
}

/// A view state with the members `more`.
fn state(more: &str) -> String {
    format!(
        r#"{{"contract":"ceyx.view_state","contract_version":"1.0.0","dashboard":"d_a","form":"differences"{more}}}"#
    )
}

/// A panel request of the opening `open` with `asks`.
fn panels(open: &str, asks: &str) -> String {
    format!(
        r#"{{"contract":"ceyx.panel_request","contract_version":"1.0.0","open":"{open}","dashboard":"d_a","version":"{VERSION}","view":{{"state":{}}},"screen":"phone","asks":[{asks}]}}"#,
        state("")
    )
}

/// The ask `name`.
fn ask(name: &str) -> String {
    format!(r#"{{"ask":"{name}","part":"values","panel":"p_1","sequence":1}}"#)
}

#[tokio::test]
async fn con_27_1_opening_reads_what_is_opened_and_a_neighbor_keeps_its_code() {
    let whole = format!(
        r#"{{"dashboard":"d_a","version":"{VERSION}","view":{{"state":{}}},"screen":"tablet","as_of":{{"instant":"2026-05-01T09:30:15Z"}}}}"#,
        state(r#","full_screen":"p_1""#)
    );
    let (reply, told) = asked("POST", "/api/v1/opens", &[], &whole).await;
    let shown = format!("{reply:?}");
    assert!(shown.contains("ACC_AUT_SCOPE_MISSING"), "{shown}");
    let opened = told.opened.lock().unwrap();
    let [request] = opened.as_slice() else {
        panic!("one opening");
    };
    assert_eq!(request.version.as_ref().unwrap().as_str(), VERSION);
    assert_eq!(request.screen, PanelRequestScreen::Tablet);
    assert!(request.view.as_ref().unwrap().full_screen.is_some());
    let as_of = request.as_of.as_ref().unwrap();
    assert_eq!(as_of.instant.as_str(), "2026-05-01T09:30:15Z");
    drop(opened);
    let least = r#"{"dashboard":"d_a","screen":"computer"}"#;
    let (_, told) = asked("POST", "/api/v1/opens", &[], least).await;
    let opened = told.opened.lock().unwrap();
    assert!(opened[0].version.is_none() && opened[0].view.is_none() && opened[0].as_of.is_none());
}

#[tokio::test]
async fn con_1_2_a_wrong_body_that_opens_is_refused_at_its_place() {
    let with = |more: &str| format!(r#"{{"dashboard":"d_a","screen":"phone"{more}}}"#);
    let (unknown, invalid) = (ErrorCode::CON_UNKNOWN_FIELD, ErrorCode::CON_VALUE_INVALID);
    let missing = ErrorCode::CON_FIELD_MISSING;
    let cases = [
        (with(r#","open":"x""#), unknown, "/open"),
        (with(r#","draft":true"#), unknown, "/draft"),
        (with(r#","view":{}"#), missing, "/view/stored"),
        (with(r#","as_of":"now""#), invalid, "/as_of"),
        (with(r#","as_of":{}"#), missing, "/as_of/instant"),
        (
            with(r#","as_of":{"instant":"x"}"#),
            invalid,
            "/as_of/instant",
        ),
        (with(r#","as_of":{"at":"x"}"#), unknown, "/as_of/at"),
        (r#"{"dashboard":"d_a"}"#.to_owned(), missing, "/screen"),
        (r#"{"screen":"phone"}"#.to_owned(), missing, "/dashboard"),
    ];
    for (body, code, place) in cases {
        let (reply, told) = asked("POST", "/api/v1/opens", &[], &body).await;
        let shown = format!("{reply:?}");
        assert!(shown.contains(code.as_str()), "{body}: {shown}");
        assert!(shown.contains(&format!("\"{place}\"")), "{body}: {shown}");
        assert!(told.opened.lock().unwrap().is_empty());
    }
    let stored = with(r#","view":{"stored":"s"}"#);
    let (reply, _) = asked("POST", "/api/v1/opens", &[], &stored).await;
    let not_found = Failure::new(ErrorCode::VIEW_STORED_NOT_FOUND);
    assert_eq!(reply, Reply::failure(not_found));
}

#[tokio::test]
async fn con_8_18_a_view_over_a_limit_is_refused_at_its_place() {
    let text = "x".repeat(501);
    let more = format!(r#","filters":{{"f_a":{{"form":"values","values":["{text}"]}}}}"#);
    let view = state(&more);
    let body = format!(r#"{{"dashboard":"d_a","screen":"phone","view":{{"state":{view}}}}}"#);
    let (reply, _) = asked("POST", "/api/v1/opens", &[], &body).await;
    let shown = format!("{reply:?}");
    assert!(shown.contains("CYX_VIEW_TOO_LARGE"), "{shown}");
    assert!(
        shown.contains("/view/state/filters/f_a/values/0"),
        "{shown}"
    );
}

#[tokio::test]
async fn con_32_1_a_panel_call_has_a_name_and_the_opening_of_its_address() {
    let path = "/api/v1/opens/o-1/panels";
    let body = panels("o-1", &ask("a"));
    let (reply, told) = asked("POST", path, &[("Ceyx-Call", "c1")], &body).await;
    let refused = Failure::new(ErrorCode::VIEW_TOO_MANY_ASKS);
    assert_eq!(reply, Reply::failure(refused));
    assert_eq!(*told.asked.lock().unwrap(), ["call c1 1"]);
    let long = "c".repeat(65);
    for headers in [&[][..], &[("Ceyx-Call", long.as_str())]] {
        let (reply, told) = asked("POST", path, headers, &body).await;
        let missing = Failure::new(ErrorCode::HTTP_HEADER_MISSING);
        assert_eq!(reply, Reply::failure(missing));
        assert!(told.asked.lock().unwrap().is_empty());
    }
    let other = panels("o-2", &ask("a"));
    let (reply, _) = asked("POST", path, &[("Ceyx-Call", "c1")], &other).await;
    let not_found = Failure::new(ErrorCode::VIEW_OPEN_NOT_FOUND);
    assert_eq!(reply, Reply::failure(not_found));
}

#[tokio::test]
async fn con_9_16_con_9_1_a_call_over_a_limit_or_with_a_query_is_refused_whole() {
    let path = "/api/v1/opens/o-1/panels";
    let headers = [("Ceyx-Call", "c1")];
    let many: Vec<String> = (0..121).map(|name| ask(&format!("a{name}"))).collect();
    let query = r#"{"ask":"a","part":"values","panel":"p_1","sequence":1,"query":"select 1"}"#;
    let cases = [
        (many.join(","), "CYX_VIEW_TOO_MANY_ASKS"),
        ([ask("a"), ask("a")].join(","), "CYX_VIEW_ASK_REPEATED"),
        (query.to_owned(), "CYX_CON_UNKNOWN_FIELD"),
    ];
    for (asks, code) in cases {
        let (reply, told) = asked("POST", path, &headers, &panels("o-1", &asks)).await;
        assert!(format!("{reply:?}").contains(code), "{reply:?}");
        assert!(told.asked.lock().unwrap().is_empty());
    }
    let long = panels("o-1", &" ".repeat(256 * 1_024));
    let (reply, _) = asked("POST", path, &headers, &long).await;
    let too_large = Failure::new(ErrorCode::HTTP_BODY_TOO_LARGE);
    assert_eq!(reply, Reply::failure(too_large));
}

#[tokio::test]
async fn con_9_5_con_27_1_closing_cancelling_and_the_receipt_name_what_the_address_says() {
    let done = Reply::new(Status::NoContent, ReplyBody::Empty);
    let (reply, told) = asked("DELETE", "/api/v1/opens/o-1", &[], "").await;
    assert_eq!(reply, done);
    assert_eq!(*told.asked.lock().unwrap(), ["close o-1"]);
    let path = "/api/v1/opens/o-1/calls/c%201/asks/p%2F1";
    let (reply, told) = asked("DELETE", path, &[], "").await;
    assert_eq!(reply, done);
    assert_eq!(*told.asked.lock().unwrap(), ["cancel o-1 c 1 p/1"]);
    let (reply, told) = asked("GET", "/api/v1/opens/o-1/receipt", &[], "").await;
    assert_eq!(*told.asked.lock().unwrap(), ["summary o-1"]);
    let shown = format!("{reply:?}");
    assert!(shown.contains("application/jose") && shown.contains("caching: NoStore"));
}

#[tokio::test]
async fn sgn_4_5_no_route_of_an_opening_answers_without_a_session() {
    let told = Arc::new(Told::default());
    let routes = ViewingRoutes::new(told.clone(), Arc::new(Session(false)));
    let refused = Reply::failure(Failure::new(ErrorCode::SIGN_REQUIRED));
    let targets = [
        "/opens",
        "/opens/o",
        "/opens/o/panels",
        "/opens/o/calls/c/asks/a",
        "/opens/o/receipt",
    ];
    for ((method, _), target) in VIEWING_ROUTES.into_iter().zip(targets) {
        let method = method.as_str();
        let asked = request(method, &format!("/api/v1{target}"), &[], "{}");
        assert_eq!(routes.handle(asked).await, refused, "{method} {target}");
    }
    assert!(told.asked.lock().unwrap().is_empty());
}
