//! The span of each request (ADM-6.15), as an OTLP destination receives it.

use std::sync::{Arc, Mutex};

use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
use ceyx_telemetry::{OtlpDestinations, OtlpExport, OtlpSendFuture, OtlpSender};

use super::serving::{send, start_traced};
use crate::{TlsVersions, TrustedProxies};

/// A destination that keeps the bodies it receives.
#[derive(Default)]
struct Destination(Mutex<Vec<u8>>);

impl OtlpSender for Destination {
    fn send(&self, _: String, body: Vec<u8>) -> OtlpSendFuture {
        self.0.lock().unwrap().extend(body);
        Box::pin(std::future::ready(Ok(200)))
    }
}

#[tokio::test]
async fn adm_6_15_adm_6_3_every_request_is_one_span_and_nothing_it_carries_enters_it() {
    let destination = Arc::new(Destination::default());
    let export = OtlpExport::start(
        Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(0))),
        Arc::new(ScriptedRandomness::new((1..=250).collect())),
        Arc::clone(&destination) as Arc<dyn OtlpSender>,
        OtlpDestinations {
            traces: Some("https://collector.test".to_owned()),
            ..OtlpDestinations::default()
        },
        "0.4.0",
    )
    .unwrap();
    let server = start_traced(
        TlsVersions::Only1_3,
        TrustedProxies::default(),
        export.request_tracer(),
    )
    .await;
    let parent = "00-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01";
    let lines = [
        ("Ceyx-Request", "auto"),
        ("Cookie", "marked=secret-cookie"),
        ("traceparent", parent),
    ];
    for target in [
        "/api/v1/document/broken",
        "/api/v1/failure?marked=secret-value",
        "/api/v1/secret-path",
    ] {
        send(server.address, "GET", target, &lines, b"").await;
    }
    export.stop().await;
    let body = destination.0.lock().unwrap().clone();
    let count = |bytes: &[u8]| {
        body.windows(bytes.len())
            .filter(|window| *window == bytes)
            .count()
    };
    assert_eq!(count(b"ceyx.request_id"), 3);
    for name in ["GET /api/v1/document/{size}", "GET /api/v1/failure"] {
        assert_eq!(count(name.as_bytes()), 1, "{name}");
    }
    // The one that found no route has its method alone.
    assert_eq!(count(b"\x2a\x03GET"), 1);
    assert_eq!(count(b"not_found"), 2);
    // The one whose handler broke is told too.
    assert_eq!(count(b"internal"), 1);
    // The parent the client sent is ignored: neither its trace nor its span.
    assert_eq!(count(&[0x0a, 0xf7, 0x65, 0x19]), 0);
    for marked in ["secret", "marked", "127.0.0.1", "ceyx.example"] {
        assert_eq!(count(marked.as_bytes()), 0, "{marked}");
    }
}
