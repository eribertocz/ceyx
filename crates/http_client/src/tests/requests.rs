//! The request, the answer and the outcomes of a call (PRF-4.6, PRF-4.13).

use std::sync::Arc;

use ceyx_clock_and_randomness::{ManualClock, WallTime};

use super::neighbor::{Behavior, Neighbor, client};
use crate::{HttpClient, Method, OutboundCall, OutboundFailure, OutboundRequest};

#[tokio::test]
async fn prf_4_6_a_create_sends_its_method_path_headers_and_body() {
    let mut neighbor = Neighbor::start(Behavior::Answer(
        b"HTTP/1.1 200 OK\r\nx-test: 1\r\ncontent-length: 5\r\n\r\nhello",
    ))
    .await;
    let (_clock, client) = client();
    let request = OutboundRequest::new(
        Method::Put,
        &format!("{}/bucket/key?x=1", neighbor.base),
        1024,
    )
    .expect("request")
    .with_header("if-none-match", b"*")
    .expect("header")
    .with_body(b"abc".to_vec());
    let answer = client
        .send(OutboundCall::StorageCreate, request)
        .await
        .expect("answer");
    let received = neighbor.next_request().await;
    assert!(received.starts_with("PUT /bucket/key?x=1 HTTP/1.1\r\n"));
    assert!(received.contains("\r\nif-none-match: *\r\n"));
    assert!(received.contains("\r\ncontent-length: 3\r\n"));
    assert!(received.ends_with("\r\n\r\nabc"));
    assert_eq!(answer.status(), 200);
    assert!(
        answer
            .headers()
            .contains(&("x-test".to_owned(), b"1".to_vec()))
    );
    assert_eq!(answer.body(), b"hello");
    assert_eq!(answer.into_body(), b"hello".to_vec());
}

#[tokio::test]
async fn prf_4_6_a_delete_gives_its_status_and_an_empty_body() {
    let mut neighbor = Neighbor::start(Behavior::Answer(b"HTTP/1.1 204 No Content\r\n\r\n")).await;
    let (_clock, client) = client();
    let request = OutboundRequest::new(Method::Delete, &format!("{}/key", neighbor.base), 1024)
        .expect("request");
    let answer = client
        .send(OutboundCall::StorageDelete, request)
        .await
        .expect("answer");
    assert!(
        neighbor
            .next_request()
            .await
            .starts_with("DELETE /key HTTP/1.1\r\n")
    );
    assert_eq!(answer.status(), 204);
    assert!(answer.body().is_empty());
}

#[tokio::test]
async fn prf_4_13_a_redirect_is_not_followed() {
    let mut neighbor = Neighbor::start(Behavior::Answer(
        b"HTTP/1.1 302 Found\r\nlocation: /other\r\ncontent-length: 0\r\n\r\n",
    ))
    .await;
    let (_clock, client) = client();
    let request = OutboundRequest::new(Method::Get, &format!("{}/key", neighbor.base), 1024)
        .expect("request");
    let answer = client
        .send(OutboundCall::StorageRead, request)
        .await
        .expect("answer");
    assert_eq!(answer.status(), 302);
    assert!(neighbor.requests.try_recv().is_ok());
    assert!(neighbor.requests.try_recv().is_err());
}

#[tokio::test]
async fn prf_4_13_an_answer_larger_than_its_maximum_is_refused() {
    let neighbor = Neighbor::start(Behavior::Answer(
        b"HTTP/1.1 200 OK\r\ncontent-length: 5\r\n\r\nhello",
    ))
    .await;
    let (_clock, client) = client();
    let address = format!("{}/key", neighbor.base);
    let too_small = OutboundRequest::new(Method::Get, &address, 4).expect("request");
    let outcome = client.send(OutboundCall::StorageRead, too_small).await;
    assert_eq!(outcome.err(), Some(OutboundFailure::AnswerTooLarge));
    let exact = OutboundRequest::new(Method::Get, &address, 5).expect("request");
    let answer = client
        .send(OutboundCall::StorageRead, exact)
        .await
        .expect("answer");
    assert_eq!(answer.body(), b"hello");
}

#[tokio::test]
async fn prf_4_13_a_port_with_nothing_listening_is_unreachable() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let port = listener.local_addr().expect("address").port();
    drop(listener);
    let (_clock, client) = client();
    let request = OutboundRequest::new(Method::Get, &format!("http://127.0.0.1:{port}/key"), 1024)
        .expect("request");
    let outcome = client.send(OutboundCall::StorageRead, request).await;
    assert_eq!(outcome.err(), Some(OutboundFailure::Unreachable));
}

#[tokio::test]
async fn prf_4_13_a_connection_closed_without_answer_is_broken() {
    let neighbor = Neighbor::start(Behavior::Close).await;
    let (_clock, client) = client();
    let request = OutboundRequest::new(Method::Get, &format!("{}/key", neighbor.base), 1024)
        .expect("request");
    let outcome = client.send(OutboundCall::StorageRead, request).await;
    assert_eq!(outcome.err(), Some(OutboundFailure::Broken));
}

#[test]
fn prf_4_13_an_address_that_is_not_absolute_http_is_internal() {
    for address in ["ftp://host/x", "/relative", "http://"] {
        let failure = OutboundRequest::new(Method::Get, address, 1024).expect_err(address);
        assert_eq!(failure.code_text(), "CYX_INTERNAL");
    }
}

#[test]
fn prf_4_13_a_refused_header_is_internal() {
    let request = || OutboundRequest::new(Method::Get, "http://host/x", 1024).expect("request");
    let name = request().with_header("bad name", b"1").expect_err("name");
    assert_eq!(name.code_text(), "CYX_INTERNAL");
    let value = request().with_header("x", b"a\nb").expect_err("value");
    assert_eq!(value.code_text(), "CYX_INTERNAL");
}

#[test]
fn prf_4_13_the_debug_of_a_request_shows_only_its_method_and_host() {
    let request = OutboundRequest::new(Method::Post, "https://store.example/private", 1024)
        .expect("request")
        .with_header("authorization", b"secret-value")
        .expect("header")
        .with_body(b"body-value".to_vec());
    let printed = format!("{request:?}");
    assert!(printed.contains("Post"));
    assert!(printed.contains("store.example"));
    for hidden in ["secret-value", "/private", "body-value"] {
        assert!(!printed.contains(hidden), "{printed}");
    }
}

#[test]
fn prf_4_13_a_client_is_built_with_the_system_roots() {
    let clock = ManualClock::new(WallTime::from_unix_nanoseconds(0));
    assert!(HttpClient::new(Arc::new(clock)).is_ok());
}
