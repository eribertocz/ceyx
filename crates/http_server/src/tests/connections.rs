//! The limits on connections (CON-29.13, test case 30 of `contracts/http.md`): a connection
//! with no TLS handshake is closed after 10 seconds; while the most connections are open, the
//! next waits in the queue of the system; after a failed accept the server pauses 100
//! milliseconds and keeps serving. The limit of open connections is lowered in a test so that
//! it holds few descriptors; its value is checked on its own.

use std::future::Future;
use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
use ceyx_telemetry::Metrics;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::oneshot;
use tokio_rustls::client::TlsStream;
use tokio_rustls::rustls::version::TLS13;

use super::pki::{CERTIFICATE, KEY};
use super::serving::{TestHandler, handshake, serving_table};
use crate::accept::{ACCEPT_PAUSE, HANDSHAKE_LIMIT, Listener, OPEN_CONNECTIONS};
use crate::tls::tls_settings;
use crate::{Handler, Server, ServerParts, ServerSettings, TlsVersions, TrustedProxies};

/// One millisecond of the manual clock.
const MILLISECOND: Duration = Duration::from_millis(1);

/// A listener whose accept fails once, at the call `failing_call`, as when descriptors are
/// exhausted; it counts its calls.
struct ScriptedListener {
    /// The listening socket.
    listener: TcpListener,
    /// The call, counted from 1, that fails.
    failing_call: Option<usize>,
    /// The calls made.
    calls: Arc<AtomicUsize>,
}

impl Listener for ScriptedListener {
    fn next(&self) -> impl Future<Output = io::Result<(TcpStream, SocketAddr)>> + Send {
        let call = self.calls.fetch_add(1, Ordering::SeqCst) + 1;
        let fails = self.failing_call == Some(call);
        async move {
            if fails {
                Err(io::Error::other("too many open files"))
            } else {
                self.listener.accept().await
            }
        }
    }
}

/// A server running for a test of its connections, on a manual clock.
pub(super) struct Limited {
    /// Its address.
    pub(super) address: SocketAddr,
    /// Its clock.
    clock: ManualClock,
    /// The calls of accept made.
    calls: Arc<AtomicUsize>,
    /// Stops it when dropped.
    _stop: oneshot::Sender<()>,
}

impl Limited {
    /// The calls of accept made.
    pub(super) fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }

    /// Waits until accept has been called `calls` times.
    async fn until_calls(&self, calls: usize) {
        while self.calls() < calls {
            tokio::task::yield_now().await;
        }
    }
}

/// Starts a server of the test table that holds at most `open_connections` and whose accept
/// fails at `failing_call`.
async fn start_limited(open_connections: usize, failing_call: Option<usize>) -> Limited {
    start_serving(
        open_connections,
        failing_call,
        Arc::new(TestHandler::default()),
    )
    .await
}

/// Starts the server of [`start_limited`] with `handler`.
pub(super) async fn start_serving(
    open_connections: usize,
    failing_call: Option<usize>,
    handler: Arc<dyn Handler>,
) -> Limited {
    let settings = ServerSettings {
        listen: "127.0.0.1:0".parse().unwrap(),
        own_origin: "https://ceyx.example".to_owned(),
        trusted_proxies: TrustedProxies::default(),
        tls: tls_settings(CERTIFICATE.as_bytes(), KEY.as_bytes(), TlsVersions::Only1_3).unwrap(),
    };
    let listener = TcpListener::bind(settings.listen).await.unwrap();
    let address = listener.local_addr().unwrap();
    let clock = ManualClock::new(WallTime::from_unix_nanoseconds(1_765_000_000_000_000_000));
    let parts = ServerParts {
        table: serving_table(),
        handler,
        clock: Arc::new(clock.clone()),
        randomness: Arc::new(ScriptedRandomness::new(vec![9; 10_000])),
        metrics: Metrics::disabled(),
        tracer: ceyx_telemetry::RequestTracer::disabled(),
    };
    let mut server = Server::new(settings, parts);
    server.open_connections = open_connections;
    let calls = Arc::new(AtomicUsize::new(0));
    let listener = ScriptedListener {
        listener,
        failing_call,
        calls: Arc::clone(&calls),
    };
    let (stop, stopped) = oneshot::channel::<()>();
    tokio::spawn(server.serve_from(listener, async {
        let _ = stopped.await;
    }));
    Limited {
        address,
        clock,
        calls,
        _stop: stop,
    }
}

/// Lets the server and the connections run for a while, without moving the clock.
pub(super) async fn settle() {
    for _ in 0..200 {
        tokio::task::yield_now().await;
    }
}

/// A TLS connection to `address` that keeps itself open.
async fn open(address: SocketAddr) -> TlsStream<TcpStream> {
    let stream = TcpStream::connect(address).await.unwrap();
    handshake(stream, &[&TLS13], &[b"http/1.1"]).await.unwrap()
}

/// The status line of the answer to `GET /healthz` on the open connection `stream`.
async fn health<S: AsyncReadExt + AsyncWriteExt + Unpin>(stream: &mut S) -> String {
    stream
        .write_all(b"GET /healthz HTTP/1.1\r\nHost: ceyx.example\r\n\r\n")
        .await
        .unwrap();
    let mut received = Vec::new();
    while !received.ends_with(b"\r\n\r\n") {
        let mut byte = [0; 1];
        stream.read_exact(&mut byte).await.unwrap();
        received.push(byte[0]);
    }
    let text = String::from_utf8(received).unwrap();
    text.split("\r\n").next().unwrap().to_owned()
}

/// The status line of the answer to `GET /healthz` on a new connection to `address`.
pub(super) async fn health_of_new(address: SocketAddr) -> String {
    health(&mut open(address).await).await
}

#[test]
fn con_29_13_the_limits_are_constants() {
    assert_eq!(HANDSHAKE_LIMIT, Duration::from_secs(10));
    assert_eq!(OPEN_CONNECTIONS, 4_096);
    assert_eq!(ACCEPT_PAUSE, Duration::from_millis(100));
}

#[tokio::test]
async fn con_29_13_a_server_holds_at_most_4096_connections() {
    let server = start_limited(OPEN_CONNECTIONS, None).await;
    let settings = ServerSettings {
        listen: server.address,
        own_origin: "https://ceyx.example".to_owned(),
        trusted_proxies: TrustedProxies::default(),
        tls: tls_settings(CERTIFICATE.as_bytes(), KEY.as_bytes(), TlsVersions::Only1_3).unwrap(),
    };
    let parts = ServerParts {
        table: serving_table(),
        handler: Arc::new(TestHandler::default()),
        clock: Arc::new(server.clock.clone()),
        randomness: Arc::new(ScriptedRandomness::new(Vec::new())),
        metrics: Metrics::disabled(),
        tracer: ceyx_telemetry::RequestTracer::disabled(),
    };
    assert_eq!(
        Server::new(settings, parts).open_connections,
        OPEN_CONNECTIONS
    );
}

#[tokio::test]
async fn con_29_13_a_connection_without_a_handshake_is_closed_after_ten_seconds_with_no_answer() {
    let server = start_limited(OPEN_CONNECTIONS, None).await;
    let mut idle = TcpStream::connect(server.address).await.unwrap();
    let late = TcpStream::connect(server.address).await.unwrap();
    assert_eq!(
        health_of_new(server.address).await,
        "HTTP/1.1 204 No Content"
    );
    server
        .clock
        .advance(HANDSHAKE_LIMIT.checked_sub(MILLISECOND).unwrap());
    settle().await;
    let mut late = handshake(late, &[&TLS13], &[b"http/1.1"]).await.unwrap();
    assert_eq!(health(&mut late).await, "HTTP/1.1 204 No Content");
    let mut byte = [0; 1];
    assert_eq!(
        idle.try_read(&mut byte).unwrap_err().kind(),
        io::ErrorKind::WouldBlock,
        "still open before 10 seconds"
    );
    server.clock.advance(Duration::from_secs(1) + MILLISECOND);
    let mut received = Vec::new();
    let _ = idle.read_to_end(&mut received).await;
    assert!(received.is_empty(), "closed with no answer");
    assert_eq!(health(&mut late).await, "HTTP/1.1 204 No Content");
}

#[tokio::test]
async fn con_29_13_while_the_most_connections_are_open_the_next_waits_in_the_queue() {
    let server = start_limited(2, None).await;
    let mut first = open(server.address).await;
    let mut second = open(server.address).await;
    assert_eq!(health(&mut first).await, "HTTP/1.1 204 No Content");
    assert_eq!(health(&mut second).await, "HTTP/1.1 204 No Content");
    let address = server.address;
    let waiting = tokio::spawn(health_of_new(address));
    settle().await;
    assert_eq!(server.calls(), 2, "no accept while the most are open");
    assert!(!waiting.is_finished(), "the next waits in the queue");
    drop(first);
    assert_eq!(waiting.await.unwrap(), "HTTP/1.1 204 No Content");
    assert_eq!(server.calls(), 3);
    assert_eq!(health(&mut second).await, "HTTP/1.1 204 No Content");
}

#[tokio::test]
async fn con_29_13_after_a_failed_accept_the_server_pauses_and_keeps_serving() {
    let server = start_limited(OPEN_CONNECTIONS, Some(2)).await;
    let mut open_one = open(server.address).await;
    assert_eq!(health(&mut open_one).await, "HTTP/1.1 204 No Content");
    server.until_calls(2).await;
    settle().await;
    assert_eq!(server.calls(), 2, "no accept during the pause: no spin");
    assert_eq!(health(&mut open_one).await, "HTTP/1.1 204 No Content");
    let address = server.address;
    let waiting = tokio::spawn(health_of_new(address));
    server
        .clock
        .advance(ACCEPT_PAUSE.checked_sub(MILLISECOND).unwrap());
    settle().await;
    assert_eq!(server.calls(), 2, "no accept before 100 milliseconds");
    assert!(!waiting.is_finished());
    server.clock.advance(MILLISECOND);
    assert_eq!(waiting.await.unwrap(), "HTTP/1.1 204 No Content");
}
