//! What the first server ends, while its feed cannot be written and after it was closed, is
//! refused by the second within the time of STO-5.10, and no server starts again (STO-5.9,
//! STO-5.10).

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use ceyx_clock_and_randomness::{ManualClock, WallTime};
use ceyx_contracts::error::{Failure, RetryAfterErrorCode, RetryAfterSeconds};
use ceyx_contracts::generated::{Identity, SessionsSessionKind, StepBody, Uuid};
use ceyx_crypto::SystemRandomness;
use ceyx_index::follow::Follower;
use ceyx_index::session::{
    SESSION_BODY_VERSION, SESSION_CONTRACT, SealedView, SessionEntry, SessionIndex, SessionPerson,
};
use ceyx_sign_in::session::{ConfiguredIssuers, SessionLimits, Sessions};
use ceyx_storage::feed::{FeedRecord, FeedWriter, Layout, Version};
use ceyx_storage::sequence::{NewStep, SequenceName, StepHolding, WriteOutcome};
use ceyx_storage::session::{HeldSessions, SealedSteps, SessionIdentifier, SessionKeys};
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

/// The key of `keys.sessions`: the bytes 0x20 to 0x3f.
const SESSION_KEY: &[u8] = b"202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f";

/// The feed identity of the second server.
const SECOND: &str = "01938f2a-0000-7000-8000-0000000000bb";

/// The issuer of the people, the only one configured.
const ISSUER: &str = "https://issuer.example";

/// How long after its end a session may still be honored (STO-5.10).
const FAIL_CLOSED: Duration = Duration::from_secs(10);

/// The time between two rounds of a server (STO-5.3).
const ROUND: Duration = Duration::from_secs(2);

/// The objects both servers share.
#[derive(Default)]
struct Objects(Mutex<BTreeMap<String, Vec<u8>>>);

/// The store as one server reaches it: its creates under `feeds/` fail while it is `cut`.
struct Reached<'a> {
    /// The objects.
    objects: &'a Objects,
    /// Whether the feeds cannot be written.
    cut: AtomicBool,
}

impl ObjectStore for Reached<'_> {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            if self.cut.load(Ordering::SeqCst) && name.as_str().starts_with("feeds/") {
                let wait = RetryAfterSeconds::new(5).unwrap();
                return Err(Failure::retry_after(
                    RetryAfterErrorCode::STO_UNAVAILABLE,
                    wait,
                ));
            }
            let mut objects = self.objects.0.lock().unwrap();
            if objects.contains_key(name.as_str()) {
                return Ok(CreateOutcome::Exists);
            }
            objects.insert(name.as_str().to_owned(), body);
            Ok(CreateOutcome::Created)
        })
    }

    fn read<'a>(&'a self, name: &'a ObjectName, _: u64) -> StoreFuture<'a, ReadOutcome> {
        let found = self.objects.0.lock().unwrap().get(name.as_str()).cloned();
        Box::pin(async move { Ok(found.map_or(ReadOutcome::Absent, ReadOutcome::Found)) })
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        let names = self.objects.0.lock().unwrap();
        let listed = names
            .keys()
            .filter(|name| name.starts_with(prefix))
            .map(|name| ObjectName::new(name).unwrap())
            .collect();
        Box::pin(async move { Ok(listed) })
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        self.objects.0.lock().unwrap().remove(name.as_str());
        Box::pin(async { Ok(()) })
    }
}

/// The sign of life of the first server (STO-7.5).
fn sign_of_life() -> FeedRecord {
    FeedRecord::Alive {
        version: Version::parse("0.4.0").unwrap(),
        layouts: vec![Layout::new(1).unwrap()],
        contracts: Vec::new(),
        configuration: Identity::parse(&format!("sha256:{}", "7".repeat(64))).unwrap(),
    }
}

/// Creates the live session `number` with `steps`, announced and done in `feed`.
async fn create(steps: &SealedSteps<'_>, feed: &mut FeedWriter<'_>, number: u8) -> SequenceName {
    let entry = SessionEntry {
        person: SessionPerson::new(ISSUER.to_owned(), "ada".to_owned()),
        sid: None,
        kind: SessionsSessionKind::Person,
        started: steps.clock.wall_time(),
    };
    let sequence = SessionIdentifier::from_bytes([number; 32])
        .sequence()
        .unwrap();
    let mut fields = vec![
        (
            "contract".to_owned(),
            ceyx_contracts::document::Node::Text(SESSION_CONTRACT.to_owned()),
        ),
        (
            "contract_version".to_owned(),
            ceyx_contracts::document::Node::Text(SESSION_BODY_VERSION.to_owned()),
        ),
    ];
    fields.extend(entry.fields().unwrap());
    let step = NewStep {
        holding: StepHolding::State(StepBody {
            contract: SESSION_CONTRACT.to_owned(),
            contract_version: SESSION_BODY_VERSION.to_owned(),
            as_read: ceyx_contracts::document::Node::Object(fields),
        }),
        record_id: None,
        claim: None,
    };
    let written = steps.write(&sequence, None, step).await.unwrap();
    let Ok(WriteOutcome::Written(first)) = written else {
        panic!("the first step of the session was not written");
    };
    let done = FeedRecord::Done {
        sequence: sequence.clone(),
        number: first.number(),
        outcome: ceyx_storage::feed::Outcome::Done,
    };
    assert_eq!(feed.write(vec![done]).await.failure, None);
    sequence
}

/// The second server: what it follows and its index of sessions.
struct Second<'a> {
    /// Its follower of the feeds.
    follower: Follower<'a>,
    /// Its index of sessions.
    index: SessionIndex,
    /// Its sealed steps.
    steps: SealedSteps<'a>,
}

impl Second<'_> {
    /// One round (STO-5.3), and whether the index then honors the session of `sequence`.
    async fn honors(&mut self, sequence: &SequenceName) -> bool {
        self.follower.round(&self.index).await.unwrap();
        self.index.read_named(&self.steps).await.unwrap();
        self.index.entry(sequence).unwrap().is_some()
    }
}

/// The first server: its feed, and what ends its sessions.
struct First<'a> {
    /// The store as it reaches it.
    store: &'a Reached<'a>,
    /// Its sessions.
    sessions: Sessions<'a>,
    /// Its feed.
    feed: FeedWriter<'a>,
    /// The sessions it holds.
    memory: HeldSessions,
}

impl First<'_> {
    /// What a round writes: its sign of life, when it is due (STO-7.5).
    async fn round(&mut self) {
        if self.feed.sign_of_life_due() {
            let _ = self.feed.write(vec![sign_of_life()]).await;
        }
    }

    /// Creates the live session `number`.
    async fn create(&mut self, number: u8) -> SequenceName {
        create(&self.sessions.steps, &mut self.feed, number).await
    }

    /// Ends the session of `sequence`.
    async fn end(&mut self, sequence: &SequenceName) {
        let ended = self
            .sessions
            .end_named(&mut self.feed, &mut self.memory, sequence)
            .await;
        assert!(ended.unwrap());
    }

    /// Lets its feed be written, or not.
    fn cut(&self, cut: bool) {
        self.store.cut.store(cut, Ordering::SeqCst);
    }
}

/// `objects` as a server reaches them, its feed not cut.
const fn reached(objects: &Objects) -> Reached<'_> {
    Reached {
        objects,
        cut: AtomicBool::new(false),
    }
}

/// The sealed steps of the server `server` on `store`.
fn sealed<'a>(
    store: &'a dyn ObjectStore,
    (keys, clock): (&'a SessionKeys, &'a ManualClock),
    server: Uuid,
) -> SealedSteps<'a> {
    SealedSteps {
        store,
        keys,
        clock,
        randomness: &SystemRandomness,
        server,
    }
}

/// The first server on `store`, its feed started and its first sign of life written.
async fn start<'a>(
    store: &'a Reached<'a>,
    (index, issuers): (&'a SessionIndex, &'a ConfiguredIssuers),
    (keys, clock): (&'a SessionKeys, &'a ManualClock),
) -> First<'a> {
    let version = Version::parse("0.4.0").unwrap();
    let feed = FeedWriter::start(store, clock, &SystemRandomness, version)
        .await
        .unwrap();
    let mut first = First {
        store,
        sessions: Sessions {
            steps: sealed(store, (keys, clock), feed.identity().clone()),
            index,
            issuers,
            limits: SessionLimits {
                idle: Duration::from_hours(2),
                longest: Duration::from_hours(12),
                screen_longest: None,
            },
        },
        feed,
        memory: HeldSessions::new(),
    };
    first.round().await;
    first
}

#[tokio::test]
async fn sto_5_9_sto_5_10_sessions_ended_by_a_server_whose_feed_was_closed_are_refused_by_the_other()
 {
    let objects = Objects::default();
    let (first_store, second_store) = (reached(&objects), reached(&objects));
    let clock = ManualClock::new(WallTime::from_unix_nanoseconds(1_796_893_200_000_000_000));
    let keys = SessionKeys::from_configured(&[SESSION_KEY]).unwrap();
    let index = SessionIndex::new();
    let issuers = ConfiguredIssuers::new([ISSUER.to_owned()]);
    let mut first = start(&first_store, (&index, &issuers), (&keys, &clock)).await;
    let old = first.feed.identity().clone();
    let (ended_while_cut, ended_after) = (first.create(1).await, first.create(2).await);
    let own = Uuid::parse(SECOND).unwrap();
    let view = SealedView::new(&second_store, &keys, &SystemRandomness);
    let mut second = Second {
        follower: Follower::new(&view, &clock, &SystemRandomness, own.clone()),
        index: SessionIndex::new(),
        steps: sealed(&second_store, (&keys, &clock), own),
    };
    assert!(second.honors(&ended_while_cut).await);
    assert!(second.honors(&ended_after).await);

    first.cut(true);
    first.end(&ended_while_cut).await;
    for _ in 0..50 {
        clock.advance(ROUND);
        first.round().await;
        second.honors(&ended_after).await;
    }
    assert!(second.follower.alive().is_empty());
    first.cut(false);
    first.end(&ended_after).await;

    let mut passed = Duration::ZERO;
    while second.honors(&ended_while_cut).await || second.honors(&ended_after).await {
        clock.advance(ROUND);
        passed += ROUND;
        assert!(passed <= FAIL_CLOSED, "still honored after {passed:?}");
        first.round().await;
    }
    assert_ne!(*first.feed.identity(), old);
}
