//! `ceyx storage clean` (ADM-7.16), on stores built in a local folder.

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ceyx_clock_and_randomness::{ManualClock, WallTime};
use ceyx_configuration::{Registry, read, read_secrets};
use ceyx_contracts::document::{Identifier, SafeInteger};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    EntryStateContentName, EntryStateContract, EntryStateCreated, EntryStateDocument,
    EntryStateKind, EntryStatePerson, EntryStateTrash, Instant,
};
use ceyx_library::entry::{entry_body, entry_sequence};
use ceyx_storage::removal::{SequenceState, read_sequence};
use ceyx_storage::store::{
    CreateOutcome, LocalFolder, ObjectName, ObjectStore, ReadOutcome, StoreFuture,
};
use ceyx_storage::work::{CleaningPhase, Work, WorkStep, read_work};

use super::activity::{FIRST_DAY, Log};
use super::store_cases::{TestStore, block, content_object};
use super::version_0_4_0::{SIGNING_KEY, configuration_0_4_0, run_0_4_0};
use super::{Outcome, START_NANOSECONDS, randomness, store_folder};
use crate::ExitStatus;
use crate::clean::{CleanSettings, Stopped, turn};
use crate::lines::Step;

/// The command words.
const CLEAN: &[&str] = &["storage", "clean"];

/// The lines before the steps of the turn.
const OPENED: &str = "ok configuration\nok secrets\nok storage.folder\nok storage.layout\n";

/// The lines of a turn that passed.
const TURNED: &str = "ok clean.turn\nok clean.condemn\nok clean.delete\npassed\n";

/// The clock of a run `hours` after the time of the tests.
fn clock_after(hours: u64) -> Arc<ManualClock> {
    let clock = ManualClock::new(WallTime::from_unix_nanoseconds(START_NANOSECONDS));
    clock.advance(Duration::from_hours(hours));
    Arc::new(clock)
}

/// Runs `ceyx storage clean` on `configuration`, `hours` after the time of the tests.
fn clean(configuration: &Path, hours: u64) -> Outcome {
    run_0_4_0(CLEAN, configuration, clock_after(hours), &[])
}

/// The number of the last step of the cleaning work of `store`, and its phase.
fn last_turn(store: &dyn ObjectStore) -> Option<(u64, CleaningPhase)> {
    let held = block(read_work(store, Work::Cleaning)).unwrap();
    held.state().map(|(step, said)| match said {
        WorkStep::Cleaning { phase, .. } => (step.number().get(), *phase),
        _ => panic!("another work"),
    })
}

/// Writes a dashboard in the trash bin since long before the time of the tests, whose first
/// version is a content object; answers its `id` and the name of that object.
fn trashed_entry(store: &TestStore) -> (Identifier, String) {
    let content = store.content("a version");
    let id = Identifier::parse("d_old").unwrap();
    let at = |text| Instant::parse(text).unwrap();
    let person = EntryStatePerson {
        issuer: "https://id.example.test".to_owned(),
        subject: "ana".to_owned(),
    };
    let digits = content
        .digest()
        .iter()
        .fold(String::new(), |text, byte| text + &format!("{byte:02x}"));
    let state = EntryStateDocument {
        changed: at("2026-01-01T09:00:00.000Z"),
        contract: EntryStateContract::CeyxEntryState,
        contract_version: "1.0.0".to_owned(),
        created: EntryStateCreated {
            at: at("2026-01-01T09:00:00.000Z"),
            by: person.clone(),
        },
        description: None,
        draft: None,
        endorsed: None,
        first_version: EntryStateContentName {
            generation: SafeInteger::new(0).unwrap(),
            sha256: digits,
        },
        folder: Identifier::parse("f_sales").unwrap(),
        id: id.clone(),
        kind: EntryStateKind::Dashboard,
        name: "Sales".to_owned(),
        published: None,
        search: None,
        tags: None,
        trash: Some(EntryStateTrash {
            by: person,
            from: Identifier::parse("f_sales").unwrap(),
            since: at("2026-01-01T09:00:00.000Z"),
            until: at("2026-01-31T09:00:00.000Z"),
            with: None,
        }),
        uses: None,
    };
    store.state(
        entry_sequence(&id).unwrap().as_str(),
        entry_body(&state).unwrap(),
    );
    (id, content_object(&content))
}

#[test]
fn adm_7_16_sto_9_10_test_case_24_the_first_run_condemns_and_the_one_24_hours_later_deletes() {
    let folder = store_folder("clean-twice");
    let configuration = configuration_0_4_0("clean-twice", &folder, "");
    let store = TestStore::open(&folder, 0);
    let (id, content) = trashed_entry(&store);
    let passes = |hours| {
        let outcome = clean(&configuration, hours);
        assert_eq!(outcome.output, format!("{OPENED}{TURNED}"), "{hours}");
        assert_eq!(outcome.status, ExitStatus::Passed);
    };
    passes(0);
    assert_eq!(last_turn(&store.folder), Some((1, CleaningPhase::Condemn)));
    assert!(store.names().contains(&content));
    let condemned = store.contents();
    passes(23);
    assert_eq!(store.contents(), condemned);
    passes(25);
    assert_eq!(last_turn(&store.folder), Some((2, CleaningPhase::Delete)));
    assert!(!store.names().contains(&content));
    let sequence = entry_sequence(&id).unwrap();
    assert!(matches!(
        block(read_sequence(&store.folder, &sequence)).unwrap(),
        SequenceState::Gone { .. }
    ));
    passes(26);
    assert_eq!(last_turn(&store.folder), Some((3, CleaningPhase::Condemn)));
}

#[test]
fn adm_7_16_sto_9_9_the_command_cleans_when_the_configuration_says_command() {
    let folder = store_folder("clean-by-command");
    let configuration = configuration_0_4_0("clean-by-command", &folder, "");
    let text = std::fs::read_to_string(&configuration).unwrap();
    let by_command = text.replace("[storage]\n", "[storage]\ncleaning = \"command\"\n");
    std::fs::write(&configuration, by_command).unwrap();
    assert_eq!(clean(&configuration, 0).output, format!("{OPENED}{TURNED}"));
    let store = TestStore::open(&folder, 0);
    assert_eq!(last_turn(&store.folder), Some((1, CleaningPhase::Condemn)));
}

#[test]
fn adm_7_16_con_15_7_test_case_15_the_records_of_a_day_removed_are_recorded_by_the_operator() {
    let log = Log::of_days("clean-activity", 1, SIGNING_KEY);
    let clean = |days: u64| {
        let clock = ManualClock::new(WallTime::from_unix_nanoseconds(FIRST_DAY));
        clock.advance(Duration::from_hours(24 * days));
        run_0_4_0(CLEAN, &log.configuration, Arc::new(clock), &[]).output
    };
    let passed = format!("{OPENED}{TURNED}");
    assert_eq!(clean(410), passed);
    assert_eq!(clean(412), passed);
    let names = block(log.store.list("activity/2026-12-01/")).unwrap();
    assert_eq!(names, []);
    let written: Vec<String> = block(log.store.list("activity/"))
        .unwrap()
        .iter()
        .filter(|name| !name.as_str().starts_with("activity/digests/"))
        .map(|name| std::fs::read_to_string(log.folder.join(name.as_str())).unwrap())
        .collect();
    let recorded: Vec<&String> = written
        .iter()
        .filter(|step| step.contains("\"act\":\"records_removed\""))
        .collect();
    assert_eq!(recorded.len(), 1, "{written:?}");
    assert!(
        recorded[0].contains("\"actor\":{\"command\":\"storage clean\",\"kind\":\"operator\"}")
    );
    assert!(recorded[0].contains("\"door\":\"command\""));
    assert!(recorded[0].contains("\"count\":5"));
}

/// A store in which another writer creates each step of the cleaning work first, or whose
/// operations on the objects under a prefix fail.
struct Contended<'a> {
    /// The store.
    store: &'a LocalFolder,
    /// The start of the names that fail; without it, the steps of the work are taken.
    fails: Option<&'a str>,
    /// The step the other writer wrote.
    taken: Mutex<Option<Vec<u8>>>,
}

impl Contended<'_> {
    /// Whether an operation on `name` fails.
    fn fails_on(&self, name: &ObjectName) -> bool {
        self.fails
            .is_some_and(|prefix| name.as_str().starts_with(prefix))
    }
}

impl ObjectStore for Contended<'_> {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        if self.fails_on(name) {
            return Box::pin(std::future::ready(Err(Failure::internal())));
        }
        if self.fails.is_none() && name.as_str().starts_with("work/cleaning/") {
            *self.taken.lock().unwrap() = Some(body.clone());
            return Box::pin(async move {
                self.store.create(name, other_step(&body)).await?;
                Ok(CreateOutcome::Exists)
            });
        }
        self.store.create(name, body)
    }

    fn read<'a>(&'a self, name: &'a ObjectName, most: u64) -> StoreFuture<'a, ReadOutcome> {
        self.store.read(name, most)
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        self.store.list(prefix)
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        if self.fails_on(name) {
            return Box::pin(std::future::ready(Err(Failure::internal())));
        }
        self.store.delete(name)
    }
}

/// The step `body` as another writer wrote it: with its own `write_id`, its checksum again.
fn other_step(body: &[u8]) -> Vec<u8> {
    use ceyx_contracts::document::DocumentIdentity;
    use ceyx_crypto::sha256;

    let text = String::from_utf8(body.to_vec()).unwrap();
    let own = text.split("\"write_id\":\"").nth(1).unwrap()[..36].to_owned();
    let other = text.replace(&own, "01938f2a-0000-7000-8000-000000000009");
    let start = other.find("\"checksum\":\"").unwrap();
    let end = start + other[start..].find("\",").unwrap() + 2;
    let without = format!("{}{}", &other[..start], &other[end..]);
    let checksum = DocumentIdentity::of(without.as_bytes(), &sha256);
    format!(
        "{}\"checksum\":\"{}\",{}",
        &other[..start],
        checksum.as_str(),
        &other[end..]
    )
    .into_bytes()
}

/// One turn on `store`, `hours` after the time of the tests, with the settings of 0.3.0.
fn turned(name: &str, store: &dyn ObjectStore, hours: u64) -> Result<(), Stopped> {
    let configuration = configuration_0_4_0(name, &std::env::temp_dir(), "");
    let text = std::fs::read_to_string(configuration).unwrap();
    let read_configuration = read(&text, &Registry::installation_0_4_0()).unwrap();
    let mut source = super::serve::secrets();
    source
        .variables
        .insert("SIGNING_KEY".to_owned(), SIGNING_KEY.to_owned());
    let secrets = read_secrets(&read_configuration, &source).unwrap();
    let settings = CleanSettings::read(&read_configuration, &secrets).unwrap();
    let clock = clock_after(hours);
    block(turn(store, &*clock, &*randomness(), &settings))
}

#[test]
fn adm_7_16_test_case_25_a_turn_another_server_takes_first_is_a_conflict() {
    let folder = store_folder("clean-conflict");
    let store = TestStore::open(&folder, 0);
    let contended = Contended {
        store: &store.folder,
        fails: None,
        taken: Mutex::new(None),
    };
    let stopped = turned("clean-conflict-turn", &contended, 0).unwrap_err();
    assert!(contended.taken.lock().unwrap().is_some());
    assert_eq!(
        stopped,
        Stopped {
            step: Step::CleanTurn,
            failure: Failure::new(ErrorCode::STO_CONFLICT),
            object: None,
        }
    );
    let mut output = Vec::new();
    crate::clean::print_turn(Err(stopped), &mut crate::lines::Lines::new(&mut output)).unwrap();
    assert_eq!(
        String::from_utf8(output).unwrap(),
        "FAIL clean.turn CYX_STO_CONFLICT\nskip clean.condemn\nskip clean.delete\n"
    );
}

#[test]
fn adm_7_16_a_phase_that_fails_names_the_object() {
    let folder = store_folder("clean-fails");
    let store = TestStore::open(&folder, 0);
    let (_, content) = trashed_entry(&store);
    let failing = |prefix| Contended {
        store: &store.folder,
        fails: Some(prefix),
        taken: Mutex::new(None),
    };
    let stopped = |result: Result<(), Stopped>| {
        let stopped = result.unwrap_err();
        (
            stopped.step,
            stopped.object.map(|object| object.as_str().to_owned()),
        )
    };
    let (step, object) = stopped(turned("clean-fails-turn", &failing("work/cleaning/"), 0));
    assert_eq!(step, Step::CleanTurn);
    assert_eq!(
        object.unwrap(),
        super::store_cases::step_object("work/cleaning", 1)
    );
    let (step, object) = stopped(turned("clean-fails-condemn", &failing("content/"), 0));
    assert_eq!(step, Step::CleanCondemn);
    assert!(object.unwrap().starts_with("content/"));
    let (step, object) = stopped(turned("clean-fails-start", &failing("registry/"), 0));
    assert_eq!(step, Step::CleanTurn);
    assert!(object.unwrap().starts_with("registry/"));
    turned("clean-fails-condemned", &store.folder, 0).unwrap();
    let (step, object) = stopped(turned("clean-fails-delete", &failing("content/"), 25));
    assert_eq!((step, object), (Step::CleanDelete, Some(content)));
}

#[test]
fn adm_7_17_storage_check_reads_the_sequences_and_the_content_of_0_3_0() {
    let folder = store_folder("clean-check");
    let configuration = configuration_0_4_0("clean-check", &folder, "");
    let store = TestStore::open(&folder, 0);
    let (id, content) = trashed_entry(&store);
    let check = || {
        let outcome = run_0_4_0(&["storage", "check"], &configuration, clock_after(0), &[]);
        outcome.output
    };
    let opened = "ok configuration\nok secrets\nok storage.folder\nok storage.contents\n";
    assert_eq!(check(), format!("{opened}ok storage.sequences\npassed\n"));
    store.remove(&content);
    let sequence = entry_sequence(&id).unwrap();
    let step = super::store_cases::step_object(sequence.as_str(), 1);
    assert_eq!(
        check(),
        format!("{opened}FAIL storage.sequences CYX_STO_CORRUPT {step}\nfailed\n")
    );
}

#[test]
fn adm_7_16_nothing_is_cleaned_without_a_configuration_or_a_store_that_answers() {
    let outcome = clean(Path::new("not-read.toml"), 0);
    assert_eq!(
        outcome.status,
        ExitStatus::CouldNotRun,
        "{}",
        outcome.output
    );
    let folder = store_folder("clean-no-answer");
    let configuration = configuration_0_4_0("clean-no-answer", &folder, "");
    // A file where the store keeps a folder: what is under it cannot be listed.
    std::fs::write(folder.join("work"), "no folder").unwrap();
    let outcome = clean(&configuration, 0);
    assert_eq!(outcome.status, ExitStatus::Failed, "{}", outcome.output);
    assert!(
        outcome
            .output
            .contains("skip clean.condemn\nskip clean.delete\nfailed\n"),
        "{}",
        outcome.output
    );
}

/// The versions a cleaning turn takes as alive on `store`, `seconds` after the time of the tests.
fn alive_after(store: &TestStore, seconds: u64) -> Vec<String> {
    let clock = ManualClock::new(WallTime::from_unix_nanoseconds(START_NANOSECONDS));
    clock.advance(Duration::from_secs(seconds));
    block(crate::clean::alive::versions_alive(&store.folder, &clock))
        .unwrap()
        .into_iter()
        .map(|version| {
            ceyx_storage::feed::Version::from(version)
                .as_str()
                .to_owned()
        })
        .collect()
}

#[test]
fn adm_7_16_sto_9_10_a_server_is_alive_for_90_seconds_after_its_sign_of_life() {
    let folder = store_folder("clean-alive");
    let store = TestStore::open(&folder, 0);
    store.sign_of_life();
    assert_eq!(alive_after(&store, 60), ["0.1.0"]);
    assert_eq!(alive_after(&store, 91), [""; 0]);
    let feeds: Vec<String> = store
        .names()
        .into_iter()
        .filter(|name| name.starts_with("feeds/"))
        .collect();
    store.alter(feeds.last().unwrap(), 40);
    assert_eq!(
        alive_after(&store, 60),
        [""; 0],
        "a damaged step says nothing"
    );
}

/// A store that answers its first requests and then none.
pub(super) struct StopsAnswering<'a> {
    /// The store.
    store: &'a LocalFolder,
    /// The requests it still answers.
    left: AtomicUsize,
}

impl<'a> StopsAnswering<'a> {
    /// `store`, which answers `answered` requests.
    pub(super) const fn after(store: &'a LocalFolder, answered: usize) -> Self {
        Self {
            store,
            left: AtomicUsize::new(answered),
        }
    }

    /// Counts a request: the failure once none is left to answer.
    fn count(&self) -> Result<(), Failure> {
        let taken = self
            .left
            .fetch_update(Ordering::SeqCst, Ordering::SeqCst, |left| {
                left.checked_sub(1)
            });
        taken.map(|_| ()).map_err(|_| Failure::internal())
    }
}

impl ObjectStore for StopsAnswering<'_> {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            self.count()?;
            self.store.create(name, body).await
        })
    }

    fn read<'a>(&'a self, name: &'a ObjectName, most: u64) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async move {
            self.count()?;
            self.store.read(name, most).await
        })
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        Box::pin(async move {
            self.count()?;
            self.store.list(prefix).await
        })
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        Box::pin(async move {
            self.count()?;
            self.store.delete(name).await
        })
    }
}

#[test]
fn adm_7_16_sto_9_7_a_store_that_stops_answering_at_any_request_stops_the_turn_at_a_step() {
    let mut steps = Vec::new();
    for hours in [0, 25] {
        for answered in 0.. {
            let folder = store_folder("clean-stops");
            let store = TestStore::open(&folder, 0);
            let (id, content) = trashed_entry(&store);
            store.sign_of_life();
            if hours > 0 {
                turned("clean-stops", &store.folder, 0).unwrap();
            }
            let failing = StopsAnswering::after(&store.folder, answered);
            let Err(stopped) = turned("clean-stops", &failing, hours) else {
                break;
            };
            assert_eq!(stopped.failure, Failure::internal(), "after {answered}");
            steps.push(stopped.step);
            let state = block(read_sequence(&store.folder, &entry_sequence(&id).unwrap()));
            let open = matches!(state.unwrap(), SequenceState::Open { .. });
            assert!(
                !open || store.names().contains(&content),
                "a step names a content deleted after {answered}"
            );
        }
    }
    for step in [Step::CleanTurn, Step::CleanCondemn, Step::CleanDelete] {
        assert!(steps.contains(&step), "{step:?}");
    }
}
