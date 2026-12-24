//! The server: it listens on its address, serves TLS on every connection (ADM-8.3), HTTP/2
//! when the client chooses it by ALPN and HTTP/1.1 otherwise (CON-26.2), and answers each
//! request through its [`Handler`], on a task of its own, so that it goes to its end when the
//! client leaves (STO-3.17). It holds the limits on connections of CON-29.13. The body
//! of an event stream is written message by message, as it comes (CON-33.6).

use std::convert::Infallible;
use std::future::Future;
use std::net::{IpAddr, SocketAddr};
use std::pin::{Pin, pin};
use std::sync::Arc;
use std::task::{Context, Poll};

use ceyx_clock_and_randomness::{Clock, Randomness};
use ceyx_contracts::error::Failure;
use ceyx_telemetry::{Metrics, RequestTracer};
use hyper::body::{Body, Bytes, Frame, Incoming, SizeHint};
use hyper::server::conn::{http1, http2};
use hyper::service::service_fn;
use hyper::{Request, Response};
use hyper_util::rt::{TokioExecutor, TokioIo, TokioTimer};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{OwnedSemaphorePermit, Semaphore, watch};
use tokio_rustls::TlsAcceptor;

use crate::accept::{ACCEPT_PAUSE, HANDSHAKE_LIMIT, Listener, OPEN_CONNECTIONS, OpenConnection};
use crate::body::RequestBody;
use crate::course::{Course, Courses};
use crate::event_stream::EventStream;
use crate::exchange::{Exchange, internal_answer};
use crate::handler::Handler;
use crate::request::{Answer, RequestHead};
use crate::served::{ServedConnections, told, until_closed};
use crate::settings::ServerSettings;
use crate::table::RouteTable;
use crate::tls::HTTP_2;

/// The most bytes of the header list of an HTTP/2 request the connection takes: above the
/// limit of CON-29.11, so that the check answers it.
const HTTP_2_HEADER_LIST_BYTES: u32 = 64 * 1_024;

/// What a server is made of besides its settings.
pub struct ServerParts {
    /// The closed table of routes (CON-26.5).
    pub table: RouteTable,
    /// The handler of every request that passes the checks.
    pub handler: Arc<dyn Handler>,
    /// The clock (ENG-4.2).
    pub clock: Arc<dyn Clock>,
    /// The randomness (ENG-4.2).
    pub randomness: Arc<dyn Randomness>,
    /// The request metrics (ADM-6.11).
    pub metrics: Metrics,
    /// The tracer of the span of each request (ADM-6.15).
    pub tracer: RequestTracer,
}

/// A server, ready to serve.
pub struct Server {
    /// What every request shares.
    exchange: Arc<Exchange>,
    /// The TLS of every connection.
    acceptor: TlsAcceptor,
    /// The most connections open at once: [`OPEN_CONNECTIONS`], fewer only in tests.
    pub(crate) open_connections: usize,
}

/// Listens on `address`.
///
/// # Errors
///
/// `CYX_INTERNAL` when the address cannot be listened on.
pub async fn listen(address: SocketAddr) -> Result<TcpListener, Failure> {
    TcpListener::bind(address)
        .await
        .map_err(|_| Failure::internal())
}

impl Server {
    /// The server of `settings` and `parts`.
    #[must_use]
    pub fn new(settings: ServerSettings, parts: ServerParts) -> Self {
        let exchange = Exchange {
            table: parts.table,
            handler: parts.handler,
            clock: parts.clock,
            randomness: parts.randomness,
            metrics: parts.metrics,
            tracer: parts.tracer,
            own_origin: settings.own_origin,
            trusted_proxies: settings.trusted_proxies,
        };
        Self {
            exchange: Arc::new(exchange),
            acceptor: TlsAcceptor::from(settings.tls),
            open_connections: OPEN_CONNECTIONS,
        }
    }

    /// Serves the connections of `listener` until `stop` ends; each connection is served on
    /// its own task, with the limits of CON-29.13. Those still open then go on, until what this
    /// gives closes them.
    pub async fn serve(
        self,
        listener: TcpListener,
        stop: impl Future<Output = ()>,
    ) -> ServedConnections {
        self.serve_from(listener, stop).await
    }

    /// Serves the connections of `listener` until `stop` ends. While as many connections as
    /// the limit are open, it accepts none; after a failed accept, it waits [`ACCEPT_PAUSE`]
    /// and keeps serving the open ones (CON-29.13).
    pub(crate) async fn serve_from(
        self,
        listener: impl Listener,
        stop: impl Future<Output = ()>,
    ) -> ServedConnections {
        let served = ServedConnections::default();
        self.accept(listener, stop, &served).await;
        served
    }

    /// Accepts the connections of [`Server::serve_from`], each told by `served` when it closes.
    async fn accept(
        self,
        listener: impl Listener,
        stop: impl Future<Output = ()>,
        served: &ServedConnections,
    ) {
        let mut stop = pin!(stop);
        let places = Arc::new(Semaphore::new(self.open_connections));
        loop {
            let place = tokio::select! {
                () = &mut stop => return,
                place = Arc::clone(&places).acquire_owned() => place,
            };
            let Ok(place) = place else {
                return;
            };
            let accepted = tokio::select! {
                () = &mut stop => return,
                accepted = listener.next() => accepted,
            };
            let Ok((stream, peer)) = accepted else {
                drop(place);
                tokio::select! {
                    () = &mut stop => return,
                    () = self.exchange.clock.sleep(ACCEPT_PAUSE) => {}
                }
                continue;
            };
            self.spawn_connection(stream, peer, place, served.subscribe());
        }
    }

    /// Serves the connection `stream` from `peer`, which holds `place`, on its own task; its
    /// handshake limit starts now. What the server writes leaves at once: otherwise the last part
    /// of an answer waits until the browser acknowledges the part before, which it puts off for
    /// up to 40 ms (PRF-8.4). A connection that cannot be set so is served all the same.
    fn spawn_connection(
        &self,
        stream: TcpStream,
        peer: SocketAddr,
        place: OwnedSemaphorePermit,
        closing: watch::Receiver<bool>,
    ) {
        let _ = stream.set_nodelay(true);
        let connection = OpenConnection {
            stream,
            peer,
            handshake_deadline: self.exchange.clock.sleep(HANDSHAKE_LIMIT),
            place,
            closing,
        };
        let acceptor = self.acceptor.clone();
        let exchange = Arc::clone(&self.exchange);
        tokio::spawn(serve_connection(acceptor, exchange, connection));
    }
}

/// Serves `connection`: TLS first, then HTTP/2 when ALPN chose it and HTTP/1.1 otherwise. A
/// connection that fails its handshake, does not end it before its deadline, or breaks ends
/// here with no answer, and gives its place back once its requests in course ended (STO-3.17). The library writes no `Date`: time is read
/// only through the port Clock and randomness (ENG-4.2).
async fn serve_connection(
    acceptor: TlsAcceptor,
    exchange: Arc<Exchange>,
    connection: OpenConnection,
) {
    let OpenConnection {
        stream,
        peer,
        handshake_deadline,
        place,
        mut closing,
    } = connection;
    let handshake = tokio::select! {
        biased;
        handshake = acceptor.accept(stream) => handshake,
        () = handshake_deadline => return,
        () = told(&mut closing) => return,
    };
    let Ok(stream) = handshake else {
        return;
    };
    let peer = peer.ip();
    let is_http_2 = stream.get_ref().1.alpn_protocol() == Some(HTTP_2);
    let courses = Courses::new(place);
    let service = service_fn(move |request: Request<Incoming>| {
        let exchange = Arc::clone(&exchange);
        let course = courses
            .clone()
            .run(async move { answer(&exchange, request, peer).await });
        async move {
            let (answer, held) = course.await.unwrap_or_else(|| (internal_answer(), None));
            Ok::<_, Infallible>(response(answer, held))
        }
    });
    let connection = TokioIo::new(stream);
    if is_http_2 {
        let served = pin!(
            http2::Builder::new(TokioExecutor::new())
                .timer(TokioTimer::new())
                .auto_date_header(false)
                .max_header_list_size(HTTP_2_HEADER_LIST_BYTES)
                .serve_connection(connection, service)
        );
        until_closed(served, http2::Connection::graceful_shutdown, closing).await;
    } else {
        let served = pin!(
            http1::Builder::new()
                .timer(TokioTimer::new())
                .auto_date_header(false)
                .serve_connection(connection, service)
        );
        until_closed(served, http1::Connection::graceful_shutdown, closing).await;
    }
}

/// The answer to `request` from `peer`.
async fn answer(exchange: &Exchange, request: Request<Incoming>, peer: IpAddr) -> Answer {
    let (parts, incoming) = request.into_parts();
    let head = RequestHead {
        method: parts.method.as_str().to_owned(),
        target: parts
            .uri
            .path_and_query()
            .map(|target| target.as_str().to_owned())
            .unwrap_or_default(),
        headers: parts
            .headers
            .iter()
            .map(|(name, value)| (name.as_str().to_owned(), value.as_bytes().to_vec()))
            .collect(),
    };
    exchange
        .answer(head, RequestBody::incoming(incoming), peer)
        .await
}

/// The response of `answer`, a download holding its place `held`; when one of its lines cannot be written, the answer of an
/// unexpected failure: 500 with no body, with the headers of ADM-8.4.
fn response(answer: Answer, held: Option<Course>) -> Response<AnswerBody> {
    written(answer, held)
        .or_else(|()| written(internal_answer(), None))
        .unwrap_or_else(|()| {
            let mut failed = Response::new(AnswerBody::Whole(None));
            *failed.status_mut() = hyper::StatusCode::INTERNAL_SERVER_ERROR;
            failed
        })
}

/// The response of `answer`, or `Err` when a line of it cannot be written.
fn written(answer: Answer, held: Option<Course>) -> Result<Response<AnswerBody>, ()> {
    let mut builder = Response::builder().status(answer.status);
    for (name, value) in &answer.headers {
        builder = builder.header(name.as_str(), value.as_str());
    }
    let body = match answer.stream {
        Some(stream) => AnswerBody::Streamed {
            stream,
            _held: held,
        },
        None => AnswerBody::Whole(Some(Bytes::from(answer.body))),
    };
    builder.body(body).map_err(|_| ())
}

/// The body of an answer.
#[derive(Debug)]
pub(crate) enum AnswerBody {
    /// All its bytes in one frame.
    Whole(Option<Bytes>),
    /// Each message of an event stream in its own frame, as it comes; the body ends when the
    /// sender of the stream is dropped (CON-33.6). A download holds the place of its request
    /// (CON-67.7).
    Streamed {
        /// The messages.
        stream: EventStream,
        /// The place of a download.
        _held: Option<Course>,
    },
}

impl Body for AnswerBody {
    type Data = Bytes;
    type Error = Infallible;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, Infallible>>> {
        match &mut *self {
            Self::Whole(bytes) => Poll::Ready(
                bytes
                    .take()
                    .filter(|bytes| !bytes.is_empty())
                    .map(|bytes| Ok(Frame::data(bytes))),
            ),
            Self::Streamed { stream, .. } => stream
                .poll_message(context)
                .map(|message| message.map(|bytes| Ok(Frame::data(Bytes::from(bytes))))),
        }
    }

    fn is_end_stream(&self) -> bool {
        match self {
            Self::Whole(bytes) => bytes.as_ref().is_none_or(Bytes::is_empty),
            Self::Streamed { .. } => false,
        }
    }

    fn size_hint(&self) -> SizeHint {
        match self {
            Self::Whole(bytes) => {
                let length = bytes.as_ref().map_or(0, Bytes::len);
                SizeHint::with_exact(u64::try_from(length).unwrap_or(u64::MAX))
            }
            Self::Streamed { .. } => SizeHint::new(),
        }
    }
}
