//! What an answer holds while it is written: the place of a request in progress or of an open event
//! stream, given up when its body ends or its client leaves (PRF-6.2, PRF-6.3, PRF-6.14).

use std::net::{IpAddr, Ipv4Addr};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, ManualClock, ScriptedRandomness, WallTime};
use ceyx_telemetry::{OtlpDestinations, OtlpExport, OtlpSendFuture, OtlpSender, RequestTracer};
use tokio::io::AsyncWriteExt;
use tokio_rustls::rustls::version::TLS13;

use super::connections::{settle, start_serving};
use super::replies::finished;
use super::serving::{asset, connect, document_of, serving_table};
use super::{OWN_ORIGIN, head};
use crate::exchange::Exchange;
use crate::{
    Download, EventStream, Handler, InboundRequest, Reply, ReplyBody, ReplyFuture, RequestBody,
    Status, TrustedProxies,
};

/// A place of the tests: how many copies live says whether it is held.
type Place = Arc<()>;

/// A download that never ends by itself.
fn endless_download() -> ReplyBody {
    let download = Download::new("application/x-ndjson", "a.ndjson", |sender| async move {
        sender.send(b"{}\n".to_vec()).await;
        std::future::pending::<()>().await;
    });
    ReplyBody::Download(download.unwrap())
}

#[test]
fn prf_6_2_an_answer_written_whole_holds_no_place() {
    let place = Place::default();
    let file = asset().holding(Arc::clone(&place));
    let json = Reply::new(Status::Ok, ReplyBody::Json(document_of(20)));
    let json = json.holding(Arc::clone(&place));
    let empty = Reply::new(Status::NoContent, ReplyBody::Empty).holding(Arc::clone(&place));
    assert_eq!(Arc::strong_count(&place), 1);
    drop((file, json, empty));
}

#[test]
fn prf_6_2_prf_6_3_a_streamed_answer_holds_its_place_until_it_is_dropped_and_tells_nothing_of_it() {
    let (_sender, stream) = EventStream::channel();
    for body in [ReplyBody::EventStream(stream), endless_download()] {
        let place = Place::default();
        let reply = Reply::new(Status::Ok, body).holding(Arc::clone(&place));
        assert!(format!("{reply:?}").contains("places: [Place]"));
        let answer = finished(reply);
        assert_eq!(Arc::strong_count(&place), 2);
        drop(answer);
        assert_eq!(Arc::strong_count(&place), 1);
    }
}

/// A handler whose downloads hold the place of the tests.
struct Holding(Place);

impl Handler for Holding {
    fn handle(&self, _: InboundRequest) -> ReplyFuture<'_> {
        let reply = Reply::new(Status::Ok, endless_download()).holding(Arc::clone(&self.0));
        Box::pin(std::future::ready(reply))
    }
}

#[tokio::test]
async fn prf_6_2_the_place_of_a_streamed_answer_is_given_up_when_its_client_leaves() {
    let place = Place::default();
    let server = start_serving(1, None, Arc::new(Holding(Arc::clone(&place)))).await;
    let mut stream = connect(server.address, &[&TLS13], &[b"http/1.1"])
        .await
        .unwrap();
    let idle = Arc::strong_count(&place);
    let request = b"GET /healthz HTTP/1.1\r\nHost: ceyx.example\r\n\r\n";
    stream.write_all(request).await.unwrap();
    while Arc::strong_count(&place) == idle {
        tokio::task::yield_now().await;
    }
    settle().await;
    assert_eq!(Arc::strong_count(&place), idle + 1, "it is being written");
    drop(stream);
    while Arc::strong_count(&place) > idle {
        tokio::task::yield_now().await;
    }
}

/// A destination that keeps the last body it received.
#[derive(Default)]
struct Destination(Mutex<Vec<u8>>);

impl OtlpSender for Destination {
    fn send(&self, _: String, body: Vec<u8>) -> OtlpSendFuture {
        *self.0.lock().unwrap() = body;
        Box::pin(std::future::ready(Ok(200)))
    }
}

/// Whether `ceyx_requests_in_progress` is `count` in `body`, an OTLP call: between its name and that
/// of the next metric, its only point ends with the field `as_int` (6), 64 bits, compared whole,
/// since its times may hold any byte.
fn is_in_progress(body: &[u8], count: u64) -> bool {
    let place = |bytes: &[u8], part: &[u8]| bytes.windows(part.len()).position(|at| at == part);
    let name = b"ceyx_requests_in_progress";
    let after = &body[place(body, name).unwrap() + name.len()..];
    let own = &after[..place(after, b"ceyx_").unwrap_or(after.len())];
    let point = [&[0x31], count.to_le_bytes().as_slice()].concat();
    place(own, &point).is_some()
}

#[tokio::test]
async fn prf_6_14_a_download_is_a_request_in_progress_until_it_is_written() {
    let clock: Arc<ManualClock> = Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(0)));
    let destination = Arc::new(Destination::default());
    let export = OtlpExport::start(
        Arc::clone(&clock) as Arc<dyn Clock>,
        Arc::new(ScriptedRandomness::new(Vec::new())),
        Arc::clone(&destination) as Arc<dyn OtlpSender>,
        OtlpDestinations {
            metrics: Some("https://collector.test".to_owned()),
            ..OtlpDestinations::default()
        },
        "0.5.0",
    )
    .unwrap();
    let exchange = Exchange {
        table: serving_table(),
        handler: Arc::new(Holding(Place::default())),
        clock: Arc::clone(&clock) as Arc<dyn Clock>,
        randomness: Arc::new(ScriptedRandomness::new(vec![9; 100])),
        metrics: export.metrics(),
        tracer: RequestTracer::disabled(),
        own_origin: OWN_ORIGIN.to_owned(),
        trusted_proxies: TrustedProxies::default(),
    };
    let peer = IpAddr::V4(Ipv4Addr::LOCALHOST);
    let body = RequestBody::from_bytes(Vec::new());
    let answer = exchange
        .answer(head("GET", "/healthz", &[]), body, peer)
        .await;
    let sent = async || {
        settle().await;
        clock.advance(Duration::from_mins(1));
        settle().await;
        destination.0.lock().unwrap().clone()
    };
    assert!(is_in_progress(&sent().await, 1));
    drop(answer);
    assert!(is_in_progress(&sent().await, 0), "it is written");
}
