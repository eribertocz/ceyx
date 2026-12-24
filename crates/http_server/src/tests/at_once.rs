//! What the server writes leaves at once (PRF-8.4, CON-33.6): no part of an answer waits until
//! the browser acknowledges the part before, and an answer is not cut into more writes than its
//! size needs.

use std::io;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
use ceyx_telemetry::{Metrics, RequestTracer};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio_rustls::rustls::version::TLS12;

use super::pki::{CERTIFICATE, KEY};
use super::serving::{FIRST_MESSAGE, TestHandler, handshake, serving_table};
use super::transport::{HEADERS_FRAME, HTTP_2_PREFACE};
use crate::accept::Listener;
use crate::tls::tls_settings;
use crate::{Server, ServerParts, ServerSettings, TlsVersions, TrustedProxies};

/// The type of a TLS record that carries what the application writes.
const APPLICATION_DATA: u8 = 23;

/// The most bytes of an answer in one TLS record.
const MOST_IN_RECORD: usize = 16_384;

/// The sockets of the connections a server accepted.
type Accepted = Arc<Mutex<Vec<std::net::TcpStream>>>;

/// A listener that keeps a second handle of each socket it accepts.
struct Watched {
    /// The listening socket.
    listener: TcpListener,
    /// The sockets accepted.
    accepted: Accepted,
}

impl Listener for Watched {
    async fn next(&self) -> io::Result<(TcpStream, SocketAddr)> {
        let (stream, peer) = self.listener.accept().await?;
        let stream = stream.into_std()?;
        self.accepted.lock().unwrap().push(stream.try_clone()?);
        Ok((TcpStream::from_std(stream)?, peer))
    }
}

/// Starts a server of the test table on the machine itself: its address and the sockets it
/// accepts.
async fn start() -> (SocketAddr, Accepted) {
    let versions = TlsVersions::Also1_2;
    let settings = ServerSettings {
        listen: "127.0.0.1:0".parse().unwrap(),
        own_origin: "https://ceyx.example".to_owned(),
        trusted_proxies: TrustedProxies::default(),
        tls: tls_settings(CERTIFICATE.as_bytes(), KEY.as_bytes(), versions).unwrap(),
    };
    let start = WallTime::from_unix_nanoseconds(1_765_000_000_000_000_000);
    let parts = ServerParts {
        table: serving_table(),
        handler: Arc::new(TestHandler::default()),
        clock: Arc::new(ManualClock::new(start)),
        randomness: Arc::new(ScriptedRandomness::new(vec![9; 10_000])),
        metrics: Metrics::disabled(),
        tracer: RequestTracer::disabled(),
    };
    let listener = TcpListener::bind(settings.listen).await.unwrap();
    let address = listener.local_addr().unwrap();
    let accepted = Accepted::default();
    let watched = Watched {
        listener,
        accepted: Arc::clone(&accepted),
    };
    let server = Server::new(settings, parts);
    tokio::spawn(server.serve_from(watched, std::future::pending()));
    (address, accepted)
}

#[tokio::test]
async fn prf_8_4_every_connection_writes_without_waiting_for_an_acknowledgment() {
    let (address, accepted) = start().await;
    for protocol in PROTOCOLS {
        let stream = TcpStream::connect(address).await.unwrap();
        let _connection = handshake(stream, &[&TLS12], &[protocol]).await.unwrap();
        let socket = accepted.lock().unwrap().pop().unwrap();
        assert!(socket.nodelay().unwrap());
    }
}

/// Passes on what `client` and the server at `address` send each other, and notes in `written`
/// what the server sends.
async fn pass_on(client: TcpListener, address: SocketAddr, written: Arc<Mutex<Vec<u8>>>) {
    let (client, _) = client.accept().await.unwrap();
    let server = TcpStream::connect(address).await.unwrap();
    let (mut from_client, mut to_client) = client.into_split();
    let (mut from_server, mut to_server) = server.into_split();
    tokio::spawn(async move { tokio::io::copy(&mut from_client, &mut to_server).await });
    let mut buffer = [0; 4_096];
    while let Ok(read @ 1..) = from_server.read(&mut buffer).await {
        written.lock().unwrap().extend_from_slice(&buffer[..read]);
        to_client.write_all(&buffer[..read]).await.unwrap();
    }
}

/// The sizes of the TLS records of an application in `bytes`, which begin with a record.
fn records(mut bytes: &[u8]) -> Vec<usize> {
    let mut sizes = Vec::new();
    while let [kind, _, _, high, low, rest @ ..] = bytes {
        let size = usize::from(u16::from_be_bytes([*high, *low]));
        if *kind == APPLICATION_DATA {
            sizes.push(size);
        }
        bytes = rest.get(size..).unwrap_or_default();
    }
    sizes
}

/// The versions of HTTP, by their ALPN names.
const PROTOCOLS: [&[u8]; 2] = [b"h2", b"http/1.1"];

/// The empty SETTINGS frame that acknowledges those of the client (RFC 9113, 6.5).
const SETTINGS_ACKNOWLEDGED: &[u8] = &[0, 0, 0, 4, 1, 0, 0, 0, 0];

/// The request `GET target`, in `protocol`.
fn request_of(target: &str, protocol: &[u8]) -> Vec<u8> {
    if protocol != b"h2" {
        let head = format!("GET {target} HTTP/1.1\r\nHost: ceyx.example\r\nCeyx-Request: auto");
        return format!("{head}\r\n\r\n").into_bytes();
    }
    // `:method: GET`, `:scheme: https`, `:path`, `:authority` and `ceyx-request` (RFC 7541).
    let mut block = vec![0x82, 0x87];
    let mut add = |form: &[u8], text: &str| {
        block.extend_from_slice(form);
        block.push(u8::try_from(text.len()).unwrap());
        block.extend_from_slice(text.as_bytes());
    };
    add(&[0x04], target);
    add(&[0x01], "ceyx.example");
    add(&[0x00], "ceyx-request");
    add(&[], "auto");
    let length = u8::try_from(block.len()).unwrap();
    let mut frame = vec![0, 0, length, HEADERS_FRAME, 0x05, 0, 0, 0, 1];
    frame.extend_from_slice(&block);
    frame
}

/// Reads `connection` until what it gives holds `end`.
async fn read_to(connection: &mut (impl AsyncReadExt + Unpin), end: &[u8]) {
    let mut received = Vec::new();
    let mut buffer = [0; 4_096];
    while !received.windows(end.len()).any(|window| window == end) {
        let read = connection.read(&mut buffer).await.unwrap();
        assert_ne!(read, 0, "the answer ended before what the test waits for");
        received.extend_from_slice(&buffer[..read]);
    }
}

/// The records of the answer to `GET target` over `protocol`, up to the one that holds `end`.
async fn records_of(target: &str, protocol: &[u8], end: &[u8]) -> Vec<usize> {
    let (address, _) = start().await;
    let relay = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let relay_address = relay.local_addr().unwrap();
    let written = Arc::new(Mutex::new(Vec::new()));
    tokio::spawn(pass_on(relay, address, Arc::clone(&written)));
    let stream = TcpStream::connect(relay_address).await.unwrap();
    let connection = handshake(stream, &[&TLS12], &[protocol]).await;
    let mut connection = connection.unwrap();
    if protocol == b"h2" {
        connection.write_all(HTTP_2_PREFACE).await.unwrap();
        read_to(&mut connection, SETTINGS_ACKNOWLEDGED).await;
    }
    let before = written.lock().unwrap().len();
    let request = request_of(target, protocol);
    connection.write_all(&request).await.unwrap();
    read_to(&mut connection, end).await;
    let written = written.lock().unwrap();
    records(&written[before..])
}

#[tokio::test]
async fn prf_8_4_the_head_of_an_answer_and_the_first_part_of_its_body_are_written_together() {
    for protocol in PROTOCOLS {
        let small = records_of("/api/v1/document/900", protocol, b"\"}").await;
        assert_eq!(small.len(), 1, "{small:?}");
        // Under the 65 535 bytes HTTP/2 sends before the client asks for more (RFC 9113, 6.9.2).
        let size = 60_000;
        let target = format!("/api/v1/document/{size}");
        let large = records_of(&target, protocol, b"\"}").await;
        // A frame of HTTP/2 is as long as a record without its own head: it takes two.
        assert!(large.len() <= 2 * (size / MOST_IN_RECORD + 1), "{large:?}");
    }
}

#[tokio::test]
async fn con_33_6_the_first_message_of_a_stream_is_written_with_its_head() {
    for protocol in PROTOCOLS {
        let stream = records_of("/api/v1/stream", protocol, FIRST_MESSAGE).await;
        assert_eq!(stream.len(), 1, "{stream:?}");
    }
}
