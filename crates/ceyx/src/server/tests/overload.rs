//! A server with too much work (ADM-5.4, PRF-6.1 to PRF-6.14; test cases 27 to 30 of
//! `performance.md`, 18 and 34 of `administration.md`): on the server state `ceyx serve` builds,
//! its maximums filled by the test, through its door or a handler of the test.

use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, ManualClock, Randomness, SystemClock, WallTime};
use ceyx_configuration::{Registry, read};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_crypto::SystemRandomness;
use ceyx_http_server::{
    CURRENT_VERSION, EventStream, FoundRoute, Handler, InboundRequest, Reply, ReplyBody,
    ReplyFuture, RequestBody, RequestHead, Route, Status,
};
use ceyx_limits::{
    HeldPlace, Maximums, PersonKey, QueryLimits, REFUSAL_ORDER, RefusalShares, ServerLoad,
    WorkClass,
};
use ceyx_telemetry::{OtlpDestinations, OtlpExport, OtlpSendFuture, OtlpSender};
use ceyx_web_door::route_table;
use tokio::sync::Semaphore;
use uuid::Uuid;

use super::door::get;
use super::library::{ADMINISTRATORS, asking, block_on, new_folder, server};
use super::{configuration_text, folder, free_port};
use crate::server::door::CountedDoor;
use crate::server::gauges::record_gauges;
use crate::server::overload::{answered_within, forget_idle_people, person_queues, server_load};
use crate::server::settings::maximums;
use crate::server::shared::Shared;

/// Makes the index of `shared` current, as a complete round of the feeds does.
fn current(shared: &Shared) {
    shared.library.start.loaded().unwrap();
    let now = shared.clock.monotonic();
    shared.library.following.completed_at(now);
}

/// The code of every refusal for overload.
const OVERLOADED: &str = "CYX_ADM_OVERLOADED";

/// The route of a panel call.
const PANEL_CALL: &str = "POST /api/v1/opens/{open}/panels";

/// The longest a refusal takes: "at once" (PRF-6.4).
const AT_ONCE: Duration = Duration::from_millis(50);

/// `count` requests in progress on `load`.
fn fill(load: &Arc<ServerLoad>, count: u32) -> Vec<HeldPlace> {
    (0..count)
        .map(|_| load.start_request(None).unwrap())
        .collect()
}

/// A request of `route`, with the headers `headers` and no body.
fn request(route: Route, headers: &[(&str, &str)]) -> InboundRequest {
    InboundRequest {
        request_id: Uuid::from_u128(1),
        head: RequestHead {
            method: route.method.as_str().to_owned(),
            target: route.pattern.as_str().to_owned(),
            headers: headers
                .iter()
                .map(|(name, value)| ((*name).to_owned(), value.as_bytes().to_vec()))
                .collect(),
        },
        route: FoundRoute::Route(route),
        contract_major: None,
        client_address: std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST),
        body: RequestBody::from_bytes(Vec::new()),
    }
}

/// The route the table writes as `label`.
fn route(label: &str) -> Route {
    let table = route_table().unwrap();
    let found = table.routes().iter().find(|route| route.label() == label);
    found.cloned().unwrap()
}

/// A handler that answers every request with 204.
struct Answering;

impl Handler for Answering {
    fn handle(&self, _: InboundRequest) -> ReplyFuture<'_> {
        Box::pin(std::future::ready(Reply::new(
            Status::NoContent,
            ReplyBody::Empty,
        )))
    }
}

/// A handler of panel calls that asks for each class of work, notes those refused, and ends when it
/// is let.
struct Asking {
    /// The load it asks.
    load: Arc<ServerLoad>,
    /// The classes refused, and the code of each refusal.
    refused: Mutex<Vec<(WorkClass, &'static str)>>,
    /// One permit once it asked.
    asked: Semaphore,
    /// One permit once it may end.
    ends: Semaphore,
}

impl Handler for Asking {
    fn handle(&self, _: InboundRequest) -> ReplyFuture<'_> {
        Box::pin(async {
            for (class, _) in REFUSAL_ORDER {
                if let Err(failure) = self.load.admit(class) {
                    let refusal = (class, failure.code_text());
                    self.refused.lock().unwrap().push(refusal);
                }
            }
            self.asked.add_permits(1);
            self.ends.acquire().await.unwrap().forget();
            Reply::new(Status::NoContent, ReplyBody::Empty)
        })
    }
}

impl Asking {
    /// The handler of the tests that asks `load`.
    fn new(load: &Arc<ServerLoad>) -> Self {
        Self {
            load: Arc::clone(load),
            refused: Mutex::default(),
            asked: Semaphore::new(0),
            ends: Semaphore::new(0),
        }
    }
}

/// Saves, checks the session of `cookie`, asks whether the server is alive and comes back from a
/// sign-in through `door`: each is served.
async fn never_refused(door: &CountedDoor, cookie: &str) {
    for number in 0..10 {
        let folder = new_folder(cookie, &format!("Folder {number}"));
        let saved = format!("{:?}", door.handle(folder).await);
        assert!(saved.contains("Ok(Created)"), "{saved}");
        let checked = door.handle(get("/api/v1/me", &asking(cookie))).await;
        assert!(format!("{checked:?}").contains("Ok(Ok)"), "{checked:?}");
    }
    let alive = door.handle(get("/healthz", &[])).await;
    assert_eq!(alive, Reply::new(Status::Ok, ReplyBody::Empty));
    let returned = door.handle(get("/signin/return?state=a&code=b", &[])).await;
    assert!(!format!("{returned:?}").contains(OVERLOADED));
}

/// Asks `door` for what counts against its maximums, as the person of `cookie`: each is refused at
/// once. Its reply is ready when it is first asked for, so it waited for nothing; how long that took
/// is judged by the median of each route, for a machine may pause any one of them.
async fn refused_at_once(door: &CountedDoor, cookie: &str) {
    for label in [
        PANEL_CALL,
        "GET /api/v1/folders",
        "GET /api/v1/events",
        "GET /signin",
    ] {
        let mut times = Vec::new();
        for _ in 0..50 {
            let request = request(route(label), &asking(cookie));
            let sent = SystemClock.monotonic();
            let mut reply = door.handle(request);
            let first = reply.as_mut().poll(&mut Context::from_waker(Waker::noop()));
            times.push(SystemClock.monotonic().duration_since(sent).unwrap());
            let Poll::Ready(reply) = first else {
                panic!("{label} waited");
            };
            assert!(format!("{reply:?}").contains(OVERLOADED), "{label}");
            tokio::task::yield_now().await;
        }
        times.sort_unstable();
        let median = times[times.len() / 2];
        assert!(median < AT_ONCE, "{label}: {median:?}");
    }
}

/// The five classes refused before the last one, each with the code of its refusal.
fn five_refused() -> Vec<(WorkClass, &'static str)> {
    let refused = REFUSAL_ORDER[..5].iter();
    refused.map(|(class, _)| (*class, OVERLOADED)).collect()
}

#[test]
fn adm_5_4_prf_6_12_test_cases_18_and_29_a_full_server_refuses_at_once_and_still_saves() {
    let (server, cookie) = server(&folder("overload-full"), ADMINISTRATORS, true);
    current(server.shared);
    let load = Arc::clone(&server.shared.load);
    let maximum = Maximums::default().requests;
    let _held = fill(&load, maximum - 1);
    let door: &'static CountedDoor = Box::leak(Box::new(server.door));
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(3)
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(async {
        // The panel call of the test is the last request that fits: the server is now full.
        let panels = Arc::new(Asking::new(&load));
        let call = tokio::spawn({
            let (load, handler) = (Arc::clone(&load), Arc::clone(&panels));
            let request = request(route(PANEL_CALL), &[]);
            async move { answered_within(&load, handler.as_ref(), request).await }
        });
        panels.asked.acquire().await.unwrap().forget();
        assert_eq!(load.requests_in_progress(), maximum);
        assert_eq!(*panels.refused.lock().unwrap(), five_refused());
        let person = cookie.clone();
        let saving = tokio::spawn(async move { never_refused(door, &person).await });
        refused_at_once(door, &cookie).await;
        saving.await.unwrap();
        panels.ends.add_permits(1);
        let answered = call.await.unwrap();
        assert_eq!(answered, Reply::new(Status::NoContent, ReplyBody::Empty));
        let list = door.handle(get("/api/v1/folders", &asking(&cookie))).await;
        assert!(format!("{list:?}").contains("Ok(Ok)"), "it has room again");
    });
}

#[test]
fn prf_6_12_the_routes_never_refused_are_a_closed_list_and_count_against_nothing() {
    let load = Arc::new(ServerLoad::new(Maximums::default(), |_| {}));
    let _held = fill(&load, Maximums::default().requests);
    let served: Vec<_> = route_table()
        .unwrap()
        .routes()
        .iter()
        .filter(|route| route.from <= CURRENT_VERSION)
        .filter(|route| {
            let request = request((*route).clone(), &[]);
            let reply = block_on(answered_within(&load, &Answering, request));
            reply == Reply::new(Status::NoContent, ReplyBody::Empty)
        })
        .map(Route::label)
        .collect();
    let mut expected = [
        "GET /api/v1/me",
        "PATCH /api/v1/me",
        "DELETE /api/v1/me/sessions/{session}",
        "POST /api/v1/folders",
        "POST /api/v1/folders/{folder}/acts",
        "POST /api/v1/entries",
        "POST /api/v1/entries/{entry}/acts",
        "GET /signin/return",
        "GET /signin/return/{issuer}",
        "POST /signout",
        "POST /backchannel-logout",
        "GET /healthz",
        "GET /readyz",
    ];
    expected.sort_unstable();
    let mut served = served;
    served.sort_unstable();
    assert_eq!(served, expected);
    let mut screen = request(route("GET /healthz"), &[]);
    screen.route = FoundRoute::Screen;
    let reply = block_on(answered_within(&load, &Answering, screen));
    assert!(format!("{reply:?}").contains(OVERLOADED));
}

#[test]
fn prf_6_8_prf_6_11_the_handler_gives_the_class_of_each_ask_of_a_panel_call() {
    let load = Arc::new(ServerLoad::new(Maximums::default(), |_| {}));
    for (others, refused) in [(1_599, 2), (1_600, 3), (1_999, 5)] {
        let _held = fill(&load, others);
        let handler = Asking::new(&load);
        handler.ends.add_permits(1);
        let request = request(route(PANEL_CALL), &[]);
        let reply = block_on(answered_within(&load, &handler, request));
        assert_eq!(reply, Reply::new(Status::NoContent, ReplyBody::Empty));
        let expected: Vec<_> = REFUSAL_ORDER[..refused]
            .iter()
            .map(|(class, _)| (*class, OVERLOADED))
            .collect();
        assert_eq!(*handler.refused.lock().unwrap(), expected, "{others}");
    }
}

/// A handler of the event stream: a stream, or a failure when it has none.
struct Streaming(bool);

impl Handler for Streaming {
    fn handle(&self, _: InboundRequest) -> ReplyFuture<'_> {
        let reply = if self.0 {
            Reply::new(Status::Ok, ReplyBody::EventStream(EventStream::channel().1))
        } else {
            Reply::failure(Failure::new(ErrorCode::SIGN_REQUIRED))
        };
        Box::pin(std::future::ready(reply))
    }
}

#[test]
fn prf_6_3_an_event_stream_is_counted_while_it_is_open_and_no_longer_as_a_request() {
    let maximums = Maximums {
        event_streams: 2,
        ..Maximums::default()
    };
    let load = Arc::new(ServerLoad::new(maximums, |_| {}));
    let open = |has_stream| {
        let request = request(route("GET /api/v1/events"), &[]);
        block_on(answered_within(&load, &Streaming(has_stream), request))
    };
    let first = open(true);
    let _second = open(true);
    assert_eq!(load.event_streams_open(), 2);
    assert_eq!(load.requests_in_progress(), 0);
    assert!(format!("{:?}", open(true)).contains(OVERLOADED));
    drop(first);
    assert_eq!(load.event_streams_open(), 1);
    assert!(format!("{:?}", open(false)).contains("CYX_SIGN_REQUIRED"));
    assert_eq!(load.event_streams_open(), 1, "a refused stream holds none");
}

#[test]
fn prf_6_13_adm_6_16_test_cases_30_and_34_a_crowded_server_is_not_ready_until_below_90_percent() {
    let (server, _) = server(&folder("overload-ready"), "", false);
    let shared = server.shared;
    current(shared);
    block_on(shared.refresh_issuer(0)).unwrap();
    shared.viewing.note_reached();
    let is_ready = || {
        let reply = block_on(server.door.handle(get("/readyz", &[])));
        reply == Reply::new(Status::Ok, ReplyBody::Empty)
    };
    let mut held = fill(&shared.load, 1_899);
    assert!(is_ready());
    held.extend(fill(&shared.load, 1));
    assert!(!is_ready(), "95 % of 2 000");
    held.truncate(1_800);
    assert!(!is_ready(), "90 % is not below 90 %");
    held.truncate(1_799);
    assert!(is_ready());
}

#[test]
fn prf_6_1_prf_6_4_prf_6_5_the_maximums_are_those_of_the_configuration() {
    let read = |server: &str| {
        let text = configuration_text(&folder("overload-settings"), free_port())
            .replace("[server]\n", &format!("[server]\n{server}"));
        maximums(&read(&text, &Registry::installation_0_5_0()).unwrap()).unwrap()
    };
    assert_eq!(read(""), Maximums::default());
    let given = read(
        "requests_in_progress = 100\nevent_streams = 200\noverload_retry_after = \"7s\"\n\
         shed_thresholds = [50, 55, 60, 65, 70, 100]\n",
    );
    assert_eq!((given.requests, given.event_streams), (100, 200));
    assert_eq!(given.shares, RefusalShares::new([50, 55, 60, 65, 70, 100]));
    assert_eq!(given.retry_after.get(), 7);
}

/// A destination that keeps the bodies it receives.
#[derive(Default)]
struct Destination(Mutex<Vec<u8>>);

impl OtlpSender for Destination {
    fn send(&self, _: String, body: Vec<u8>) -> OtlpSendFuture {
        self.0.lock().unwrap().extend(body);
        Box::pin(std::future::ready(Ok(200)))
    }
}

/// The limits Accipiter gives the people of the tests.
fn limits() -> QueryLimits {
    QueryLimits {
        requests_at_once: 8.try_into().unwrap(),
        requests_per_minute: 120.try_into().unwrap(),
    }
}

#[test]
fn prf_6_14_refusals_event_streams_and_queues_are_published_without_a_name() {
    let (server, _) = server(&folder("overload-metrics"), "", false);
    let shared = server.shared;
    let destination = Arc::new(Destination::default());
    block_on(async {
        let export = OtlpExport::start(
            Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(0))) as Arc<dyn Clock>,
            Arc::new(SystemRandomness) as Arc<dyn Randomness>,
            Arc::clone(&destination) as Arc<dyn OtlpSender>,
            OtlpDestinations {
                metrics: Some("https://collector.test".to_owned()),
                ..OtlpDestinations::default()
            },
            "0.5.0",
        )
        .unwrap();
        let metrics = export.metrics();
        let load = server_load(Maximums::default(), &metrics);
        let _held = fill(&load, 1_700);
        assert!(load.start_request(Some(WorkClass::Exports)).is_err());
        let _stream = shared.load.open_event_stream().unwrap();
        let ana = PersonKey::new("https://id.example.com", "marked-person");
        let queues = person_queues(&shared.clock_port, &shared.alive, &metrics);
        let _query = queues.join(&ana, limits()).unwrap();
        record_gauges(shared, &metrics);
        export.stop().await;
    });
    let body = std::mem::take(&mut *destination.0.lock().unwrap());
    let holds = |bytes: &[u8]| body.windows(bytes.len()).any(|window| window == bytes);
    for name in [
        "ceyx_requests_refused_total",
        "ceyx_event_streams_open",
        "ceyx_person_queue_length",
    ] {
        assert!(holds(name.as_bytes()), "{name}");
    }
    assert!(
        holds(b"\x0a\x05class\x12\x03\x0a\x014"),
        "new exports are 4"
    );
    assert!(!holds(b"marked-person"));
}

#[test]
fn prf_6_1_after_the_load_ends_nothing_of_it_is_left() {
    let (server, _) = server(&folder("overload-ended"), "", false);
    let shared = server.shared;
    block_on(async {
        let tasks = || {
            tokio::runtime::Handle::current()
                .metrics()
                .num_alive_tasks()
        };
        let (tasks_before, holders_before) = (tasks(), Arc::strong_count(&shared.load));
        let requests = fill(&shared.load, 2_000);
        let streams: Vec<_> = (0..10_000)
            .map(|_| shared.load.open_event_stream().unwrap())
            .collect();
        let mut asks = tokio::task::JoinSet::new();
        for person in 0..20 {
            let person = PersonKey::new("https://id.example.com", &person.to_string());
            for _ in 0..100 {
                let query = shared.queues.join(&person, limits()).unwrap();
                asks.spawn(async move { drop(query.turn().await) });
            }
        }
        while asks.join_next().await.is_some() {}
        drop((requests, streams));
        assert_eq!(shared.queues.people(), 20);
        let forgetting = tokio::spawn(forget_idle_people(shared));
        tokio::task::yield_now().await;
        server.clock.advance(Duration::from_mins(1));
        while shared.queues.people() > 0 {
            tokio::task::yield_now().await;
        }
        shared.begin_stopping();
        forgetting.await.unwrap();
        assert_eq!(shared.load.requests_in_progress(), 0);
        assert_eq!(shared.load.event_streams_open(), 0);
        assert!(!shared.load.is_crowded());
        assert_eq!(Arc::strong_count(&shared.load), holders_before);
        assert_eq!(tasks(), tasks_before);
    });
}
