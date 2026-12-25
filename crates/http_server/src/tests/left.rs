//! A request goes to its end when the client leaves it (STO-3.17), within the bound of its
//! connection, which holds its place until the last of its requests ends (CON-29.13, storage
//! test case 43).

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::Semaphore;
use tokio_rustls::client::TlsStream;
use tokio_rustls::rustls::version::TLS13;

use super::connections::{Limited, health_of_new, settle, start_serving};
use super::serving::connect;
use super::transport::{HEADERS_FRAME, HTTP_2_PREFACE, healthz_headers_frame, next_frame};
use crate::course::REQUESTS_IN_COURSE;
use crate::{Handler, InboundRequest, Reply, ReplyBody, ReplyFuture, Status};

/// The type of a `RST_STREAM` frame (RFC 9113, 6.4).
const RESET_FRAME: u8 = 3;

/// The type of a PING frame (RFC 9113, 6.7).
const PING_FRAME: u8 = 6;

/// How many requests a client opens before it leaves them, fewer than the resets an HTTP/2
/// server takes for an attack while they wait to be accepted.
pub(super) const LEFT_AT_ONCE: u32 = 10;

/// How many times a test lets the server run before it says that something never happened.
const MOST_TURNS: usize = 200_000;

/// A handler whose requests end only when the test lets them.
struct Held {
    /// One permit for each request that may end.
    ends: Semaphore,
    /// The requests in course.
    in_course: AtomicUsize,
    /// The most requests in course at once.
    most: AtomicUsize,
    /// The requests that reached their end.
    ended: AtomicUsize,
}

impl Held {
    /// A handler that has no request yet.
    fn new() -> Arc<Self> {
        Arc::new(Self {
            ends: Semaphore::new(0),
            in_course: AtomicUsize::new(0),
            most: AtomicUsize::new(0),
            ended: AtomicUsize::new(0),
        })
    }

    /// Waits until `count` requests are in course.
    async fn until_in_course(&self, count: usize) {
        for _ in 0..MOST_TURNS {
            if self.in_course.load(Ordering::SeqCst) == count {
                return;
            }
            tokio::task::yield_now().await;
        }
        let now = self.in_course.load(Ordering::SeqCst);
        panic!("{now} requests in course, never {count}");
    }
}

impl Handler for Held {
    fn handle(&self, _: InboundRequest) -> ReplyFuture<'_> {
        Box::pin(async move {
            let now = self.in_course.fetch_add(1, Ordering::SeqCst) + 1;
            self.most.fetch_max(now, Ordering::SeqCst);
            self.ends.acquire().await.unwrap().forget();
            self.in_course.fetch_sub(1, Ordering::SeqCst);
            self.ended.fetch_add(1, Ordering::SeqCst);
            Reply::new(Status::NoContent, ReplyBody::Empty)
        })
    }
}

/// A server of `handler` that holds one connection at once.
async fn start_one(handler: &Arc<Held>) -> Limited {
    start_serving(1, None, Arc::clone(handler) as _).await
}

/// A connection of HTTP/2 to `server`, its preface sent.
pub(super) async fn open_http_2(server: &Limited) -> TlsStream<TcpStream> {
    let mut stream = connect(server.address, &[&TLS13], &[b"h2"]).await.unwrap();
    stream.write_all(HTTP_2_PREFACE).await.unwrap();
    stream
}

/// The number of the stream of the request `index`, counted from 0: the odd ones, in order.
const fn stream_of(index: u32) -> u32 {
    index * 2 + 1
}

/// Asks for the requests from `first`, `count` of them, on `stream`.
pub(super) async fn ask(stream: &mut TlsStream<TcpStream>, first: u32, count: u32) {
    for index in first..first + count {
        let frame = healthz_headers_frame(stream_of(index));
        stream.write_all(&frame).await.unwrap();
    }
}

/// Waits until the server has read all that was sent on `stream`: until it answers a PING.
pub(super) async fn until_read(stream: &mut TlsStream<TcpStream>) {
    let mut ping = vec![0, 0, 8, PING_FRAME, 0, 0, 0, 0, 0];
    ping.extend_from_slice(b"invented");
    stream.write_all(&ping).await.unwrap();
    while next_frame(stream).await.0 != PING_FRAME {}
    settle().await;
}

/// Leaves the requests from `first`, `count` of them, on `stream`: each is reset as no longer
/// needed (`CANCEL`).
pub(super) async fn leave(stream: &mut TlsStream<TcpStream>, first: u32, count: u32) {
    for index in first..first + count {
        let mut reset = vec![0, 0, 4, RESET_FRAME, 0];
        reset.extend_from_slice(&stream_of(index).to_be_bytes());
        reset.extend_from_slice(&8_u32.to_be_bytes());
        stream.write_all(&reset).await.unwrap();
    }
}

#[test]
fn sto_3_17_a_connection_has_at_most_100_requests_in_course() {
    assert_eq!(REQUESTS_IN_COURSE, 100);
}

#[tokio::test]
async fn sto_3_17_a_request_goes_to_its_end_when_its_connection_closes() {
    let handler = Held::new();
    let server = start_one(&handler).await;
    let mut stream = connect(server.address, &[&TLS13], &[b"http/1.1"])
        .await
        .unwrap();
    let request = b"GET /healthz HTTP/1.1\r\nHost: ceyx.example\r\n\r\n";
    stream.write_all(request).await.unwrap();
    handler.until_in_course(1).await;
    drop(stream);
    let waiting = tokio::spawn(health_of_new(server.address));
    settle().await;
    assert_eq!(handler.in_course.load(Ordering::SeqCst), 1);
    assert_eq!(server.calls(), 1, "its place is held until it ends");
    handler.ends.add_permits(1);
    handler.until_in_course(0).await;
    assert_eq!(handler.ended.load(Ordering::SeqCst), 1);
    handler.ends.add_permits(1);
    assert_eq!(waiting.await.unwrap(), "HTTP/1.1 204 No Content");
}

#[tokio::test]
async fn sto_3_17_con_29_13_test_case_43_300_requests_left_at_once_are_never_more_than_100_in_course()
 {
    let handler = Held::new();
    let server = start_one(&handler).await;
    let mut stream = open_http_2(&server).await;
    for first in (0..300).step_by(LEFT_AT_ONCE.try_into().unwrap()) {
        ask(&mut stream, first, LEFT_AT_ONCE).await;
        until_read(&mut stream).await;
        leave(&mut stream, first, LEFT_AT_ONCE).await;
    }
    until_read(&mut stream).await;
    handler.until_in_course(REQUESTS_IN_COURSE).await;
    drop(stream);
    let waiting = tokio::spawn(health_of_new(server.address));
    settle().await;
    assert_eq!(server.calls(), 1, "its place is held by those left");
    handler.ends.add_permits(REQUESTS_IN_COURSE - 1);
    handler.until_in_course(1).await;
    settle().await;
    assert_eq!(server.calls(), 1, "its place is held by the last one");
    handler.ends.add_permits(1);
    handler.until_in_course(0).await;
    handler.ends.add_permits(1);
    assert_eq!(waiting.await.unwrap(), "HTTP/1.1 204 No Content");
    assert_eq!(server.calls(), 2);
    assert_eq!(handler.most.load(Ordering::SeqCst), REQUESTS_IN_COURSE);
}

#[tokio::test]
async fn sto_3_17_the_requests_after_100_wait_for_one_of_them_to_end() {
    let handler = Held::new();
    let server = start_one(&handler).await;
    let mut stream = open_http_2(&server).await;
    let most = u32::try_from(REQUESTS_IN_COURSE).unwrap();
    for first in (0..most).step_by(LEFT_AT_ONCE.try_into().unwrap()) {
        ask(&mut stream, first, LEFT_AT_ONCE).await;
        until_read(&mut stream).await;
        leave(&mut stream, first, LEFT_AT_ONCE).await;
    }
    ask(&mut stream, most, 1).await;
    until_read(&mut stream).await;
    handler.until_in_course(REQUESTS_IN_COURSE).await;
    assert_eq!(handler.most.load(Ordering::SeqCst), REQUESTS_IN_COURSE);
    handler.ends.add_permits(REQUESTS_IN_COURSE + 1);
    loop {
        let (kind, stream_id, _) = next_frame(&mut stream).await;
        if kind == HEADERS_FRAME {
            assert_eq!(
                stream_id,
                stream_of(most),
                "only the one not left is answered"
            );
            break;
        }
    }
    assert_eq!(handler.ended.load(Ordering::SeqCst), REQUESTS_IN_COURSE + 1);
    assert_eq!(handler.most.load(Ordering::SeqCst), REQUESTS_IN_COURSE);
}

/// A handler that breaks.
struct Broken;

impl Handler for Broken {
    fn handle(&self, _: InboundRequest) -> ReplyFuture<'_> {
        Box::pin(async { panic!("an invented defect") })
    }
}

#[tokio::test]
async fn sto_3_17_a_request_that_breaks_gives_its_place_back_and_answers_500() {
    let server = start_serving(1, None, Arc::new(Broken)).await;
    for _ in 0..2 {
        let mut stream = connect(server.address, &[&TLS13], &[b"http/1.1"])
            .await
            .unwrap();
        let request = b"GET /healthz HTTP/1.1\r\nHost: ceyx.example\r\nConnection: close\r\n\r\n";
        stream.write_all(request).await.unwrap();
        let mut received = Vec::new();
        let _ = stream.read_to_end(&mut received).await;
        assert!(received.starts_with(b"HTTP/1.1 500 "), "{received:?}");
    }
}
