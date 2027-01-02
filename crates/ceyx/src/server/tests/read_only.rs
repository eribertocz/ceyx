//! A running server whose store, or whose clock, stops being what Ceyx needs (ADM-6.6, ADM-6.7,
//! STO-4.2, STO-4.5, STO-11.3): within the hour it is read-only, answers its reads and writes
//! nothing but the proof; a minute after the store works again, it writes.

use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ceyx_accipiter_client::Accipiter;
use ceyx_clock_and_randomness::ManualClock;
use ceyx_contracts::error::{Failure, RetryAfterErrorCode, RetryAfterSeconds};
use ceyx_contracts::generated::HealthStorageState;
use ceyx_http_server::{CURRENT_VERSION, Handler};
use ceyx_sign_in::attempt::SecretText;
use ceyx_sign_in::session::SessionRecord;
use ceyx_storage::feed::{FeedWriter, Version};
use ceyx_storage::sequence::SequenceName;
use ceyx_storage::session::{HeldSessions, SealedRead, TokenGeneration};
use ceyx_storage::store::{
    CreateOutcome, ObjectName, ObjectStore, ProofFuture, ReadOutcome, StoreFuture, StoreProof,
    StoreProved, prove_store,
};
use ceyx_web_door::admin::HealthPorts;
use ceyx_web_door::health::Readiness;

use super::accipiter::silent;
use super::door::get;
use super::library::{ADMINISTRATORS, Running, asking, block_on, new_folder, post, server_with};
use super::{ProvedStore, folder};
use crate::server::door::ServerReadiness;
use crate::server::handlers::ServerPorts;
use crate::server::proving::keep_proving;
use crate::server::renewing::keep_renewing;
use crate::server::rounds::follow_feeds;
use crate::server::shared::Shared;
use crate::server::turns::{take_turns, turns_once};

/// The prefix of the objects of a proof (STO-4.15).
const PROOF: &str = "proof/";

/// The prefix of the steps of sessions (STO-2.3).
const SESSIONS: &str = "sessions/";

/// The store of a test, whose faults the test turns on, and its clock's distance.
pub(in crate::server) struct Faulty {
    /// The store behind it.
    inner: Arc<dyn ObjectStore>,
    /// The clock of the server.
    clock: Arc<ManualClock>,
    /// Whether a second create is answered as the first (against STO-4.1).
    pub(super) creates_twice: AtomicBool,
    /// Whether nothing answers clearly (STO-4.12).
    unreachable: AtomicBool,
    /// Whether the steps of sessions are refused, as by a mode that began after a renewal was
    /// claimed.
    pub(in crate::server) refuses_sessions: AtomicBool,
    /// The prefix of the names whose creates wait, if any do.
    waits: Mutex<Option<&'static str>>,
    /// How many of them came, and how many may go on all the same.
    waiting: (AtomicUsize, AtomicUsize),
    /// How many seconds the clock of the server is from the store's.
    seconds_apart: AtomicU64,
    /// The names created or deleted, in order.
    written: Mutex<Vec<String>>,
    /// How many proofs started, and how many ended.
    proofs: (AtomicUsize, AtomicUsize),
}

impl Faulty {
    /// The names written since the last call: those of proofs, and the others.
    fn take_written(&self) -> (Vec<String>, Vec<String>) {
        let written = std::mem::take(&mut *self.written.lock().unwrap());
        written
            .into_iter()
            .partition(|name| name.starts_with(PROOF))
    }

    /// Makes the creates under `prefix` wait from now on, or none.
    pub(in crate::server) fn hold(&self, prefix: Option<&'static str>) {
        *self.waits.lock().unwrap() = prefix;
    }

    /// Lets one create that waits, or the next one, go on.
    pub(in crate::server) fn let_one_go(&self) {
        self.waiting.1.fetch_add(1, Ordering::SeqCst);
    }

    /// Waits until `count` creates came while they had to wait.
    pub(in crate::server) async fn holds(&self, count: usize) {
        while self.waiting.0.load(Ordering::SeqCst) < count {
            tokio::task::yield_now().await;
        }
    }

    /// Waits while the creates of `name` do.
    async fn wait(&self, name: &str) {
        let waits = || {
            self.waits
                .lock()
                .unwrap()
                .is_some_and(|prefix| name.starts_with(prefix))
        };
        if !waits() {
            return;
        }
        let (came, may_go) = &self.waiting;
        came.fetch_add(1, Ordering::SeqCst);
        let goes = || {
            let one_less = |left: usize| left.checked_sub(1);
            may_go
                .fetch_update(Ordering::SeqCst, Ordering::SeqCst, one_less)
                .is_ok()
        };
        while waits() && !goes() {
            tokio::task::yield_now().await;
        }
    }

    /// `CYX_STO_UNAVAILABLE` while nothing answers.
    fn answers(&self) -> Result<(), Failure> {
        if self.unreachable.load(Ordering::SeqCst) {
            Err(Failure::retry_after(
                RetryAfterErrorCode::STO_UNAVAILABLE,
                RetryAfterSeconds::new(5).unwrap(),
            ))
        } else {
            Ok(())
        }
    }
}

impl ObjectStore for Faulty {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            self.wait(name.as_str()).await;
            self.written.lock().unwrap().push(name.as_str().to_owned());
            if self.answers().is_err() {
                return Ok(CreateOutcome::Unclear);
            }
            if self.refuses_sessions.load(Ordering::SeqCst) && name.as_str().starts_with(SESSIONS) {
                return Err(Failure::retry_after(
                    RetryAfterErrorCode::STO_READ_ONLY,
                    RetryAfterSeconds::new(60).unwrap(),
                ));
            }
            let outcome = self.inner.create(name, body).await?;
            Ok(if self.creates_twice.load(Ordering::SeqCst) {
                CreateOutcome::Created
            } else {
                outcome
            })
        })
    }

    fn read<'a>(
        &'a self,
        name: &'a ObjectName,
        maximum_bytes: u64,
    ) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async move {
            self.answers()?;
            self.inner.read(name, maximum_bytes).await
        })
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        self.inner.list(prefix)
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        self.written.lock().unwrap().push(name.as_str().to_owned());
        self.inner.delete(name)
    }
}

/// The proof of a [`Faulty`] store: that of every store, then its clock, as object storage's.
struct FaultyProof(Arc<Faulty>);

impl FaultyProof {
    /// The proof.
    async fn run(&self) -> StoreProved {
        let store = &*self.0;
        let randomness = ceyx_crypto::SystemRandomness;
        if let Err(failure) = prove_store(store, &*store.clock, &randomness).await {
            return StoreProved::undecided_clock(Err(failure));
        }
        let apart = store.seconds_apart.load(Ordering::SeqCst);
        let skew = Failure::retry_after(
            RetryAfterErrorCode::STO_CLOCK_SKEW,
            RetryAfterSeconds::new(60).unwrap(),
        );
        StoreProved {
            outcome: if apart > 5 { Err(skew) } else { Ok(()) },
            clock_offset: Some(Duration::from_secs(apart)),
        }
    }
}

impl StoreProof for FaultyProof {
    fn prove(&self) -> ProofFuture<'_> {
        Box::pin(async move {
            let (started, ended) = &self.0.proofs;
            started.fetch_add(1, Ordering::SeqCst);
            let proved = self.run().await;
            ended.fetch_add(1, Ordering::SeqCst);
            proved
        })
    }
}

/// A server on a [`Faulty`] store in `folder`, signed in, and that store.
pub(in crate::server) fn faulty_server(
    folder: &Path,
    tables: &str,
) -> (Running, String, Arc<Faulty>) {
    faulty_server_with(folder, tables, silent())
}

/// The server of [`faulty_server`] with an Accipiter too.
pub(in crate::server) fn faulty_server_with(
    folder: &Path,
    tables: &str,
    accipiter: Arc<dyn Accipiter>,
) -> (Running, String, Arc<Faulty>) {
    let mut kept = None;
    let faulty = |(inner, _): ProvedStore, clock: &Arc<ManualClock>| -> ProvedStore {
        let store = Arc::new(Faulty {
            inner,
            clock: Arc::clone(clock),
            creates_twice: AtomicBool::new(false),
            unreachable: AtomicBool::new(false),
            refuses_sessions: AtomicBool::new(false),
            waits: Mutex::new(None),
            waiting: Default::default(),
            seconds_apart: AtomicU64::new(0),
            written: Mutex::new(Vec::new()),
            proofs: Default::default(),
        });
        kept = Some(Arc::clone(&store));
        let proof = Arc::new(FaultyProof(Arc::clone(&store)));
        (store, proof)
    };
    let (server, cookie) = server_with(folder, tables, true, (accipiter, faulty));
    (server, cookie, kept.unwrap())
}

/// Lets the tasks of the server run until `done`, without moving its clock.
async fn until(what: &str, done: impl Fn() -> bool) {
    for _ in 0..20_000 {
        if done() {
            return;
        }
        tokio::task::yield_now().await;
        std::thread::sleep(Duration::from_micros(200));
    }
    panic!("the server did not get there: {what}");
}

/// Waits for the proof that runs, if one does: the next one is then due by the clock alone.
async fn no_proof_runs(store: &Faulty) {
    let (started, ended) = &store.proofs;
    until("the end of a proof", || {
        started.load(Ordering::SeqCst) == ended.load(Ordering::SeqCst)
    })
    .await;
}

/// Moves the clock by `wait` and lets the proof due then end.
async fn next_proof(server: &Running, store: &Faulty, wait: Duration) {
    no_proof_runs(store).await;
    store.take_written();
    let ended = &store.proofs.1;
    let before = ended.load(Ordering::SeqCst);
    server.clock.advance(wait);
    until("a proof", || ended.load(Ordering::SeqCst) > before).await;
}

/// Moves the clock of `server` by `wait`, checks that the proof due then makes it `read_only`
/// or not, and lets a round pass.
pub(super) async fn proved_after(
    server: &Running,
    store: &Faulty,
    wait: Duration,
    read_only: bool,
) {
    next_proof(server, store, wait).await;
    assert_eq!(server.shared.proving.is_read_only(), read_only);
    server.round().await;
    no_proof_runs(store).await;
}

/// Starts the work `server` does on its own, its index loaded.
pub(super) async fn work(server: &Running) {
    tokio::spawn(follow_feeds(server.shared, false));
    tokio::spawn(keep_proving(server.shared));
    server.round().await;
    turns_once(server.shared).await;
    server.round().await;
    tokio::spawn(take_turns(server.shared));
    server.shared.refresh_issuer(0).await.unwrap();
    server.shared.viewing.note_reached();
}

/// The answer of `server` to the creation of the folder `name`.
async fn save(server: &Running, cookie: &str, name: &str) -> String {
    format!("{:?}", server.door.handle(new_folder(cookie, name)).await)
}

/// Checks that `server` is read-only: its reads answered, every write refused, nothing written.
async fn check_read_only(server: &Running, store: &Faulty, cookie: &str) {
    store.take_written();
    assert!(ServerReadiness(server.shared).is_ready(), "still ready");
    let listed = server.json(get("/api/v1/folders", &asking(cookie))).await;
    assert!(listed.contains("\"name\":\"Sales\""), "{listed}");
    let search = "{\"contract\":\"ceyx.library_request\",\"contract_version\":\"1.0.0\",\
                  \"request\":\"search\",\"text\":\"Sales\"}";
    let found = format!(
        "{:?}",
        server
            .door
            .handle(post("/api/v1/search", cookie, search))
            .await
    );
    assert!(found.contains("outcome: Ok(Ok)"), "{found}");
    let refused = save(server, cookie, "Finance").await;
    assert!(refused.contains("STO_READ_ONLY"), "{refused}");
    let signin = format!("{:?}", server.door.handle(get("/signin", &[])).await);
    assert!(!signin.contains("Set(SignInAttempt"), "{signin}");
    turns_once(server.shared).await;
    // A server that registered and never gave a sign of life: only a write closes its feed.
    FeedWriter::start(
        &*store.inner,
        &*store.clock,
        &ceyx_crypto::SystemRandomness,
        Version::from(CURRENT_VERSION),
    )
    .await
    .unwrap();
    server.round().await;
    server.clock.advance(Duration::from_secs(95));
    server.round().await;
    server.round().await;
    let (_, others) = store.take_written();
    assert_eq!(others, Vec::<String>::new());
    assert!(ServerReadiness(server.shared).is_ready(), "still ready");
    no_proof_runs(store).await;
}

/// The criterion of a store or a clock that fails while the server runs, broken by `fail` and
/// mended by `mend`; Health then shows `seconds` between the clocks.
fn fails_then_recovers(name: &str, fail: fn(&Faulty), mend: fn(&Faulty), seconds: i64) {
    let (server, cookie, store) = faulty_server(&folder(name), ADMINISTRATORS);
    block_on(async {
        work(&server).await;
        let created = save(&server, &cookie, "Sales").await;
        assert!(created.contains("body: Json("), "{created}");
        let ports = ServerPorts(server.shared);
        let before = ports.observed().await.unwrap();
        fail(&store);
        assert!(!server.shared.proving.is_read_only());
        proved_after(&server, &store, Duration::from_hours(1), true).await;
        check_read_only(&server, &store, &cookie).await;
        let during = ports.observed().await.unwrap();
        assert!(during.read_only);
        assert_eq!(during.storage.0, HealthStorageState::ReadOnly);
        assert_eq!(during.storage.1, before.storage.1, "no proof passed");
        assert_eq!(during.storage.2, seconds);
        mend(&store);
        proved_after(&server, &store, Duration::from_mins(1), false).await;
        let after = ports.observed().await.unwrap();
        assert!(!after.read_only, "a minute later");
        assert_eq!(after.storage.0, HealthStorageState::Writable);
        assert_ne!(after.storage.1, before.storage.1);
        assert_eq!(after.storage.2, 0);
        let created = save(&server, &cookie, "Finance").await;
        assert!(created.contains("body: Json("), "{created}");
        server.shared.begin_stopping();
    });
}

#[test]
fn adm_6_6_sto_4_2_sto_11_3_test_case_19_a_store_that_fails_the_hourly_proof_is_read_only() {
    fails_then_recovers(
        "read-only-store",
        |store| store.creates_twice.store(true, Ordering::SeqCst),
        |store| store.creates_twice.store(false, Ordering::SeqCst),
        0,
    );
}

#[test]
fn adm_6_6_sto_4_5_con_67_5_a_clock_that_drifts_more_than_5_seconds_is_read_only() {
    fails_then_recovers(
        "read-only-clock",
        |store| store.seconds_apart.store(6, Ordering::SeqCst),
        |store| store.seconds_apart.store(0, Ordering::SeqCst),
        6,
    );
}

#[test]
fn adm_6_7_sto_11_3_test_case_15_a_store_out_of_reach_is_not_read_only() {
    let (server, cookie, store) = faulty_server(&folder("read-only-never"), ADMINISTRATORS);
    block_on(async {
        work(&server).await;
        store.unreachable.store(true, Ordering::SeqCst);
        next_proof(&server, &store, Duration::from_hours(1)).await;
        assert!(!server.shared.proving.is_read_only());
        assert!(!ServerReadiness(server.shared).is_ready(), "it fell behind");
        let refused = save(&server, &cookie, "Finance").await;
        assert!(refused.contains("STO_UNAVAILABLE"), "{refused}");
        let observed = ServerPorts(server.shared).observed().await.unwrap();
        assert_eq!(observed.storage.0, HealthStorageState::Unreachable);
        store.unreachable.store(false, Ordering::SeqCst);
        proved_after(&server, &store, Duration::from_mins(1), false).await;
        assert!(ServerReadiness(server.shared).is_ready());
        server.shared.begin_stopping();
    });
}

#[test]
fn adm_6_6_sgn_4_8_sto_7_7_a_session_used_in_read_only_mode_outlives_its_idle_time() {
    let tables = format!("{ADMINISTRATORS}\n[session]\nidle = \"2h\"\n");
    let (server, cookie, store) = faulty_server(&folder("read-only-session"), &tables);
    let act = [("Cookie", cookie.as_str()), ("Ceyx-Request", "act")];
    block_on(async {
        work(&server).await;
        store.creates_twice.store(true, Ordering::SeqCst);
        proved_after(&server, &store, Duration::from_hours(1), true).await;
        for _ in 0..3 {
            let _ = server.json(get("/api/v1/capabilities", &act)).await;
            proved_after(&server, &store, Duration::from_mins(50), true).await;
        }
        let _ = server
            .json(get("/api/v1/capabilities", &asking(&cookie)))
            .await;
        store.creates_twice.store(false, Ordering::SeqCst);
        proved_after(&server, &store, Duration::from_mins(1), false).await;
        store.take_written();
        let _ = server.json(get("/api/v1/capabilities", &act)).await;
        let (_, written) = store.take_written();
        let sessions = written.iter().filter(|name| name.starts_with(SESSIONS));
        assert_eq!(sessions.count(), 1, "the first act writes: {written:?}");
        server.shared.begin_stopping();
    });
}

#[test]
fn sto_4_2_sto_4_16_adm_6_7_test_case_6b_a_proof_that_decided_nothing_is_made_after_a_minute() {
    let (server, _, store) = faulty_server(&folder("read-only-undecided"), ADMINISTRATORS);
    block_on(async {
        tokio::spawn(follow_feeds(server.shared, false));
        tokio::spawn(keep_proving(server.shared));
        server.round().await;
        for read_only in [false, true] {
            store.creates_twice.store(read_only, Ordering::SeqCst);
            if read_only {
                proved_after(&server, &store, Duration::from_mins(1), true).await;
            }
            store.unreachable.store(true, Ordering::SeqCst);
            for wait in [Duration::from_hours(1), Duration::from_mins(1)] {
                next_proof(&server, &store, wait).await;
                assert_eq!(server.shared.proving.is_read_only(), read_only);
            }
            store.unreachable.store(false, Ordering::SeqCst);
        }
        server.shared.begin_stopping();
    });
}

#[test]
fn sto_5_13_sto_4_2_the_proof_of_an_idle_server_costs_two_creates_an_hour() {
    let (server, _, store) = faulty_server(&folder("read-only-idle"), ADMINISTRATORS);
    block_on(async {
        tokio::spawn(follow_feeds(server.shared, false));
        tokio::spawn(keep_proving(server.shared));
        server.round().await;
        store.take_written();
        for _ in 0..150 {
            server.round().await;
        }
        let (proofs, others) = store.take_written();
        assert_eq!(proofs, Vec::<String>::new(), "no proof in 5 minutes");
        assert!(others.len() <= 15, "3 writes a minute: {others:?}");
        proved_after(&server, &store, Duration::from_mins(55), false).await;
        let (proofs, _) = store.take_written();
        assert_eq!(proofs.len(), 2, "one proof in the hour");
        server.shared.begin_stopping();
    });
}

/// The generation of the tokens the last step of the session `sequence` holds.
async fn stored_generation(server: &Running, sequence: &SequenceName) -> TokenGeneration {
    let steps = server.shared.sealed_steps();
    let SealedRead::Found(step) = steps.end(sequence, None).await.unwrap() else {
        panic!("the session has a step");
    };
    let record = SessionRecord::read(step.document().body.as_ref().unwrap()).unwrap();
    record.tokens.generation
}

/// Makes the session of the sign-in due for renewal, its issuer read: it holds a refresh token,
/// and an access token about to expire. Gives its sequence.
async fn due_session(shared: &Shared) -> SequenceName {
    let sequence = shared.index.of_sid("provider-session-1").unwrap().remove(0);
    let steps = shared.sealed_steps();
    let SealedRead::Found(last) = steps.end(&sequence, None).await.unwrap() else {
        panic!("the session has a step");
    };
    let mut record = SessionRecord::read(last.document().body.as_ref().unwrap()).unwrap();
    record.tokens.refresh_token = Some(SecretText::new("invented-refresh".to_owned()));
    record.tokens.access_expires = shared.clock.wall_time() + Duration::from_secs(30);
    let step = record.step().unwrap();
    steps
        .write(&sequence, Some(&last), step)
        .await
        .unwrap()
        .unwrap();
    *shared.memory.lock().await = HeldSessions::new();
    shared.refresh_issuer(0).await.unwrap();
    sequence
}

#[test]
fn adm_6_6_sgn_5_4_a_renewal_that_cannot_be_written_is_written_after_the_mode() {
    let (server, cookie, store) = faulty_server(&folder("read-only-renewal"), ADMINISTRATORS);
    let shared = server.shared;
    block_on(async {
        let sequence = due_session(shared).await;
        let _ = server
            .json(get("/api/v1/capabilities", &asking(&cookie)))
            .await;
        store.refuses_sessions.store(true, Ordering::SeqCst);
        store.take_written();
        tokio::spawn(keep_renewing(shared));
        let refused = || {
            let written = store.written.lock().unwrap();
            written
                .iter()
                .filter(|name| name.starts_with(SESSIONS))
                .count()
        };
        until("the renewal is refused", || refused() == 1).await;
        server.clock.advance(Duration::from_secs(1));
        until("it is tried again", || refused() == 2).await;
        assert_eq!(
            stored_generation(&server, &sequence).await,
            TokenGeneration::FIRST
        );
        let _ = server
            .json(get("/api/v1/capabilities", &asking(&cookie)))
            .await;
        store.refuses_sessions.store(false, Ordering::SeqCst);
        server.clock.advance(Duration::from_secs(1));
        until("it is written", || refused() == 3).await;
        let next = TokenGeneration::new(2).unwrap();
        while stored_generation(&server, &sequence).await != next {
            tokio::task::yield_now().await;
        }
        let (_, written) = store.take_written();
        let claims = written
            .iter()
            .filter(|name| name.starts_with("renewal_claims/"));
        assert_eq!(claims.count(), 1, "the provider is asked once: {written:?}");
        shared.begin_stopping();
    });
}
