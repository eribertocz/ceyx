//! The handler of `GET /events`, the event stream (CON-14, CON-33).

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use ceyx_contracts::error::Failure;
use ceyx_events::{EventStreams, SessionLog};
use ceyx_http_server::{
    Caching, EventStream, Handler, InboundRequest, Reply, ReplyBody, ReplyFuture, RequestHead,
    Status,
};
use ceyx_storage::sequence::SequenceName;

/// The header that marks what a request is for the idle time (CON-29.1, SGN-4.8).
const REQUEST_HEADER: &str = "Ceyx-Request";

/// The mark of a request that is not an act of the person (CON-29.1).
const NOT_AN_ACT: &[u8] = b"auto";

/// The header in which a receiver gives the last `id` it saw (CON-33.2).
const LAST_EVENT_ID_HEADER: &str = "Last-Event-ID";

/// The future of the session of a stream.
pub type StreamSessionFuture<'request> =
    Pin<Box<dyn Future<Output = Result<SequenceName, Failure>> + Send + 'request>>;

/// The session of a request, which the composition root gives (SGN-4.5).
pub trait StreamSession: Send + Sync {
    /// The name of the sequence of the valid session of `head` (`Sessions::of_request`).
    ///
    /// # Errors
    ///
    /// `not_signed_in` without a valid session (SGN-4.5); the failure of storage.
    fn sequence<'request>(
        &'request self,
        head: &'request RequestHead,
    ) -> StreamSessionFuture<'request>;
}

/// The handler of `GET /events` (CON-33): the stream of the session of the request, which
/// [`EventStreams`] feeds until the session ends or the connection closes.
pub struct EventsHandler {
    /// The streams of the server.
    streams: Arc<EventStreams>,
    /// The session of a request.
    sessions: Arc<dyn StreamSession>,
    /// The sequences of the sessions, read through the seal.
    log: Arc<dyn SessionLog>,
}

impl EventsHandler {
    /// The handler that opens streams in `streams`, for the session `sessions` gives, reading
    /// its steps through `log`.
    #[must_use]
    pub fn new(
        streams: Arc<EventStreams>,
        sessions: Arc<dyn StreamSession>,
        log: Arc<dyn SessionLog>,
    ) -> Self {
        Self {
            streams,
            sessions,
            log,
        }
    }

    /// The reply to `request`: the stream, `text/event-stream` and `no-store` (CON-33.6), or the
    /// failure of the session check or of `CYX_EVENT_TOO_MANY_STREAMS` (CON-14.10).
    async fn reply(&self, request: InboundRequest) -> Reply {
        let head = not_an_act(&request.head);
        let sequence = match self.sessions.sequence(&head).await {
            Ok(sequence) => sequence,
            Err(failure) => return Reply::failure(failure),
        };
        let last_event_id = last_event_id(&head);
        let (sender, stream) = EventStream::channel();
        let opened = self
            .streams
            .open(
                self.log.as_ref(),
                sequence,
                last_event_id.as_deref(),
                Box::new(sender),
            )
            .await;
        match opened {
            Ok(()) => Reply::new(Status::Ok, ReplyBody::EventStream(stream))
                .with_caching(Caching::NoStore),
            Err(failure) => Reply::failure(failure),
        }
    }
}

impl Handler for EventsHandler {
    fn handle(&self, request: InboundRequest) -> ReplyFuture<'_> {
        Box::pin(self.reply(request))
    }
}

/// `head` with `Ceyx-Request: auto` alone: a stream is never an act of the person, so it
/// never moves "last used" of the session (CON-33.5, SGN-4.8).
fn not_an_act(head: &RequestHead) -> RequestHead {
    let mut headers: Vec<(String, Vec<u8>)> = head
        .headers
        .iter()
        .filter(|(name, _)| !name.eq_ignore_ascii_case(REQUEST_HEADER))
        .cloned()
        .collect();
    headers.push((REQUEST_HEADER.to_owned(), NOT_AN_ACT.to_vec()));
    RequestHead {
        method: head.method.clone(),
        target: head.target.clone(),
        headers,
    }
}

/// The last `id` of `head` (CON-33.2): `None` without `Last-Event-ID`, an empty value, which
/// no cursor is, when it appears more than once.
fn last_event_id(head: &RequestHead) -> Option<Vec<u8>> {
    let mut values = head
        .headers
        .iter()
        .filter(|(name, _)| name.eq_ignore_ascii_case(LAST_EVENT_ID_HEADER))
        .map(|(_, value)| value.clone());
    let first = values.next()?;
    Some(if values.next().is_some() {
        Vec::new()
    } else {
        first
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::net::{IpAddr, Ipv4Addr};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
    use ceyx_contracts::document::Node;
    use ceyx_contracts::error::{ErrorCode, Failure};
    use ceyx_contracts::generated::{SessionsSessionDevice, SessionsSessionKind, Uuid};
    use ceyx_events::{EventStreams, SessionLifetimes};
    use ceyx_http_server::{
        FoundRoute, Handler, InboundRequest, Reply, RequestBody, RequestHead, RouteFound,
    };
    use ceyx_index::session::{SessionEntry, SessionPerson};
    use ceyx_roles::{Groups, Role};
    use ceyx_sign_in::accipiter_token::TokenAcceptance;
    use ceyx_sign_in::attempt::SecretText;
    use ceyx_sign_in::session::{SessionRecord, SessionTokens, session_use};
    use ceyx_storage::sequence::SequenceName;
    use ceyx_storage::session::{
        SealedSteps, SessionIdentifier, SessionKeys, SessionUse, TokenGeneration,
    };
    use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

    use super::{EventsHandler, StreamSession, StreamSessionFuture, last_event_id};
    use crate::route_table;

    /// The key of `keys.sessions` of the tests: the bytes 0x20 to 0x3f.
    const KEY: &str = "202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f";

    /// A store in memory.
    #[derive(Default)]
    struct MemoryStore(Mutex<BTreeMap<String, Vec<u8>>>);

    impl ObjectStore for MemoryStore {
        fn create<'a>(
            &'a self,
            name: &'a ObjectName,
            body: Vec<u8>,
        ) -> StoreFuture<'a, CreateOutcome> {
            let mut objects = self.0.lock().unwrap();
            let outcome = if objects.contains_key(name.as_str()) {
                CreateOutcome::Exists
            } else {
                objects.insert(name.as_str().to_owned(), body);
                CreateOutcome::Created
            };
            Box::pin(std::future::ready(Ok(outcome)))
        }

        fn read<'a>(&'a self, name: &'a ObjectName, _: u64) -> StoreFuture<'a, ReadOutcome> {
            let found = self.0.lock().unwrap().get(name.as_str()).cloned();
            Box::pin(std::future::ready(Ok(
                found.map_or(ReadOutcome::Absent, ReadOutcome::Found)
            )))
        }

        fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
            let names = self
                .0
                .lock()
                .unwrap()
                .keys()
                .filter(|name| name.starts_with(prefix))
                .map(|name| ObjectName::new(name).unwrap())
                .collect();
            Box::pin(std::future::ready(Ok(names)))
        }

        fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
            self.0.lock().unwrap().remove(name.as_str());
            Box::pin(std::future::ready(Ok(())))
        }
    }

    /// The store, keys, clock and randomness of a server, leaked for the life of a test.
    fn steps() -> &'static SealedSteps<'static> {
        let clock: &'static ManualClock = Box::leak(Box::new(ManualClock::new(
            WallTime::from_unix_nanoseconds(0),
        )));
        let randomness: &'static ScriptedRandomness = Box::leak(Box::new(ScriptedRandomness::new(
            (0..4_096_u32)
                .map(|index| u8::try_from(index % 251).unwrap())
                .collect(),
        )));
        Box::leak(Box::new(SealedSteps {
            store: Box::leak(Box::new(MemoryStore::default())),
            keys: Box::leak(Box::new(
                SessionKeys::from_configured(&[KEY.as_bytes()]).unwrap(),
            )),
            clock,
            randomness,
            server: Uuid::parse("0193b0a0-0000-7000-8000-000000000001").unwrap(),
        }))
    }

    /// Writes the first step of a live session in `steps` and gives the name of its sequence.
    async fn live_session(steps: &SealedSteps<'_>) -> SequenceName {
        let sequence = SessionIdentifier::from_bytes([7; 32]).sequence().unwrap();
        let record = SessionRecord {
            entry: SessionEntry {
                person: SessionPerson::new(
                    "https://login.example.invalid".to_owned(),
                    "person-1".to_owned(),
                ),
                sid: None,
                kind: SessionsSessionKind::Person,
                started: WallTime::from_unix_nanoseconds(0),
            },
            role: Role::Reader,
            groups: Groups::from_claim(Some(&Node::List(vec![Node::Text("readers".to_owned())]))),
            device: SessionsSessionDevice::Computer,
            last_used: WallTime::from_unix_nanoseconds(0),
            tokens: SessionTokens {
                access_token: SecretText::new("access-token-1".to_owned()),
                refresh_token: None,
                access_expires: None,
                generation: TokenGeneration::new(1).unwrap(),
                acceptance: TokenAcceptance::Accepted,
            },
            openings: Vec::new(),
        };
        steps
            .write(&sequence, None, record.step().unwrap())
            .await
            .unwrap()
            .unwrap();
        sequence
    }

    /// The session of a request: the answer given, and every head it was asked with.
    struct FixedSession {
        /// The answer.
        answer: Result<SequenceName, Failure>,
        /// The heads asked with.
        heads: Mutex<Vec<RequestHead>>,
    }

    impl StreamSession for FixedSession {
        fn sequence<'request>(
            &'request self,
            head: &'request RequestHead,
        ) -> StreamSessionFuture<'request> {
            self.heads.lock().unwrap().push(head.clone());
            Box::pin(std::future::ready(self.answer.clone()))
        }
    }

    /// The handler over `steps`, whose sessions `sessions` gives.
    fn handler(steps: &'static SealedSteps<'static>, sessions: Arc<FixedSession>) -> EventsHandler {
        let lifetimes = SessionLifetimes {
            idle: Duration::from_hours(2),
            longest: Duration::from_hours(12),
            warn_idle: Duration::from_mins(2),
            warn_longest: Duration::from_mins(5),
        };
        let clock = Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(0)));
        EventsHandler::new(
            Arc::new(EventStreams::new(clock, lifetimes)),
            sessions,
            Arc::new(SealedStepsLog(steps)),
        )
    }

    /// The sealed steps of a test, as the log of the sessions.
    struct SealedStepsLog(&'static SealedSteps<'static>);

    impl ceyx_events::SessionLog for SealedStepsLog {
        fn end<'a>(&'a self, sequence: &'a SequenceName) -> ceyx_events::LogFuture<'a> {
            ceyx_events::SessionLog::end(self.0, sequence)
        }

        fn step<'a>(
            &'a self,
            sequence: &'a SequenceName,
            number: ceyx_storage::sequence::StepNumber,
        ) -> ceyx_events::LogFuture<'a> {
            ceyx_events::SessionLog::step(self.0, sequence, number)
        }
    }

    /// `GET /events` with `headers`.
    fn request(headers: &[(&str, &str)]) -> InboundRequest {
        let table = route_table().unwrap();
        let RouteFound::Route(route) = table.find("GET", "/api/v1/events") else {
            panic!("no route of the events");
        };
        InboundRequest {
            request_id: uuid::Uuid::from_u128(9),
            head: RequestHead {
                method: "GET".to_owned(),
                target: "/api/v1/events".to_owned(),
                headers: headers
                    .iter()
                    .map(|(name, value)| ((*name).to_owned(), value.as_bytes().to_vec()))
                    .collect(),
            },
            route: FoundRoute::Route(route.clone()),
            contract_major: None,
            client_address: IpAddr::V4(Ipv4Addr::new(192, 0, 2, 9)),
            body: RequestBody::from_bytes(Vec::new()),
        }
    }

    #[tokio::test]
    async fn con_33_1_get_events_answers_the_stream_of_the_session_never_stored() {
        let steps = steps();
        let sequence = live_session(steps).await;
        let sessions = Arc::new(FixedSession {
            answer: Ok(sequence),
            heads: Mutex::default(),
        });
        let reply = handler(steps, sessions)
            .handle(request(&[("Ceyx-Request", "auto")]))
            .await;
        let shown = format!("{reply:?}");
        assert!(shown.contains("outcome: Ok(Ok)"), "{shown}");
        assert!(shown.contains("body: EventStream("), "{shown}");
        assert!(shown.contains("caching: NoStore"), "{shown}");
    }

    #[tokio::test]
    async fn con_33_5_a_stream_is_never_an_act_of_the_person() {
        let steps = steps();
        let sequence = live_session(steps).await;
        let sessions = Arc::new(FixedSession {
            answer: Ok(sequence),
            heads: Mutex::default(),
        });
        let events = handler(steps, Arc::clone(&sessions));
        events
            .handle(request(&[("Ceyx-Request", "act"), ("ceyx-request", "act")]))
            .await;
        events.handle(request(&[])).await;
        for head in sessions.heads.lock().unwrap().iter() {
            assert_eq!(session_use(head), SessionUse::NotAUse);
            let marks: Vec<&[u8]> = head
                .headers
                .iter()
                .filter(|(name, _)| name.eq_ignore_ascii_case("Ceyx-Request"))
                .map(|(_, value)| value.as_slice())
                .collect();
            assert_eq!(marks, [b"auto".as_slice()]);
        }
    }

    #[tokio::test]
    async fn sgn_4_5_a_stream_without_a_valid_session_is_refused() {
        let steps = steps();
        let refused = Failure::new(ErrorCode::SIGN_REQUIRED);
        let sessions = Arc::new(FixedSession {
            answer: Err(refused),
            heads: Mutex::default(),
        });
        let reply = handler(steps, sessions).handle(request(&[])).await;
        assert_eq!(reply, Reply::failure(refused));
    }

    #[test]
    fn con_33_2_the_last_id_is_read_from_last_event_id_and_twice_is_no_cursor() {
        let head = |headers: &[(&str, &str)]| request(headers).head;
        assert_eq!(last_event_id(&head(&[])), None);
        assert_eq!(
            last_event_id(&head(&[("Last-Event-ID", "s000000000000002a")])),
            Some(b"s000000000000002a".to_vec())
        );
        assert_eq!(
            last_event_id(&head(&[("last-event-id", "a"), ("Last-Event-ID", "b")])),
            Some(Vec::new())
        );
    }
}
