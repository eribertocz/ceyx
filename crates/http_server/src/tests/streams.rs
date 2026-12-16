//! The answer of an event stream (CON-33.6): its headers, and its bytes written as they come
//! until the handler drops its sender.

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio_rustls::rustls::version::TLS13;

use super::REQUEST_ID_TEXT;
use super::replies::{finished, values_of};
use super::security::{APPLICATION, FIXED};
use super::serving::{FIRST_MESSAGE, connect, start};
use crate::{
    Caching, Delivery, EventStream, Reply, ReplyBody, Status, TlsVersions, TrustedProxies,
};

/// A second message, sent after the answer has begun.
const SECOND_MESSAGE: &[u8] = b"id: 2\nevent: invented\ndata: {}\n\n";

/// Whether `bytes` holds `part`.
fn holds(bytes: &[u8], part: &[u8]) -> bool {
    bytes.windows(part.len()).any(|window| window == part)
}

#[test]
fn con_33_6_the_answer_of_a_stream_is_text_event_stream_no_store_with_the_policy_of_the_application()
 {
    let (_sender, stream) = EventStream::channel();
    let reply =
        Reply::new(Status::Ok, ReplyBody::EventStream(stream)).with_caching(Caching::Revalidate);
    let answer = finished(reply);
    assert_eq!(answer.status, 200);
    assert!(answer.body.is_empty());
    assert_eq!(values_of(&answer, "Ceyx-Request-Id"), [REQUEST_ID_TEXT]);
    assert_eq!(values_of(&answer, "Content-Type"), ["text/event-stream"]);
    assert_eq!(values_of(&answer, "Cache-Control"), ["no-store"]);
    assert!(values_of(&answer, "Content-Encoding").is_empty());
    assert_eq!(values_of(&answer, "Content-Security-Policy"), [APPLICATION]);
    for (name, value) in FIXED {
        assert_eq!(values_of(&answer, name), [value], "{name}");
    }
}

#[tokio::test]
async fn con_33_6_the_bytes_of_a_stream_are_written_as_they_come_and_it_ends_when_the_sender_is_dropped()
 {
    let server = start(TlsVersions::Only1_3, TrustedProxies::default()).await;
    let mut connection = connect(server.address, &[&TLS13], &[b"http/1.1"])
        .await
        .unwrap();
    let request = "GET /api/v1/stream HTTP/1.1\r\nHost: ceyx.example\r\nCeyx-Request: auto\r\n\
                   Accept-Encoding: gzip\r\n\r\n";
    connection.write_all(request.as_bytes()).await.unwrap();
    let mut received = Vec::new();
    let mut buffer = [0; 4_096];
    while !holds(&received, FIRST_MESSAGE) {
        let read = connection.read(&mut buffer).await.unwrap();
        assert_ne!(read, 0, "the answer ended before its sender was dropped");
        received.extend_from_slice(&buffer[..read]);
    }
    let head = String::from_utf8_lossy(&received).to_ascii_lowercase();
    assert!(head.starts_with("http/1.1 200"));
    assert!(head.contains("\r\ncontent-type: text/event-stream\r\n"));
    assert!(head.contains("\r\ncache-control: no-store\r\n"));
    assert!(!head.contains("content-encoding"));
    let sender = server.handler.streams.lock().unwrap().pop().unwrap();
    assert_eq!(sender.send(SECOND_MESSAGE.to_vec()).await, Delivery::Queued);
    while !holds(&received, SECOND_MESSAGE) {
        let read = connection.read(&mut buffer).await.unwrap();
        assert_ne!(read, 0, "the answer ended before its sender was dropped");
        received.extend_from_slice(&buffer[..read]);
    }
    drop(sender);
    while !received.ends_with(b"0\r\n\r\n") {
        let read = connection.read(&mut buffer).await.unwrap();
        assert_ne!(read, 0, "the connection closed without ending the answer");
        received.extend_from_slice(&buffer[..read]);
    }
}

#[tokio::test]
async fn con_33_6_a_sender_learns_that_its_stream_has_closed() {
    let (sender, stream) = EventStream::channel();
    drop(stream);
    assert_eq!(sender.send(FIRST_MESSAGE.to_vec()).await, Delivery::Closed);
}
