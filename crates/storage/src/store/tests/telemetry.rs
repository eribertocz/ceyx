//! What a store counts of its requests, its conflicts and its void steps, and their spans
//! (ADM-6.4, ADM-6.11, ADM-6.15), as an OTLP destination receives it.

use std::sync::{Arc, Mutex};

use ceyx_clock_and_randomness::Clock;
use ceyx_telemetry::{
    Door, OtlpDestinations, OtlpExport, OtlpSendFuture, OtlpSender, Outcome, StorageOperation,
};
use uuid::Uuid;

use super::s3_neighbor::{Neighbor, START, Script, found_times, keys, rig, status, warm};
use super::{TestFolder, name, randomness};
use crate::sequence::tests::{Ports, sequence, state, void};
use crate::sequence::{StepWriter, WriteOutcome};
use crate::store::{FolderUse, GuardedStore, LocalFolder, ObjectStore};

/// A destination that keeps the body of each call.
#[derive(Default)]
pub(super) struct Destination(Mutex<Vec<(String, Vec<u8>)>>);

impl OtlpSender for Destination {
    fn send(&self, address: String, body: Vec<u8>) -> OtlpSendFuture {
        self.0.lock().unwrap().push((address, body));
        Box::pin(std::future::ready(Ok(200)))
    }
}

impl Destination {
    /// The body of the last call of `signal`.
    pub(super) fn last(&self, signal: &str) -> Vec<u8> {
        let calls = self.0.lock().unwrap();
        let of_signal = calls.iter().rev().find(|(to, _)| to.ends_with(signal));
        of_signal.map(|(_, body)| body.clone()).unwrap_or_default()
    }
}

/// The export of the counts of `store` on `clock`, and where they go.
pub(super) fn counting(
    store: &dyn ObjectStore,
    clock: &Arc<dyn Clock>,
) -> (OtlpExport, Arc<Destination>) {
    let destination = Arc::new(Destination::default());
    let to = Some("https://collector.test".to_owned());
    let export = OtlpExport::start(
        Arc::clone(clock),
        randomness(),
        Arc::clone(&destination) as Arc<dyn OtlpSender>,
        OtlpDestinations {
            logs: None,
            traces: to.clone(),
            metrics: to,
        },
        "0.4.0",
    )
    .unwrap();
    let telemetry = store.telemetry().unwrap();
    telemetry.install(Arc::clone(clock), export.metrics());
    (export, destination)
}

/// How many times `body` holds `bytes`.
pub(super) fn count(body: &[u8], bytes: &[u8]) -> usize {
    body.windows(bytes.len())
        .filter(|window| *window == bytes)
        .count()
}

/// A label or an attribute `key` of the value `value` as it is sent.
pub(super) fn pair(key: &str, value: &str) -> Vec<u8> {
    let length = |text: &str| u8::try_from(text.len()).unwrap();
    let mut bytes = vec![0x0a, length(key)];
    bytes.extend(key.as_bytes());
    bytes.extend([0x12, length(value) + 2, 0x0a, length(value)]);
    bytes.extend(value.as_bytes());
    bytes
}

/// The value `value` of a counter as it is sent.
pub(super) fn integer(value: u64) -> Vec<u8> {
    let mut bytes = vec![0x31];
    bytes.extend(value.to_le_bytes());
    bytes
}

/// How many requests of `operation` ended with `outcome`, as the counter in `body` says: 0 when
/// it has no such point.
pub(super) fn requests(body: &[u8], operation: &str, outcome: &str) -> u64 {
    let label = |key: &str, value: &str| {
        let pair = pair(key, value);
        [vec![0x3a, u8::try_from(pair.len()).unwrap()], pair].concat()
    };
    let labels = [label("operation", operation), label("outcome", outcome)];
    let [first, second] = &labels;
    let either_order = [
        [first.as_slice(), second].concat(),
        [second.as_slice(), first].concat(),
    ];
    let place = either_order.iter().find_map(|labels| {
        body.windows(labels.len())
            .position(|window| window == labels)
    });
    place.map_or(0, |place| {
        let value = body[place - 8..place].try_into().unwrap();
        assert_eq!(body[place - 9], 0x31, "an integer before its labels");
        u64::from_le_bytes(value)
    })
}

#[tokio::test]
async fn rel_4_9_adm_6_11_each_request_sent_counts_a_retry_included_and_nothing_names_the_object() {
    let mut scripts = found_times(20);
    scripts.extend([status(503), status(404), status(412), Script::Close]);
    let neighbor = Neighbor::start(scripts).await;
    let rig = rig(&neighbor, keys(), vec![0; 4], START);
    warm(&rig, 20).await;
    let clock: Arc<dyn Clock> = Arc::new(rig.clock.clone());
    let store: &dyn ObjectStore = &*rig.store;
    let (export, destination) = counting(store, &clock);
    let secret = name("secret/name");
    let reading = async {
        store.read(&secret, 16).await.unwrap();
    };
    tokio::pin!(reading);
    loop {
        tokio::select! {
            biased;
            () = &mut reading => break,
            () = tokio::task::yield_now() => rig.clock.advance(std::time::Duration::from_millis(1)),
        }
    }
    store.create(&secret, vec![1]).await.unwrap();
    store.create(&secret, vec![1]).await.unwrap();
    export.stop().await;
    let body = destination.last("/v1/metrics");
    for name in [
        "ceyx_storage_requests_total",
        "ceyx_storage_request_duration_seconds",
    ] {
        assert_eq!(count(&body, name.as_bytes()), 1, "{name}");
    }
    // Of the counter and of the histogram: a read without an answer and one that finds nothing,
    // a create of an object that exists and one without an answer.
    assert_eq!(count(&body, &pair("operation", "read")), 3);
    assert_eq!(count(&body, &pair("operation", "create")), 3);
    assert_eq!(count(&body, &pair("outcome", "ok")), 2);
    assert_eq!(count(&body, &pair("outcome", "unavailable")), 2);
    assert_eq!(count(&body, b"secret"), 0);
    // One each: a read answered 503 and its retry answered 404, a create answered 412 and one
    // whose connection closed.
    for operation in ["read", "create"] {
        for outcome in ["ok", "unavailable"] {
            let times = requests(&body, operation, outcome);
            assert_eq!(times, 1, "{operation} {outcome}");
        }
    }
}

#[tokio::test]
async fn adm_6_15_the_requests_a_request_makes_are_its_spans_and_one_left_is_cancelled() {
    let folder = TestFolder::new(70);
    let inner = LocalFolder::open(folder.path(), randomness(), FolderUse::Command);
    let store = GuardedStore::new(Arc::new(inner.unwrap()));
    let clock: Arc<dyn Clock> = Arc::new(Ports::new(1).clock);
    let (export, destination) = counting(&store, &clock);
    let request = export
        .request_tracer()
        .start_request("GET /", Uuid::from_u128(1), Door::Web);
    let secret = name("secret/name");
    request
        .run(async {
            store.create(&secret, vec![1]).await.unwrap();
            store.read(&secret, 0).await.unwrap_err();
            store.list("secret/").await.unwrap();
            store.delete(&secret).await.unwrap();
            // Sent and never answered, then left.
            let telemetry = store.telemetry().unwrap();
            let sent = std::future::pending::<()>();
            let mut left =
                Box::pin(telemetry.measured(StorageOperation::List, sent, |()| Outcome::Ok));
            std::future::poll_fn(|context| {
                let _ = left.as_mut().poll(context);
                std::task::Poll::Ready(())
            })
            .await;
        })
        .await;
    request.end(Outcome::Ok);
    store.list("secret/").await.unwrap();
    export.stop().await;
    let body = destination.last("/v1/traces");
    for (name, times) in [
        ("storage create", 1),
        ("storage read", 1),
        ("storage list", 2),
        ("storage delete", 1),
    ] {
        assert_eq!(count(&body, name.as_bytes()), times, "{name}");
    }
    assert_eq!(count(&body, &pair("ceyx.outcome", "cancelled")), 1);
    assert_eq!(count(&body, b"secret"), 0);
}

#[tokio::test]
async fn rel_4_9_adm_6_4_a_step_taken_is_a_conflict_and_a_void_step_is_counted() {
    let folder = TestFolder::new(71);
    let store = LocalFolder::open(folder.path(), randomness(), FolderUse::Command).unwrap();
    let ports = Ports::new(1);
    let clock: Arc<dyn Clock> = Arc::new(ports.clock.clone());
    let (export, destination) = counting(&store, &clock);
    let writer: StepWriter<'_> = ports.writer(&store);
    let items = sequence("items/a");
    writer.write(&items, None, state("1")).await.unwrap();
    for _ in 0..3 {
        let taken = writer.write(&items, None, state("2")).await.unwrap();
        assert!(matches!(taken, WriteOutcome::Taken(_)));
    }
    for settled in 1..=7 {
        let other = sequence(&format!("items/void-{settled}"));
        writer
            .write(&other, None, void("items/a", 9))
            .await
            .unwrap();
    }
    export.stop().await;
    let body = destination.last("/v1/metrics");
    let after = |name: &str| {
        let at = body
            .windows(name.len())
            .position(|window| window == name.as_bytes())
            .unwrap();
        body[at..at + 80].to_vec()
    };
    assert_eq!(
        count(&after("ceyx_storage_conflicts_total"), &integer(3)),
        1
    );
    assert_eq!(
        count(&after("ceyx_storage_void_steps_total"), &integer(7)),
        1
    );
}
