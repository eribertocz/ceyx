//! The calls to the identity provider through the door HTTP client (SGN-2.2), and what they
//! show when printed (SGN-1.3).

use std::sync::Arc;

use ceyx_clock_and_randomness::{ManualClock, WallTime};
use ceyx_http_client::{HttpClient, Method};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use super::START_NANOSECONDS;
use crate::attempt::{ProviderCalls, ProviderReply, ProviderRequest};

/// The answer of the invented provider.
const ANSWER: &[u8] =
    b"HTTP/1.1 200 OK\r\ncontent-length: 11\r\nconnection: close\r\n\r\n{\"keys\":[]}";

/// A provider on the loopback address that answers one request with `ANSWER`; its address,
/// and the request it read.
async fn provider() -> (String, tokio::task::JoinHandle<Vec<u8>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}/certs", listener.local_addr().unwrap());
    let served = tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let mut request = vec![0; 4096];
        let read = stream.read(&mut request).await.unwrap();
        request.truncate(read);
        stream.write_all(ANSWER).await.unwrap();
        stream.shutdown().await.unwrap();
        request
    });
    (address, served)
}

#[tokio::test]
async fn sgn_2_2_the_http_client_sends_the_request_and_reads_the_whole_answer() {
    let (address, served) = provider().await;
    let clock = ManualClock::new(WallTime::from_unix_nanoseconds(START_NANOSECONDS));
    let client = HttpClient::new(Arc::new(clock)).unwrap();
    let request = ProviderRequest {
        method: Method::Get,
        address,
        headers: vec![("Accept".to_owned(), b"application/json".to_vec())],
        body: Vec::new(),
    };
    let reply = client.call(request).await.unwrap().unwrap();
    assert_eq!(reply.status, 200);
    assert_eq!(reply.body, br#"{"keys":[]}"#);
    let received = String::from_utf8(served.await.unwrap())
        .unwrap()
        .to_lowercase();
    assert!(
        received.starts_with("get /certs http/1.1\r\n"),
        "{received}"
    );
    assert!(
        received.contains("accept: application/json\r\n"),
        "{received}"
    );
}

#[tokio::test]
async fn sgn_2_2_a_header_the_http_client_cannot_send_is_a_failure_of_the_caller() {
    let clock = ManualClock::new(WallTime::from_unix_nanoseconds(START_NANOSECONDS));
    let client = HttpClient::new(Arc::new(clock)).unwrap();
    let request = ProviderRequest {
        method: Method::Get,
        address: "http://127.0.0.1:9/certs".to_owned(),
        headers: vec![("Accept".to_owned(), b"line\nbreak".to_vec())],
        body: Vec::new(),
    };
    let failure = client.call(request).await.unwrap_err();
    assert_eq!(failure.code_text(), "CYX_INTERNAL");
}

#[test]
fn sgn_1_3_an_answer_of_the_provider_shows_only_its_status_when_printed() {
    let reply = ProviderReply {
        status: 200,
        body: br#"{"access_token":"secret-token"}"#.to_vec(),
    };
    assert_eq!(format!("{reply:?}"), "ProviderReply { status: 200, .. }");
}
