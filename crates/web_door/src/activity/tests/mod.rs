//! The tests of `GET /activity` (CON-15.5, CON-15.15, CON-31), over a log written by the
//! recorder in a store in memory.

mod paging;
mod reading;
mod store;

use std::future::Future;
use std::net::{IpAddr, Ipv4Addr};
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use ceyx_activity_log::record::{Act, Door, Ended, RecordedAct, Recorder};
use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{ActivityRecordPersonIdentity, Uuid as ContractUuid};
use ceyx_http_server::{
    FoundRoute, Handler, InboundRequest, Reply, RequestBody, RequestHead, RouteFound,
};
use ceyx_storage::sequence::StepWriter;
use ceyx_telemetry::Metrics;
use uuid::Uuid;

use super::{ActivityHandler, ActivityReaders, Reader, ReaderFuture};
use crate::cursor::CursorKeys;
use crate::route_table;
use store::MemoryStore;

/// The issuer of the people of the tests, invented.
const ISSUER: &str = "https://id.example.test/realms/ceyx";

/// The key of `keys.sessions` of the tests, invented.
const SESSION_KEY: &[u8] = b"0f0e0d0c0b0a09080706050403020100f0e0d0c0b0a090807060504030201000";

/// The first instant of the log of the tests: 2026-06-30T05:00:00Z.
const START_NANOSECONDS: i128 = 1_782_795_600_000_000_000;

/// The person `number` of the tests.
fn person(number: usize) -> ActivityRecordPersonIdentity {
    ActivityRecordPersonIdentity {
        issuer: ISSUER.to_owned(),
        subject: format!("person-{number}"),
    }
}

/// The reader of the tests: the person `number`, with `activity` or not.
fn reader(number: usize, reads_every_record: bool) -> Reader {
    Reader {
        person: person(number),
        reads_every_record,
    }
}

/// Who reads, fixed for each test.
struct FixedReader(Result<Reader, Failure>);

impl ActivityReaders for FixedReader {
    fn reader_of<'request>(&'request self, _: &'request RequestHead) -> ReaderFuture<'request> {
        Box::pin(std::future::ready(self.0.clone()))
    }
}

/// A log in memory: the store, and the clock the records are written by.
struct Log {
    /// The store.
    store: &'static MemoryStore,
    /// The clock of the recorder.
    clock: &'static ManualClock,
    /// The recorder.
    recorder: Recorder<'static>,
}

impl Log {
    /// An empty log.
    fn new() -> Self {
        let store: &'static MemoryStore = Box::leak(Box::default());
        let clock: &'static ManualClock = Box::leak(Box::new(ManualClock::new(
            WallTime::from_unix_nanoseconds(START_NANOSECONDS),
        )));
        let bytes = (0..65_536_u32)
            .map(|index| u8::try_from(index.wrapping_mul(7) % 251).unwrap())
            .collect();
        let randomness: &'static ScriptedRandomness =
            Box::leak(Box::new(ScriptedRandomness::new(bytes)));
        let steps = StepWriter {
            store,
            clock,
            randomness,
            server: ContractUuid::parse("01938f2a-0000-7000-8000-000000000001").unwrap(),
        };
        Self {
            store,
            clock,
            recorder: Recorder::new(steps, Metrics::disabled()),
        }
    }

    /// Records `act` of the person `number` as done, one second after the last record.
    async fn record(&self, act: RecordedAct, number: usize) {
        self.clock.advance(Duration::from_secs(1));
        let person = person(number);
        let request = Uuid::from_u128(0x0190_0000_0000_7000_8000_0000_0000_0002);
        let act =
            Act::of_person(act, &person.issuer, &person.subject, Door::Browser, request).unwrap();
        self.recorder.ended(&act, Ended::Done).await.unwrap();
    }

    /// The handler over this log for `reader`, its clock at `now`.
    fn handler(&self, reader: Result<Reader, Failure>, now: WallTime) -> ActivityHandler {
        ActivityHandler::new(
            Arc::new(FixedReader(reader)),
            self.store,
            CursorKeys::from_configured(&[SESSION_KEY]).unwrap(),
            Arc::new(ManualClock::new(now)),
        )
    }

    /// The instant of the recorder's clock.
    fn now(&self) -> WallTime {
        ceyx_clock_and_randomness::Clock::wall_time(self.clock)
    }
}

/// The request `GET target`.
fn get(target: &str) -> InboundRequest {
    let table = route_table().unwrap();
    let path = target.split('?').next().unwrap();
    let route = match table.find("GET", path) {
        RouteFound::Route(route) => FoundRoute::Route(route.clone()),
        _ => panic!("GET {path} finds no route"),
    };
    InboundRequest {
        request_id: Uuid::from_u128(0x0190_0000_0000_7000_8000_0000_0000_0003),
        head: RequestHead {
            method: "GET".to_owned(),
            target: target.to_owned(),
            headers: Vec::new(),
        },
        route,
        contract_major: None,
        client_address: IpAddr::V4(Ipv4Addr::LOCALHOST),
        body: RequestBody::from_bytes(Vec::new()),
    }
}

/// The reply of `handler` to `GET target`.
async fn reply_of(handler: &ActivityHandler, target: &str) -> Reply {
    let future: Pin<Box<dyn Future<Output = Reply> + Send + '_>> = handler.handle(get(target));
    future.await
}

/// The JSON text the reply answers.
fn body_of(reply: &Reply) -> String {
    let text = format!("{reply:?}");
    let start = text.find("Json([").expect("a JSON body") + "Json([".len();
    let end = start + text[start..].find("])").unwrap();
    let bytes: Vec<u8> = text[start..end]
        .split(", ")
        .map(|byte| byte.parse().unwrap())
        .collect();
    String::from_utf8(bytes).unwrap()
}

/// The answer of `failure`.
fn failed(code: ErrorCode) -> Reply {
    Reply::failure(Failure::new(code))
}

/// Whether `reply` is `CYX_HTTP_PARAMETER_INVALID` at `/<name>`.
fn parameter_invalid_at(reply: &Reply, name: &str) -> bool {
    let text = format!("{reply:?}");
    text.contains("CYX_HTTP_PARAMETER_INVALID") && text.contains(&format!("\"/{name}\""))
}

/// The failure of a request without a valid session (SGN-4.5).
fn not_signed_in() -> Failure {
    Failure::new(ErrorCode::SIGN_REQUIRED)
}
