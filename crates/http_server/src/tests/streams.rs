//! The answer of an event stream (CON-33.6): its headers, and its bytes written as they come
//! until the handler drops its sender.

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio_rustls::rustls::version::TLS13;

use super::REQUEST_ID_TEXT;
use super::replies::{finished, values_of};
use super::security::{APPLICATION, FIXED};
use super::serving::{FIRST_MESSAGE, connect, start};
use crate::{
    Caching, Delivery, Download, EventStream, Reply, ReplyBody, Status, TlsVersions, TrustedProxies,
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

#[test]
fn con_67_7_a_download_is_streamed_with_its_type_and_its_file_name_never_stored() {
    let download = Download::new(
        "application/x-ndjson",
        "ceyx-activity-2026-12-01-2026-12-03.ndjson",
        |_sender| std::future::pending(),
    )
    .unwrap();
    let reply = Reply::new(Status::Ok, ReplyBody::Download(download));
    let answer = finished(reply);
    assert_eq!(answer.status, 200);
    assert!(answer.body.is_empty());
    assert!(answer.stream.is_some() && answer.work.is_some());
    assert_eq!(values_of(&answer, "Content-Type"), ["application/x-ndjson"]);
    assert_eq!(
        values_of(&answer, "Content-Disposition"),
        ["attachment; filename=\"ceyx-activity-2026-12-01-2026-12-03.ndjson\""]
    );
    assert_eq!(values_of(&answer, "Cache-Control"), ["no-store"]);
    assert!(values_of(&answer, "Content-Encoding").is_empty());
    for name in ["", "a\"b", "a/b", "a b"] {
        assert!(
            Download::new("application/x-ndjson", name, |_| async {}).is_none(),
            "{name}"
        );
    }
}

#[test]
fn exp_6_5_con_34_3_a_file_named_after_an_item_has_its_whole_name_and_an_ascii_one() {
    for (name, ascii, whole) in [
        ("Sales.zip", "Sales.zip", "Sales.zip"),
        (
            "Ventas año 1_2.zip",
            "Ventas a_o 1_2.zip",
            "Ventas%20a%C3%B1o%201_2.zip",
        ),
        ("売上.zip", "__.zip", "%E5%A3%B2%E4%B8%8A.zip"),
    ] {
        let download = Download::named("application/zip", name, |_| std::future::pending());
        let reply = Reply::new(Status::Ok, ReplyBody::Download(download.unwrap()));
        let answer = finished(reply);
        let expected = format!("attachment; filename=\"{ascii}\"; filename*=UTF-8''{whole}");
        assert_eq!(values_of(&answer, "Content-Disposition"), [expected]);
        assert_eq!(values_of(&answer, "Content-Type"), ["application/zip"]);
        assert_eq!(values_of(&answer, "Cache-Control"), ["no-store"]);
    }
    for name in ["", "a\"b", "a/b", "a\\b", "a;b", "a\r\nb", "a\u{202e}b"] {
        let download = Download::named("application/zip", name, |_| async {});
        assert!(download.is_none(), "{name:?}");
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

/// Reads `connection` until it holds `part`; gives everything read.
async fn read_until(connection: &mut (impl AsyncReadExt + Unpin), part: &[u8]) -> Vec<u8> {
    let mut received = Vec::new();
    let mut buffer = [0; 4_096];
    while !holds(&received, part) {
        let read = connection.read(&mut buffer).await.unwrap();
        assert_ne!(read, 0, "closed before what the test waits for");
        received.extend_from_slice(&buffer[..read]);
    }
    received
}

#[tokio::test]
async fn adm_8_6_the_connections_of_a_server_that_stops_end_once_their_answers_are_written() {
    let server = start(TlsVersions::Only1_3, TrustedProxies::default()).await;
    let address = server.address;
    let mut idle = connect(address, &[&TLS13], &[b"http/1.1"]).await.unwrap();
    let mut idle_2 = connect(address, &[&TLS13], &[b"h2"]).await.unwrap();
    let mut streaming = connect(address, &[&TLS13], &[b"http/1.1"]).await.unwrap();
    let request =
        b"GET /api/v1/stream HTTP/1.1\r\nHost: ceyx.example\r\nCeyx-Request: auto\r\n\r\n";
    streaming.write_all(request).await.unwrap();
    read_until(&mut streaming, FIRST_MESSAGE).await;
    let handler = std::sync::Arc::clone(&server.handler);
    let connections = server.stopped().await;
    let mut closing = std::pin::pin!(connections.close());
    tokio::select! {
        () = &mut closing => panic!("an answer was still being written"),
        read = idle.read_u8() => assert!(read.is_err(), "an idle connection ends at once"),
    }
    let sender = handler.streams.lock().unwrap().pop().unwrap();
    assert_eq!(sender.send(SECOND_MESSAGE.to_vec()).await, Delivery::Queued);
    drop(sender);
    let ending = async {
        let read = read_until(&mut streaming, b"\r\n0\r\n\r\n").await;
        assert!(holds(&read, SECOND_MESSAGE));
        // This client speaks no HTTP/2: it leaves.
        let _ = idle_2.shutdown().await;
    };
    tokio::join!(closing, ending);
}
