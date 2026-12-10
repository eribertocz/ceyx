//! A neighbor for the tests: a local server that reads each request and writes raw HTTP/1.1
//! bytes. It never reads the time: it tells the test what it did through a channel.

use std::sync::Arc;

use ceyx_clock_and_randomness::{ManualClock, WallTime};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use crate::HttpClient;

/// What the neighbor does once it has read a request.
#[derive(Clone)]
pub(super) enum Behavior {
    /// Writes these bytes, then waits for the next request on the same connection.
    Answer(&'static [u8]),
    /// Writes nothing and keeps the connection open.
    Silence,
    /// Writes these bytes, then nothing, and keeps the connection open.
    Part(&'static [u8]),
    /// Closes the connection without answering.
    Close,
}

/// A running neighbor.
pub(super) struct Neighbor {
    /// `http://127.0.0.1:<port>`.
    pub(super) base: String,
    /// Each request read, as text, sent once the neighbor has read it (or written its part).
    pub(super) requests: UnboundedReceiver<String>,
}

impl Neighbor {
    /// Starts a neighbor that behaves as `behavior` on every request.
    pub(super) async fn start(behavior: Behavior) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let port = listener.local_addr().expect("address").port();
        let (sender, requests) = unbounded_channel();
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                tokio::spawn(serve(stream, behavior.clone(), sender.clone()));
            }
        });
        Self {
            base: format!("http://127.0.0.1:{port}"),
            requests,
        }
    }

    /// Waits until the neighbor tells it has read a request, and gives it.
    pub(super) async fn next_request(&mut self) -> String {
        self.requests.recv().await.expect("a request")
    }
}

/// Serves one connection.
async fn serve(mut stream: TcpStream, behavior: Behavior, sender: UnboundedSender<String>) {
    loop {
        let Some(request) = read_request(&mut stream).await else {
            return;
        };
        match behavior {
            Behavior::Answer(bytes) => {
                sender.send(request).expect("test listens");
                stream.write_all(bytes).await.expect("write");
            }
            Behavior::Silence => {
                sender.send(request).expect("test listens");
                std::future::pending::<()>().await;
            }
            Behavior::Part(bytes) => {
                stream.write_all(bytes).await.expect("write");
                stream.flush().await.expect("flush");
                sender.send(request).expect("test listens");
                std::future::pending::<()>().await;
            }
            Behavior::Close => {
                sender.send(request).expect("test listens");
                return;
            }
        }
    }
}

/// Reads one request: its head and the body its `content-length` gives; `None` at the end of
/// the connection.
async fn read_request(stream: &mut TcpStream) -> Option<String> {
    let mut received = Vec::new();
    let mut buffer = [0_u8; 1024];
    loop {
        if let Some(end) = find(&received, b"\r\n\r\n") {
            let head = String::from_utf8_lossy(&received[..end]).to_lowercase();
            let length = head
                .lines()
                .find_map(|line| line.strip_prefix("content-length: "))
                .map_or(0, |value| value.trim().parse::<usize>().expect("length"));
            if received.len() >= end + 4 + length {
                return Some(String::from_utf8_lossy(&received).into_owned());
            }
        }
        let read = stream.read(&mut buffer).await.ok()?;
        if read == 0 {
            return None;
        }
        received.extend_from_slice(&buffer[..read]);
    }
}

/// The position of `needle` in `haystack`.
fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

/// A manual clock and a client on it.
pub(super) fn client() -> (ManualClock, Arc<HttpClient>) {
    let clock = ManualClock::new(WallTime::from_unix_nanoseconds(0));
    let client = HttpClient::new(Arc::new(clock.clone())).expect("client");
    (clock, Arc::new(client))
}

/// Lets the other tasks run a few times.
pub(super) async fn yield_a_few_times() {
    for _ in 0..20 {
        tokio::task::yield_now().await;
    }
}
