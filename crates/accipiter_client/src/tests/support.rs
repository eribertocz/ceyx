//! What the tests of the client share: its clock, its callers and what they ask.

use std::num::NonZeroU32;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ceyx_clock_and_randomness::{
    Clock, ManualClock, MonotonicInstant, Randomness, ScriptedRandomness, Sleep, WallTime,
};
use ceyx_contracts::error::{ErrorClass, Failure};
use ceyx_contracts::generated::Instant;
use ceyx_http_client::HttpClient;

use super::laboratory::Laboratory;
use crate::document::object;
use crate::{
    AccessToken, Accipiter, AccipiterClient, BrakeShare, CallFailure, Called, Caller,
    NeighborError, PersonCapabilities, QueryAnswer, QueryRequest, ResultFormat, SessionMoment,
    SessionOpening, SessionTicket, TokenStanding,
};

/// The question `p_kpi_01/value` of the fixtures.
pub(super) const QUESTION: &str = r#"{"metrics":["amount_01"],"nonportable_extensions":[{"data":{"date_range":{"dimension":"sales.order_date","from":"2026-01-01","to":"2026-06-30"},"namespace":"menura","version":1},"vendor_name":"MENURA"}]}"#;

/// The question `p_line_05/marks` of the fixtures, a row for each of six months.
pub(super) const MONTHS: &str = r#"{"dimensions":["sales.order_date"],"metrics":["amount_05"],"nonportable_extensions":[{"data":{"date_range":{"dimension":"sales.order_date","from":"2026-01-01","to":"2026-06-30"},"namespace":"menura","order_by":[{"direction":"asc","nulls":"last","output":"order_date"}],"time_grains":[{"dimension":"sales.order_date","grain":"month"}],"version":1},"vendor_name":"MENURA"}]}"#;

/// The limits of the calls of the tests (PRF-4): those of a call, of a silence and of a result of
/// the laboratory. A sleep of another time is the wait of a retry.
const LIMITS: [Duration; 3] = [
    Duration::from_secs(5),
    Duration::from_secs(30),
    Duration::from_secs(45),
];

/// A clock that moves only when a test says it, on which the wait of a retry ends at once and is
/// written down: no test waits.
#[derive(Clone)]
pub(super) struct TestClock {
    /// The time.
    time: ManualClock,
    /// The wait of each retry.
    waits: Arc<Mutex<Vec<Duration>>>,
    /// Whether the time moves by the wait of a retry.
    moves: bool,
}

impl TestClock {
    /// A clock, which moves by the wait of each retry when it `moves`.
    fn new(moves: bool) -> Self {
        Self {
            time: ManualClock::new(WallTime::from_unix_nanoseconds(0)),
            waits: Arc::default(),
            moves,
        }
    }

    /// Moves the time by `duration`.
    pub(super) fn advance(&self, duration: Duration) {
        self.time.advance(duration);
    }

    /// The wait of each retry until now, in milliseconds.
    pub(super) fn waits(&self) -> Vec<u128> {
        let waits = self.waits.lock().unwrap();
        waits.iter().map(Duration::as_millis).collect()
    }
}

impl Clock for TestClock {
    fn wall_time(&self) -> WallTime {
        self.time.wall_time()
    }

    fn monotonic(&self) -> MonotonicInstant {
        self.time.monotonic()
    }

    fn sleep(&self, duration: Duration) -> Sleep {
        if LIMITS.contains(&duration) {
            return self.time.sleep(duration);
        }
        self.waits.lock().unwrap().push(duration);
        if self.moves {
            self.time.advance(duration);
        }
        Sleep::new(std::future::ready(()))
    }
}

/// The randomness that gives `bytes`, then nothing.
fn scripted(bytes: &[u8]) -> Arc<dyn Randomness> {
    Arc::new(ScriptedRandomness::new(bytes.to_vec()))
}

/// The client of the Accipiter at `address` on a clock that moves by the wait of each retry, whose
/// randomness is always the middle.
pub(super) fn client(address: &str) -> (AccipiterClient, TestClock) {
    client_of(address, true, &[0, 128].repeat(4_096))
}

/// The client of the Accipiter at `address`, whose clock moves by the wait of a retry when it
/// `moves` and whose randomness gives `random`.
pub(super) fn client_of(address: &str, moves: bool, random: &[u8]) -> (AccipiterClient, TestClock) {
    let clock = TestClock::new(moves);
    let http = HttpClient::new(Arc::new(clock.clone())).unwrap();
    let port = Arc::new(clock.clone());
    let client = AccipiterClient::new(address, http, port, scripted(random));
    (client, clock)
}

/// A laboratory, its client and the clock of the client.
pub(super) fn started() -> (Laboratory, AccipiterClient, TestClock) {
    let laboratory = Laboratory::start(&[]);
    let (client, clock) = client(&laboratory.address);
    (laboratory, client, clock)
}

/// A caller whose token, `token`, Accipiter already accepted.
pub(super) fn caller(token: &str) -> Caller {
    Caller {
        token: AccessToken::new(token.to_owned()),
        standing: TokenStanding::Accepted,
        brake: BrakeShare(NonZeroU32::new(10).unwrap()),
    }
}

/// The caller Ana, whose token is a JWT of the subject `ana`.
pub(super) fn ana() -> Caller {
    caller("any.eyJzdWIiOiJhbmEifQ.any")
}

/// The session on the current publication, on the instant `reference_time`.
pub(super) fn opening(reference_time: &str) -> SessionOpening {
    SessionOpening::Current(SessionMoment {
        reference_time: Instant::parse(reference_time).unwrap(),
        time_zone: None,
        life: None,
    })
}

/// What a query needs: the ticket of a session of `caller` and their capabilities.
pub(super) async fn session(
    client: &AccipiterClient,
    caller: &Caller,
) -> (SessionTicket, PersonCapabilities) {
    let opening = opening("2026-06-30T16:00:00Z");
    let opened = client.open_session(caller, &opening).await;
    let ticket = opened.outcome.unwrap().ticket;
    let capabilities = client.capabilities(caller).await.outcome.unwrap();
    (ticket, capabilities)
}

/// The query of `question`, its result in `format`.
pub(super) fn query(question: &str, format: ResultFormat) -> QueryRequest {
    let body = format!(
        r#"{{"contract":"accipiter.request","contract_version":"1.0.0","query":{question}}}"#
    );
    QueryRequest {
        body: object(body.as_bytes()).unwrap(),
        format,
    }
}

/// Asks [`QUESTION`] in `json` for Ana, in the session `session`.
pub(super) async fn ask(
    client: &AccipiterClient,
    session: &(SessionTicket, PersonCapabilities),
) -> Called<QueryAnswer> {
    let question = query(QUESTION, ResultFormat::Json);
    client
        .query(&ana(), &session.0, &session.1, &question)
        .await
}

/// The error of Accipiter that `called` ended with.
pub(super) fn neighbor<T: std::fmt::Debug>(called: Called<T>) -> NeighborError {
    match called.outcome {
        Err(CallFailure::Neighbor(error)) => *error,
        other => panic!("not an error of Accipiter: {other:?}"),
    }
}

/// The failure of Ceyx that `called` ended with.
pub(super) fn of_ceyx<T: std::fmt::Debug>(called: Called<T>) -> Failure {
    match called.outcome {
        Err(CallFailure::Call(failure)) => failure,
        other => panic!("not a failure of the call: {other:?}"),
    }
}

/// Checks that `failure` is `CYX_ADM_NEIGHBOR_UNAVAILABLE`, of the class `unavailable` with a wait
/// of 30 seconds.
pub(super) fn assert_unavailable(failure: &Failure) {
    assert_eq!(failure.code_text(), "CYX_ADM_NEIGHBOR_UNAVAILABLE");
    assert_eq!(failure.class(), ErrorClass::Unavailable);
    assert_eq!(failure.retry_after_seconds().unwrap().get(), 30);
}
