//! The binding through the server (CON-26.1), bodies (CON-26.3), the error answer of a reply
//! (CON-30.1) and the only redirects (CON-30.3).

use ceyx_contracts::document::{
    AcceptedValue, ContractName, ContractVersion, DocumentIdentity, DocumentLimits, Finding,
    Findings, JsonPointer, MaxDepth, MaxDocumentBytes, Rejection, read_document,
};
use ceyx_contracts::error::{ErrorCode, Failure, RetryAfterErrorCode, RetryAfterSeconds};
use uuid::Uuid;

use super::serving::{send, start};
use super::{REQUEST_ID, REQUEST_ID_TEXT};
use crate::answer::AnswerFrame;
use crate::encoding::AcceptedCodings;
use crate::finish::finish;
use crate::{
    BodyLimit, RedirectAddress, ReleaseVersion, Reply, ReplyBody, RequestBody, RequestHead, Status,
    TlsVersions, TrustedProxies,
};

/// The header lines of a JSON request of the browser application.
const JSON_REQUEST: [(&str, &str); 2] = [
    ("Ceyx-Request", "act"),
    ("Content-Type", "application/json"),
];

/// The code in the error body `body`.
fn code_in(body: &[u8]) -> String {
    let body = std::str::from_utf8(body).unwrap();
    let from = body.find("\"code\":\"").unwrap() + 8;
    body[from..from + body[from..].find('"').unwrap()].to_owned()
}

#[tokio::test]
async fn con_26_1_a_request_reaches_its_handler_only_through_the_checks_of_the_binding() {
    let server = start(TlsVersions::Only1_3, TrustedProxies::default()).await;
    for (method, target, lines) in [
        ("GET", "/api/v1/nothing", vec![("Ceyx-Request", "act")]),
        ("GET", "/api/v1/document/10", vec![]),
        ("PATCH", "/healthz", vec![]),
        (
            "GET",
            "/api/v1/document/10",
            vec![("Ceyx-Request", "act"), ("Ceyx-Contract-Version", "2")],
        ),
    ] {
        let received = send(server.address, method, target, &lines, b"").await;
        assert!(received.status >= 400, "{method} {target}");
    }
    assert!(server.handler.clients.lock().unwrap().is_empty());
    let received = send(
        server.address,
        "GET",
        "/api/v1/document/10",
        &[("Ceyx-Request", "auto")],
        b"",
    )
    .await;
    assert_eq!(received.status, 200);
    assert_eq!(received.values("ceyx-contract-version"), ["1"]);
    assert_eq!(received.values("cache-control"), ["no-store"]);
    assert_eq!(received.values("ceyx-request-id").len(), 1);
    assert_eq!(server.handler.clients.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn con_26_3_a_body_is_json_in_utf_8_and_nfc_within_its_limit() {
    let server = start(TlsVersions::Only1_3, TrustedProxies::default()).await;
    let post = |lines: Vec<(&'static str, &'static str)>, body: Vec<u8>| {
        let address = server.address;
        async move { send(address, "POST", "/api/v1/document", &lines, &body).await }
    };
    let received = post(JSON_REQUEST.to_vec(), b"{\"a\":\"caf\xc3\xa9\"}".to_vec()).await;
    assert_eq!(received.status, 201);
    assert_eq!(received.body, b"{\"a\":\"caf\xc3\xa9\"}");
    let charset = vec![
        ("Ceyx-Request", "act"),
        ("Content-Type", "Application/JSON; charset=UTF-8"),
    ];
    assert_eq!(post(charset, b"{}".to_vec()).await.status, 201);
    let mut over = b"{\"a\":\"".to_vec();
    over.resize(63, b'a');
    over.extend_from_slice(b"\"}");
    let received = post(JSON_REQUEST.to_vec(), over).await;
    assert_eq!(received.status, 422);
    assert_eq!(code_in(&received.body), "CYX_HTTP_BODY_TOO_LARGE");
    for (lines, body) in [
        (
            vec![("Ceyx-Request", "act"), ("Content-Type", "text/plain")],
            b"{}".to_vec(),
        ),
        (vec![("Ceyx-Request", "act")], b"{}".to_vec()),
        (
            vec![
                ("Ceyx-Request", "act"),
                ("Content-Type", "application/json; charset=latin1"),
            ],
            b"{}".to_vec(),
        ),
        (JSON_REQUEST.to_vec(), b"{\"a\":\"\xff\"}".to_vec()),
        (
            JSON_REQUEST.to_vec(),
            "{\"a\":\"cafe\u{301}\"}".as_bytes().to_vec(),
        ),
    ] {
        let received = post(lines, body).await;
        assert_eq!(received.status, 400);
        assert_eq!(code_in(&received.body), "CYX_HTTP_BODY_INVALID");
        assert_eq!(
            received.values("content-type"),
            ["application/problem+json"]
        );
    }
}

#[tokio::test]
async fn con_26_3_a_body_over_its_limit_is_refused_and_the_limit_is_at_most_4_mib() {
    assert_eq!(BodyLimit::LARGEST.bytes(), 4 * 1_024 * 1_024);
    assert_eq!(BodyLimit::new(4 * 1_024 * 1_024), Some(BodyLimit::LARGEST));
    assert_eq!(BodyLimit::new(4 * 1_024 * 1_024 + 1), None);
    assert_eq!(BodyLimit::new(0), None);
    let limit = BodyLimit::new(3).unwrap();
    let read = RequestBody::from_bytes(b"abc".to_vec()).read(limit).await;
    assert_eq!(read.unwrap(), b"abc");
    let refused = RequestBody::from_bytes(b"abcd".to_vec()).read(limit).await;
    assert_eq!(refused.unwrap_err().code_text(), "CYX_HTTP_BODY_TOO_LARGE");
}

#[test]
fn con_30_3_no_redirect_but_toward_the_identity_provider() {
    let address = || RedirectAddress::new("https://id.example/a?b=c".to_owned()).unwrap();
    let statuses = [
        (Status::Ok, 200),
        (Status::Created, 201),
        (Status::Accepted, 202),
        (Status::NoContent, 204),
        (Status::NotModified, 304),
        (Status::NotReady, 503),
        (Status::ToIdentityProvider(address()), 302),
        (Status::ToProviderSignOut(address()), 303),
    ];
    for (status, code) in statuses {
        assert_eq!(status.code(), code);
        assert_eq!(status.location().is_some(), matches!(code, 302 | 303));
    }
    for text in [
        "",
        "https://id.example/a b",
        "https://id.example/\r\nSet-Cookie: a",
        "https://id.example/é",
    ] {
        assert_eq!(RedirectAddress::new(text.to_owned()), None, "{text:?}");
    }
}

#[tokio::test]
async fn con_30_3_the_two_redirects_carry_their_address() {
    let server = start(TlsVersions::Only1_3, TrustedProxies::default()).await;
    let received = send(server.address, "GET", "/signin", &[], b"").await;
    assert_eq!(received.status, 302);
    assert_eq!(
        received.values("location"),
        ["https://id.example/authorize"]
    );
    let received = send(server.address, "POST", "/signout", &[], b"").await;
    assert_eq!(received.status, 303);
    assert_eq!(received.values("location"), ["https://id.example/logout"]);
}

#[test]
fn con_30_1_a_failure_of_a_handler_is_its_error_answer_with_its_wait() {
    let frame = AnswerFrame {
        request_id: REQUEST_ID,
        under_contract: true,
    };
    let wait = RetryAfterSeconds::new(3).unwrap();
    let failure = Failure::retry_after(RetryAfterErrorCode::ADM_TOO_MANY_REQUESTS, wait);
    let reply = Reply::failure(failure).with_caching(crate::Caching::Immutable);
    let codings = AcceptedCodings::of(&RequestHead {
        method: "GET".to_owned(),
        target: "/".to_owned(),
        headers: Vec::new(),
    });
    let (answer, _) = finish(reply, frame, codings);
    assert_eq!(answer.status, 429);
    let lines: Vec<(&str, &str)> = answer
        .headers
        .iter()
        .take(5)
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect();
    assert_eq!(
        lines,
        [
            ("Ceyx-Request-Id", REQUEST_ID_TEXT),
            ("Cache-Control", "no-store"),
            ("Ceyx-Contract-Version", "1"),
            ("Content-Type", "application/problem+json"),
            ("Retry-After", "3"),
        ]
    );
    let body = String::from_utf8(answer.body).unwrap();
    assert!(body.contains("\"retry_after_seconds\":3"));
    assert!(body.contains("\"type\":\"urn:ceyx:error:cyx_adm_too_many_requests\""));
    assert_ne!(REQUEST_ID, Uuid::nil());
    assert!(matches!(
        Reply::new(Status::Ok, ReplyBody::Empty).outcome,
        Ok(Status::Ok)
    ));
}

#[test]
fn adm_6_1_not_ready_answers_503_with_no_body_and_no_wait() {
    let answer = finished(Reply::new(Status::NotReady, ReplyBody::Empty));
    assert_eq!(answer.status, 503);
    assert!(answer.body.is_empty());
    assert_eq!(values_of(&answer, "cache-control"), ["no-store"]);
    assert!(values_of(&answer, "retry-after").is_empty());
    assert!(values_of(&answer, "content-type").is_empty());
    assert_eq!(values_of(&answer, "x-content-type-options"), ["nosniff"]);
}

/// The answer of `reply` to a `GET` that accepts no coding.
pub(super) fn finished(reply: Reply) -> crate::Answer {
    let frame = AnswerFrame {
        request_id: REQUEST_ID,
        under_contract: true,
    };
    let codings = AcceptedCodings::of(&RequestHead {
        method: "GET".to_owned(),
        target: "/".to_owned(),
        headers: Vec::new(),
    });
    finish(reply, frame, codings).0
}

/// The values of the header `name` of `answer`.
pub(super) fn values_of<'answer>(answer: &'answer crate::Answer, name: &str) -> Vec<&'answer str> {
    answer
        .headers
        .iter()
        .filter(|(line_name, _)| line_name.eq_ignore_ascii_case(name))
        .map(|(_, value)| value.as_str())
        .collect()
}

#[test]
fn con_29_6_a_document_with_an_identity_carries_it_as_a_strong_etag_on_200_and_304() {
    let identity = DocumentIdentity::of(b"{}", &|_| [0xab; 32]);
    let strong = format!("\"sha256:{}\"", "ab".repeat(32));
    let document =
        Reply::new(Status::Ok, ReplyBody::Json(b"{}".to_vec())).with_identity(identity.clone());
    let answer = finished(document);
    assert_eq!(answer.status, 200);
    assert_eq!(values_of(&answer, "ETag"), [strong.as_str()]);
    assert_eq!(answer.body, b"{}");
    let same = Reply::new(Status::NotModified, ReplyBody::Empty).with_identity(identity.clone());
    let answer = finished(same);
    assert_eq!(answer.status, 304);
    assert_eq!(values_of(&answer, "ETag"), [strong.as_str()]);
    assert_eq!(values_of(&answer, "Cache-Control"), ["no-store"]);
    assert!(answer.body.is_empty());
    let plain = finished(Reply::new(Status::Ok, ReplyBody::Json(b"{}".to_vec())));
    assert!(values_of(&plain, "ETag").is_empty());
    let created = Reply::new(Status::Created, ReplyBody::Json(b"{}".to_vec()))
        .with_identity(identity.clone());
    assert!(values_of(&finished(created), "ETag").is_empty());
    let failed = Reply::failure(Failure::internal()).with_identity(identity);
    let answer = finished(failed);
    assert_eq!(answer.status, 500);
    assert!(values_of(&answer, "ETag").is_empty());
}

#[test]
fn con_45_7_a_refused_logout_token_answers_400_with_the_body_of_its_code() {
    let token_invalid = Failure::new(ErrorCode::SIGN_TOKEN_INVALID);
    let answer = finished(Reply::back_channel_failure(token_invalid));
    assert_eq!(answer.status, 400);
    assert_eq!(values_of(&answer, "cache-control"), ["no-store"]);
    assert_eq!(
        values_of(&answer, "content-type"),
        ["application/problem+json"]
    );
    assert_eq!(code_in(&answer.body), "CYX_SIGN_TOKEN_INVALID");
    let body = String::from_utf8(answer.body).unwrap();
    assert!(body.contains("\"class\":\"not_signed_in\""));
    assert!(body.contains("\"status\":400"));
    assert!(body.contains("\"type\":\"urn:ceyx:error:cyx_sign_token_invalid\""));
    let everywhere_else = finished(Reply::failure(token_invalid));
    assert_eq!(everywhere_else.status, 401);
}

#[test]
fn con_45_7_only_cyx_sign_token_invalid_answers_400() {
    for (failure, status) in [
        (Failure::internal(), 500),
        (Failure::new(ErrorCode::SIGN_REQUIRED), 401),
    ] {
        assert_eq!(
            finished(Reply::back_channel_failure(failure)).status,
            status
        );
    }
}

#[test]
fn con_46_1_a_number_is_a_strong_etag_on_200_and_304_only() {
    let first = Reply::new(Status::Ok, ReplyBody::Json(b"{}".to_vec())).with_entity_tag(0);
    assert_eq!(values_of(&finished(first), "ETag"), ["\"0\""]);
    let later = Reply::new(Status::NotModified, ReplyBody::Empty).with_entity_tag(17);
    assert_eq!(values_of(&finished(later), "ETag"), ["\"17\""]);
    let none = Reply::new(Status::NoContent, ReplyBody::Empty).with_entity_tag(3);
    assert!(values_of(&finished(none), "ETag").is_empty());
    let failed = Reply::failure(Failure::internal()).with_entity_tag(3);
    assert!(values_of(&finished(failed), "ETag").is_empty());
}

/// The rejection of a `ceyx.person` whose `name` and the `email` hold `null`, and `extra` more
/// `null` items of `favorites`.
fn rejection_of_nulls(extra: usize) -> Rejection {
    let favorites = vec!["null"; extra].join(",");
    let text = format!(
        "{{\"contract\":\"ceyx.person\",\"contract_version\":\"1.0.0\",\"email\":null,\
         \"favorites\":[{favorites}],\"name\":null}}"
    );
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(1_000_000).unwrap(),
        depth: MaxDepth::new(10).unwrap(),
    };
    let versions = [ContractVersion::parse("1.0.0").unwrap()];
    read_document(
        text.as_bytes(),
        ContractName::Person,
        &versions,
        limits,
        &|_| true,
    )
    .unwrap_err()
}

#[test]
fn con_46_2_a_refused_document_answers_every_finding_with_the_first_at_the_top() {
    let rejection = rejection_of_nulls(0);
    let first = rejection.findings().as_slice()[0].clone();
    let answer = finished(Reply::rejection(rejection));
    assert_eq!(answer.status, 400);
    assert_eq!(code_in(&answer.body), first.code().as_str());
    let body = String::from_utf8(answer.body).unwrap();
    let request_id = format!("\"request_id\":\"{REQUEST_ID_TEXT}\"");
    assert_eq!(body.matches(&request_id).count(), 3);
    assert_eq!(body.matches("\"contract\":\"ceyx.error\"").count(), 3);
    assert_eq!(body.matches("{\"pointer\":\"/email\"}").count(), 2);
    assert_eq!(body.matches("{\"pointer\":\"/name\"}").count(), 1);
    assert_eq!(body.matches("\"status\":400").count(), 1);
    assert!(!body.contains("findings_omitted"));
}

#[test]
fn con_46_2_one_finding_has_no_findings_and_more_than_100_say_how_many_were_left_out() {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(10).unwrap(),
        depth: MaxDepth::new(10).unwrap(),
    };
    let versions = [ContractVersion::parse("1.0.0").unwrap()];
    let over = read_document(
        &[b' '; 11],
        ContractName::Person,
        &versions,
        limits,
        &|_| true,
    )
    .unwrap_err();
    let body = String::from_utf8(finished(Reply::rejection(over)).body).unwrap();
    assert_eq!(code_in(body.as_bytes()), "CYX_CON_LIMIT");
    assert!(body.contains("\"location\":{\"pointer\":\"\"}"));
    assert!(body.contains("\"limit\":\"document_bytes\""));
    assert!(body.contains("\"accepted\":[10]"));
    assert!(!body.contains("\"findings\""));
    let many = rejection_of_nulls(100);
    assert_eq!(many.findings().omitted(), 2);
    let body = String::from_utf8(finished(Reply::rejection(many)).body).unwrap();
    assert!(body.contains("\"findings_omitted\":2"));
    assert_eq!(body.matches("\"contract\":\"ceyx.error\"").count(), 101);
}

#[test]
fn con_46_2_the_accepted_texts_and_booleans_of_a_finding_are_answered() {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(1_024).unwrap(),
        depth: MaxDepth::new(8).unwrap(),
    };
    let versions = [ContractVersion::parse("1.0.0").unwrap()];
    let bytes = br#"{"contract":"ceyx.folder","contract_version":"1.0.0"}"#;
    let document =
        read_document(bytes, ContractName::Folder, &versions, limits, &|_| true).unwrap();
    let place = JsonPointer::root().property("kind");
    let accepted = vec![
        AcceptedValue::Text("folder".to_owned()),
        AcceptedValue::Boolean(true),
    ];
    let position = document.position_of(&place);
    let finding = Finding::new(ErrorCode::CON_VALUE_INVALID, place, position, accepted);
    let rejection = Rejection::new(Findings::new([finding])).unwrap();
    let body = String::from_utf8(finished(Reply::rejection(rejection)).body).unwrap();
    assert!(body.contains("\"accepted\":[\"folder\",true]"), "{body}");
}

#[test]
fn con_62_5_a_handler_answers_not_yet_available_with_the_version_that_brings_it() {
    let reply = Reply::not_yet_available(ReleaseVersion::new(0, 5, 0));
    let body = String::from_utf8(finished(reply).body).unwrap();
    assert_eq!(code_in(body.as_bytes()), "CYX_NOT_YET_AVAILABLE");
    assert!(body.contains("\"available_in\":\"0.5.0\""), "{body}");
}

#[test]
fn con_16_12_a_handler_answers_a_failure_with_the_values_accepted() {
    let failure = Failure::new(ErrorCode::LIB_PANEL_IN_USE);
    let reply = Reply::failure_accepting(failure, vec!["d_a".to_owned(), "d_b".to_owned()]);
    let body = String::from_utf8(finished(reply).body).unwrap();
    assert_eq!(code_in(body.as_bytes()), "CYX_LIB_PANEL_IN_USE");
    assert!(body.contains("\"accepted\":[\"d_a\",\"d_b\"]"), "{body}");
    assert!(!body.contains("location"), "{body}");
}
