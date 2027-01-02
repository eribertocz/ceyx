//! The tests of the events (CON-14, CON-33, SGN-4.3, SGN-7.2), over a store in memory with real
//! sealed steps, one file per part: the messages, replay, the news of Accipiter, the versions published, what a step of a session sends, and
//! what time sends.

mod library;
mod live;
mod messages;
mod news;
mod read_only;
mod replay;
mod timing;
mod versions;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, Node, read_document,
};
use ceyx_contracts::generated::{
    EventDocument, SessionsSessionDevice, SessionsSessionKind, Uuid, read_event,
};
use ceyx_http_server::Delivery;
use ceyx_index::session::{SessionEntry, SessionPerson, session_end_body};
use ceyx_roles::{Groups, Role};
use ceyx_sign_in::accipiter_token::TokenAcceptance;
use ceyx_sign_in::attempt::SecretText;
use ceyx_sign_in::session::{SessionRecord, SessionTokens};
use ceyx_storage::sequence::{NewStep, SequenceName, Step, StepHolding, WriteOutcome};
use ceyx_storage::session::{SealedSteps, SessionIdentifier, SessionKeys, TokenGeneration};
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use crate::{EventStreams, SessionLifetimes, SinkFuture, StreamSink};

/// The key of `keys.sessions` of the tests: the bytes 0x20 to 0x3f.
const KEY: &str = "202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f";

/// 2027-01-15T08:00:00Z, when the sessions of the tests start.
pub(super) const START: i128 = 1_800_000_000_000_000_000;

/// The nanoseconds of one second.
const NANOSECONDS_PER_SECOND: i128 = 1_000_000_000;

/// The times of SGN-2.10 by default: 2 hours idle, 12 hours longest, warnings 2 and 5 minutes.
pub(super) const LIFETIMES: SessionLifetimes = SessionLifetimes {
    idle: Duration::from_hours(2),
    longest: Duration::from_hours(12),
    warn_idle: Duration::from_mins(2),
    warn_longest: Duration::from_mins(5),
};

/// A store in memory.
#[derive(Default)]
pub(super) struct MemoryStore(Mutex<BTreeMap<String, Vec<u8>>>);

impl ObjectStore for MemoryStore {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            let mut objects = self.0.lock().unwrap();
            if objects.contains_key(name.as_str()) {
                return Ok(CreateOutcome::Exists);
            }
            objects.insert(name.as_str().to_owned(), body);
            Ok(CreateOutcome::Created)
        })
    }

    fn read<'a>(&'a self, name: &'a ObjectName, _: u64) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async move {
            Ok(self
                .0
                .lock()
                .unwrap()
                .get(name.as_str())
                .cloned()
                .map_or(ReadOutcome::Absent, ReadOutcome::Found))
        })
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        Box::pin(async move {
            Ok(self
                .0
                .lock()
                .unwrap()
                .keys()
                .filter(|name| name.starts_with(prefix))
                .map(|name| ObjectName::new(name).unwrap())
                .collect())
        })
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        Box::pin(async move {
            self.0.lock().unwrap().remove(name.as_str());
            Ok(())
        })
    }
}

/// The instant `seconds` after [`START`].
pub(super) fn at(seconds: i128) -> WallTime {
    WallTime::from_unix_nanoseconds(START + seconds * NANOSECONDS_PER_SECOND)
}

/// A store shared by the servers of a test, its keys and randomness, and a clock.
pub(super) struct Setup {
    /// The store.
    pub(super) store: MemoryStore,
    /// The keys of `keys.sessions`.
    keys: SessionKeys,
    /// The clock of every server.
    pub(super) clock: Arc<ManualClock>,
    /// The randomness of the writes.
    randomness: ScriptedRandomness,
}

impl Setup {
    /// An empty store at [`START`].
    pub(super) fn new() -> Self {
        Self {
            store: MemoryStore::default(),
            keys: SessionKeys::from_configured(&[KEY.as_bytes()]).unwrap(),
            clock: Arc::new(ManualClock::new(at(0))),
            randomness: ScriptedRandomness::new(
                (0..400_000_u32)
                    .map(|index| u8::try_from((index * 7 + index / 251) % 251).unwrap())
                    .collect(),
            ),
        }
    }

    /// The sealed steps over the store.
    pub(super) fn steps(&self) -> SealedSteps<'_> {
        SealedSteps {
            store: &self.store,
            keys: &self.keys,
            clock: self.clock.as_ref(),
            randomness: &self.randomness,
            server: Uuid::parse("0193b0a0-0000-7000-8000-000000000001").unwrap(),
        }
    }

    /// The streams of a server on the clock, with the times of [`LIFETIMES`].
    pub(super) fn streams(&self) -> Arc<EventStreams> {
        Arc::new(EventStreams::new(self.clock.clone(), LIFETIMES))
    }
}

/// A session of the tests and its last step.
pub(super) struct Session {
    /// The name of its sequence.
    pub(super) sequence: SequenceName,
    /// What it holds.
    pub(super) record: SessionRecord,
    /// Its last step.
    pub(super) last: Option<Step>,
}

impl Session {
    /// A session of an author in group `authors`, started and last used at [`START`].
    pub(super) fn new(seed: u8) -> Self {
        let identifier = SessionIdentifier::from_bytes([seed; 32]);
        let record = SessionRecord {
            entry: SessionEntry {
                person: SessionPerson::new(
                    "https://login.example.invalid".to_owned(),
                    "person-0001".to_owned(),
                ),
                sid: Some("provider-session-1".to_owned()),
                kind: SessionsSessionKind::Person,
                started: at(0),
            },
            role: Role::Author,
            groups: groups(&["authors"]),
            device: SessionsSessionDevice::Computer,
            last_used: at(0),
            tokens: SessionTokens {
                access_token: SecretText::new("access-token-0001".to_owned()),
                refresh_token: None,
                access_expires: None,
                generation: TokenGeneration::new(1).unwrap(),
                acceptance: TokenAcceptance::Accepted,
            },
            openings: Vec::new(),
        };
        Self {
            sequence: identifier.sequence().unwrap(),
            record,
            last: None,
        }
    }

    /// Writes `record` as its next step.
    pub(super) async fn write(&mut self, setup: &Setup, record: SessionRecord) {
        self.record = record;
        let step = self.record.step().unwrap();
        self.write_step(setup, step).await;
    }

    /// Writes its record again, with `change` applied.
    pub(super) async fn change(&mut self, setup: &Setup, change: impl FnOnce(&mut SessionRecord)) {
        let mut record = self.record.clone();
        change(&mut record);
        self.write(setup, record).await;
    }

    /// Writes the step that ends it.
    pub(super) async fn end(&mut self, setup: &Setup) {
        let step = NewStep {
            holding: StepHolding::State(session_end_body()),
            record_id: None,
            claim: None,
        };
        self.write_step(setup, step).await;
    }

    /// Writes `step` after its last step.
    async fn write_step(&mut self, setup: &Setup, step: NewStep) {
        let written = setup
            .steps()
            .write(&self.sequence, self.last.as_ref(), step)
            .await
            .unwrap()
            .unwrap();
        let WriteOutcome::Written(step) = written else {
            panic!("the step was taken");
        };
        self.last = Some(step);
    }
}

/// The groups `names`.
pub(super) fn groups(names: &[&str]) -> Groups {
    let list = names.iter().map(|name| Node::Text((*name).to_owned()));
    Groups::from_claim(Some(&Node::List(list.collect())))
}

/// Where the messages of a stream of the tests go: a channel, until it is closed.
pub(super) struct ChannelSink {
    /// The channel.
    sender: UnboundedSender<Vec<u8>>,
    /// Whether it takes the mode of the server too (REL-6.4), which every stream says first and
    /// only the tests of `read_only.rs` are about.
    hears_mode: bool,
}

impl StreamSink for ChannelSink {
    fn send(&self, message: Vec<u8>) -> SinkFuture<'_> {
        let is_mode = message
            .windows(MODE_LINE.len())
            .any(|window| window == MODE_LINE);
        let is_left_out = is_mode && !self.hears_mode;
        let delivery = if is_left_out || self.sender.send(message).is_ok() {
            Delivery::Queued
        } else {
            Delivery::Closed
        };
        Box::pin(std::future::ready(delivery))
    }
}

/// The line of a message that says the mode of the server.
const MODE_LINE: &[u8] = b"\nevent: read_only_changed\n";

/// A sink and the receiver of what it is sent, the mode of the server left out.
pub(super) fn sink() -> (Box<dyn StreamSink>, UnboundedReceiver<Vec<u8>>) {
    sink_of(false)
}

/// A sink and the receiver of what it is sent, the mode of the server when `hears_mode`.
pub(super) fn sink_of(hears_mode: bool) -> (Box<dyn StreamSink>, UnboundedReceiver<Vec<u8>>) {
    let (sender, receiver) = unbounded_channel();
    (Box::new(ChannelSink { sender, hears_mode }), receiver)
}

/// The next message of `receiver`; `None` once the stream ended.
pub(super) async fn next(receiver: &mut UnboundedReceiver<Vec<u8>>) -> Option<Vec<u8>> {
    receiver.recv().await
}

/// Lets the streams run until none can go on, then whether `receiver` holds no message.
pub(super) async fn is_quiet(receiver: &mut UnboundedReceiver<Vec<u8>>) -> bool {
    for _ in 0..50 {
        tokio::task::yield_now().await;
    }
    receiver.try_recv().is_err()
}

/// Lets the streams run until none can go on.
pub(super) async fn settle() {
    for _ in 0..50 {
        tokio::task::yield_now().await;
    }
}

/// The `ceyx.event` of `message`, one message of Server-Sent Events, checked against its schema,
/// and its `id` and `event` lines.
pub(super) fn event_of(message: &[u8]) -> (EventDocument, String, String) {
    let text = std::str::from_utf8(message).unwrap();
    let body = text.strip_suffix("\n\n").unwrap();
    let lines: Vec<&str> = body.split('\n').collect();
    assert_eq!(lines.len(), 3, "{text}");
    let id = lines[0].strip_prefix("id: ").unwrap().to_owned();
    let event = lines[1].strip_prefix("event: ").unwrap().to_owned();
    let data = lines[2].strip_prefix("data: ").unwrap();
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(2_048).unwrap(),
        depth: MaxDepth::new(8).unwrap(),
    };
    let versions = [ContractVersion::parse("1.0.0").unwrap()];
    let read = read_document(
        data.as_bytes(),
        ContractName::Event,
        &versions,
        limits,
        &|_| true,
    )
    .unwrap();
    (read_event(&read).unwrap(), id, event)
}

/// The name of the event of `message`.
pub(super) fn name_of(message: &[u8]) -> String {
    event_of(message).2
}
