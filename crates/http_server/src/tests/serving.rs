//! A running server for the tests, on a free port of the loopback, with an invented handler,
//! and a client that speaks TLS and HTTP/1.1 to it, or only opens the connection.

use std::fmt::Write;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex};

use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_telemetry::{Metrics, RequestTracer};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::oneshot;
use tokio_rustls::TlsConnector;
use tokio_rustls::client::TlsStream;
use tokio_rustls::rustls::crypto::aws_lc_rs::default_provider;
use tokio_rustls::rustls::pki_types::pem::PemObject;
use tokio_rustls::rustls::pki_types::{CertificateDer, ServerName};
use tokio_rustls::rustls::{ClientConfig, RootCertStore, SupportedProtocolVersion};

use super::pki::{AUTHORITY, CERTIFICATE, KEY};
use super::{route, table_of};
use crate::tls::tls_settings;
use crate::{
    BodyLimit, Caching, ContentCoding, ContentPolicy, CookieName, CookieValue, Delivery,
    EventSender, EventStream, FoundRoute, Handler, HttpMethod, InboundRequest, RedirectAddress,
    ReleaseVersion, Reply, ReplyBody, ReplyFuture, RouteTable, ServedConnections, Server,
    ServerParts, ServerSettings, SetCookie, StaticFile, Status, TlsVersions, TrustedProxies,
    listen,
};

/// The version of the routes of the test table: served by this build.
const SERVED: ReleaseVersion = ReleaseVersion::new(0, 1, 0);

/// The name the certificate of the tests is for.
const SERVER_NAME: &str = "ceyx.example";

/// The routes of the test table, each with what the test handler answers.
pub(super) fn serving_table() -> RouteTable {
    table_of(vec![
        route(HttpMethod::Get, "/api/v1/document/{size}", SERVED),
        route(HttpMethod::Post, "/api/v1/document", SERVED),
        route(HttpMethod::Get, "/api/v1/failure", SERVED),
        route(HttpMethod::Get, "/api/v1/stream", SERVED),
        route(HttpMethod::Get, "/assets/{file}", SERVED),
        route(HttpMethod::Get, "/healthz", SERVED),
        route(HttpMethod::Get, "/signin", SERVED),
        route(HttpMethod::Post, "/signout", SERVED),
    ])
}

/// The handler of the tests: what it answers depends on the route; it keeps the address of
/// the client of each request.
#[derive(Default)]
pub(super) struct TestHandler {
    /// The address of the client of each request, in order.
    pub(super) clients: Mutex<Vec<IpAddr>>,
    /// The sender of each event stream it answered, in order.
    pub(super) streams: Mutex<Vec<EventSender>>,
}

/// The first message of every event stream of the test handler.
pub(super) const FIRST_MESSAGE: &[u8] = b"id: 1\nevent: invented\ndata: {}\n\n";

/// The bytes of an invented file of the application.
pub(super) const FILE_BYTES: &[u8] = b"invented file, not compressed";
/// The same file "in Brotli": invented bytes.
pub(super) const FILE_BROTLI: &[u8] = b"invented brotli bytes";
/// The same file "in gzip": invented bytes.
pub(super) const FILE_GZIP: &[u8] = b"invented gzip bytes";

/// A JSON document of `size` bytes: `{"a":"aaa…"}`.
pub(super) fn document_of(size: usize) -> Vec<u8> {
    let mut document = b"{\"a\":\"".to_vec();
    document.resize(size - 2, b'a');
    document.extend_from_slice(b"\"}");
    document
}

impl TestHandler {
    /// The reply to `request`.
    async fn reply(&self, request: InboundRequest) -> Reply {
        self.clients.lock().unwrap().push(request.client_address);
        let FoundRoute::Route(route) = &request.route else {
            return entry_document();
        };
        match (route.method, route.pattern.as_str()) {
            (HttpMethod::Get, "/api/v1/document/{size}") => {
                let size = request.head.target.rsplit('/').next().unwrap();
                Reply::new(
                    Status::Ok,
                    ReplyBody::Json(document_of(size.parse().unwrap())),
                )
            }
            (HttpMethod::Post, "/api/v1/document") => {
                let head = request.head;
                match request
                    .body
                    .read_json(&head, BodyLimit::new(64).unwrap())
                    .await
                {
                    Ok(text) => Reply::new(Status::Created, ReplyBody::Json(text.into_bytes())),
                    Err(failure) => Reply::failure(failure),
                }
            }
            (HttpMethod::Get, "/api/v1/failure") => {
                Reply::failure(Failure::new(ErrorCode::HTTP_DOWNLOAD_NOT_FOUND))
            }
            (HttpMethod::Get, "/api/v1/stream") => self.stream().await,
            (HttpMethod::Get, "/assets/{file}") => asset(),
            (HttpMethod::Get, "/signin") => {
                let address = RedirectAddress::new("https://id.example/authorize".to_owned());
                let randomness = ScriptedRandomness::new(vec![7; 32]);
                let value = CookieValue::new(&randomness).unwrap();
                Reply::new(
                    Status::ToIdentityProvider(address.unwrap()),
                    ReplyBody::Empty,
                )
                .with_cookie(SetCookie::Set(CookieName::SignInAttempt, value))
            }
            (HttpMethod::Post, "/signout") => {
                let address = RedirectAddress::new("https://id.example/logout".to_owned());
                Reply::new(
                    Status::ToProviderSignOut(address.unwrap()),
                    ReplyBody::Empty,
                )
                .with_cookie(SetCookie::Clear(CookieName::Session))
            }
            _ => Reply::new(Status::NoContent, ReplyBody::Empty),
        }
    }
}

impl TestHandler {
    /// An event stream whose first message is already sent; its sender is kept.
    async fn stream(&self) -> Reply {
        let (sender, stream) = EventStream::channel();
        assert_eq!(sender.send(FIRST_MESSAGE.to_vec()).await, Delivery::Queued);
        self.streams.lock().unwrap().push(sender);
        Reply::new(Status::Ok, ReplyBody::EventStream(stream))
    }
}

/// The entry document of the application, on every screen path.
fn entry_document() -> Reply {
    let file = StaticFile {
        media_type: "text/html; charset=utf-8".to_owned(),
        policy: ContentPolicy::Application,
        bytes: b"<!doctype html>".to_vec(),
        compressed: Vec::new(),
    };
    Reply::new(Status::Ok, ReplyBody::File(file)).with_caching(Caching::Revalidate)
}

/// An invented file of the application, built with Brotli and gzip.
pub(super) fn asset() -> Reply {
    let file = StaticFile {
        media_type: "text/javascript".to_owned(),
        policy: ContentPolicy::File,
        bytes: FILE_BYTES.to_vec(),
        compressed: vec![
            (ContentCoding::Brotli, FILE_BROTLI.to_vec()),
            (ContentCoding::Gzip, FILE_GZIP.to_vec()),
        ],
    };
    Reply::new(Status::Ok, ReplyBody::File(file)).with_caching(Caching::Immutable)
}

impl Handler for TestHandler {
    fn handle(&self, request: InboundRequest) -> ReplyFuture<'_> {
        Box::pin(self.reply(request))
    }
}

/// A server running for a test.
pub(super) struct Running {
    /// Its address.
    pub(super) address: SocketAddr,
    /// Its handler.
    pub(super) handler: Arc<TestHandler>,
    /// Stops it when sent.
    stop: Option<oneshot::Sender<()>>,
    /// The connections it left open, once it stopped.
    served: tokio::task::JoinHandle<ServedConnections>,
}

impl Running {
    /// Stops accepting, and gives the connections left open.
    pub(super) async fn stopped(mut self) -> ServedConnections {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        (&mut self.served).await.unwrap()
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
    }
}

/// Starts a server of the test table accepting `versions` and trusting `proxies`.
pub(super) async fn start(versions: TlsVersions, proxies: TrustedProxies) -> Running {
    start_traced(versions, proxies, RequestTracer::disabled()).await
}

/// The server of [`start`], whose requests `tracer` traces.
pub(super) async fn start_traced(
    versions: TlsVersions,
    proxies: TrustedProxies,
    tracer: RequestTracer,
) -> Running {
    let settings = ServerSettings {
        listen: "127.0.0.1:0".parse().unwrap(),
        own_origin: "https://ceyx.example".to_owned(),
        trusted_proxies: proxies,
        tls: tls_settings(CERTIFICATE.as_bytes(), KEY.as_bytes(), versions).unwrap(),
    };
    let listener = listen(settings.listen).await.unwrap();
    let address = listener.local_addr().unwrap();
    let handler = Arc::new(TestHandler::default());
    let parts = ServerParts {
        table: serving_table(),
        handler: handler.clone(),
        clock: Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(
            1_765_000_000_000_000_000,
        ))),
        randomness: Arc::new(ScriptedRandomness::new(vec![9; 10_000])),
        metrics: Metrics::disabled(),
        tracer,
    };
    let (stop, stopped) = oneshot::channel();
    let server = Server::new(settings, parts);
    let connections = tokio::spawn(server.serve(listener, async {
        let _ = stopped.await;
    }));
    Running {
        address,
        handler,
        stop: Some(stop),
        served: connections,
    }
}

/// A TLS connection to `address` that offers `versions` and the ALPN names `protocols`.
///
/// # Errors
///
/// The error of the handshake.
pub(super) async fn connect(
    address: SocketAddr,
    versions: &[&'static SupportedProtocolVersion],
    protocols: &[&[u8]],
) -> std::io::Result<TlsStream<TcpStream>> {
    let stream = TcpStream::connect(address).await?;
    handshake(stream, versions, protocols).await
}

/// The TLS of the open connection `stream`, offering `versions` and the ALPN names
/// `protocols`.
///
/// # Errors
///
/// The error of the handshake.
pub(super) async fn handshake(
    stream: TcpStream,
    versions: &[&'static SupportedProtocolVersion],
    protocols: &[&[u8]],
) -> std::io::Result<TlsStream<TcpStream>> {
    let mut roots = RootCertStore::empty();
    roots
        .add(CertificateDer::from_pem_slice(AUTHORITY.as_bytes()).unwrap())
        .unwrap();
    let mut settings = ClientConfig::builder_with_provider(Arc::new(default_provider()))
        .with_protocol_versions(versions)
        .unwrap()
        .with_root_certificates(roots)
        .with_no_client_auth();
    settings.alpn_protocols = protocols.iter().map(|name| name.to_vec()).collect();
    let name = ServerName::try_from(SERVER_NAME).unwrap();
    TlsConnector::from(Arc::new(settings))
        .connect(name, stream)
        .await
}

/// An answer as a test client reads it.
#[derive(Debug)]
pub(super) struct Received {
    /// The status code.
    pub(super) status: u16,
    /// The header lines, names in lower case, in order.
    pub(super) headers: Vec<(String, String)>,
    /// The body.
    pub(super) body: Vec<u8>,
}

impl Received {
    /// The values of the header `name`.
    pub(super) fn values(&self, name: &str) -> Vec<&str> {
        self.headers
            .iter()
            .filter(|(header, _)| header.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
            .collect()
    }
}

/// Sends `method target` with the header lines `lines` and `body` over HTTP/1.1 and TLS 1.3,
/// and reads the answer.
pub(super) async fn send(
    address: SocketAddr,
    method: &str,
    target: &str,
    lines: &[(&str, &str)],
    body: &[u8],
) -> Received {
    let versions = [&tokio_rustls::rustls::version::TLS13];
    let mut stream = connect(address, &versions, &[b"http/1.1"]).await.unwrap();
    let mut request = format!("{method} {target} HTTP/1.1\r\nHost: {SERVER_NAME}\r\n");
    request.push_str("Connection: close\r\n");
    for (name, value) in lines {
        write!(request, "{name}: {value}\r\n").unwrap();
    }
    write!(request, "Content-Length: {}\r\n\r\n", body.len()).unwrap();
    stream.write_all(request.as_bytes()).await.unwrap();
    stream.write_all(body).await.unwrap();
    let mut received = Vec::new();
    let _ = stream.read_to_end(&mut received).await;
    parse(&received)
}

/// The answer of HTTP/1.1 in `bytes`.
fn parse(bytes: &[u8]) -> Received {
    let end = bytes
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .unwrap();
    let head = std::str::from_utf8(&bytes[..end]).unwrap();
    let mut lines = head.split("\r\n");
    let status = lines
        .next()
        .unwrap()
        .split(' ')
        .nth(1)
        .unwrap()
        .parse()
        .unwrap();
    let headers = lines
        .map(|line| {
            let (name, value) = line.split_once(": ").unwrap();
            (name.to_ascii_lowercase(), value.to_owned())
        })
        .collect();
    Received {
        status,
        headers,
        body: bytes[end + 4..].to_vec(),
    }
}
