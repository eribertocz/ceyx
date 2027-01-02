//! The laboratory: the results built beforehand, what the case asks and what each request
//! leaves behind it.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::error::Error;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, RwLock, RwLockReadGuard};
use std::time::Duration;

use ceyx_perf_fixtures::{Built, Fixture, Question, model};
use hyper::body::Bytes;
use serde_json::{Value, json};
use tokio::sync::watch;
use uuid::Builder;

use crate::case::Case;
use crate::check::Known;
use crate::course::{Record, State};
use crate::instant;
use crate::queries::ReadBody;
use crate::receipts::ReceiptKeys;
use crate::seen::Watch;
use crate::sessions::{Current, Sessions};

/// The current publication when no case says another.
const MANIFEST: &str = "m-2026-11-28-01";

/// A result ready to be answered.
pub(crate) struct Prepared {
    /// Its place among the results, which names its query.
    pub(crate) place: usize,
    /// The question.
    pub(crate) question: Question,
    /// Its names: one in each fixture that asks it.
    pub(crate) names: Vec<String>,
    /// The rows it has.
    pub(crate) rows: usize,
    /// The fingerprint of the result.
    pub(crate) fingerprint: String,
    /// The meaning of its columns, as the receipt says it: a document in its canonical form.
    pub(crate) meaning: String,
    /// Its bytes.
    pub(crate) bytes: ResultBytes,
}

/// The bytes of a result, in the two formats.
#[derive(Clone)]
pub(crate) struct ResultBytes {
    /// The members `columns` and `rows` of `accipiter.result`; none when it has too many rows.
    pub(crate) json: Option<Bytes>,
    /// The Arrow stream.
    pub(crate) arrow: Bytes,
}

impl From<Built> for ResultBytes {
    fn from(built: Built) -> Self {
        let columns = built.columns;
        Self {
            json: built
                .json_rows
                .map(|rows| format!("\"columns\":{columns},\"rows\":{rows}").into()),
            arrow: built.arrow.into(),
        }
    }
}

/// The most bodies kept as read: more than the questions of every fixture.
const MOST_BODIES: usize = 1_000;

/// The bodies already read, whose bytes say the same each time.
#[derive(Default)]
pub(crate) struct Bodies(RwLock<HashMap<Bytes, ReadBody>>);

impl Bodies {
    /// What `body` asks, when it was read before.
    pub(crate) fn of(&self, body: &Bytes) -> Option<ReadBody> {
        let bodies = self.0.read().unwrap_or_else(PoisonError::into_inner);
        bodies.get(body).cloned()
    }

    /// Keeps what `body` asks, while there is place.
    pub(crate) fn keep(&self, body: &Bytes, read: &ReadBody) {
        let mut bodies = self.0.write().unwrap_or_else(PoisonError::into_inner);
        if bodies.len() < MOST_BODIES {
            bodies.insert(body.clone(), read.clone());
        }
    }
}

/// What makes a computed result another one: its query, its "now", its time zone, the version of
/// the model and the publication.
#[derive(PartialEq, Eq, Hash)]
pub(crate) struct Computed {
    /// The place of the result of the query.
    pub(crate) query: usize,
    /// The "now".
    pub(crate) reference_time: String,
    /// The time zone.
    pub(crate) time_zone: String,
    /// What was pinned.
    pub(crate) pinned: Current,
}

/// The laboratory, shared by every request.
pub(crate) struct Laboratory {
    /// The results, by the canonical form of their queries.
    results: HashMap<String, Arc<Prepared>>,
    /// The bodies already read.
    pub(crate) bodies: Bodies,
    /// What the case asks.
    case: Mutex<Case>,
    /// The keys of the receipts.
    keys: RwLock<ReceiptKeys>,
    /// The sessions.
    sessions: Mutex<Sessions>,
    /// The requests, by their identifiers.
    records: Mutex<HashMap<String, Record>>,
    /// When each result was first computed.
    computed: Mutex<HashMap<Computed, Duration>>,
    /// What was seen.
    pub(crate) watch: Watch,
    /// What a case may name.
    known: Known,
    /// How many identifiers were made.
    identifiers: AtomicU64,
    /// Whether nothing listens at the address of Accipiter.
    pub(crate) stopped: watch::Sender<bool>,
}

/// The value behind `lock`; a thread that stopped while it held it does not close it.
fn held<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Laboratory {
    /// The laboratory with the results of `fixtures`, each built now.
    ///
    /// # Errors
    ///
    /// The reason a result could not be built, or a key made.
    pub(crate) fn with(fixtures: &[Fixture]) -> Result<Self, Box<dyn Error>> {
        let mut results: HashMap<String, Prepared> = HashMap::new();
        let mut questions = BTreeSet::new();
        for question in fixtures.iter().flat_map(|fixture| fixture.questions()) {
            questions.insert(question.name.clone());
            if let Some(prepared) = results.get_mut(&question.key()) {
                prepared.names.push(question.name);
                continue;
            }
            let built = question.built()?;
            let prepared = Prepared {
                place: results.len(),
                rows: built.rows,
                fingerprint: built.fingerprint.clone(),
                meaning: model::meaning_of(&question.columns).to_string(),
                bytes: built.into(),
                names: vec![question.name.clone()],
                question,
            };
            results.insert(prepared.question.key(), prepared);
        }
        let no_key = "the cryptographic library refused a test key";
        Ok(Self {
            results: results
                .into_iter()
                .map(|(key, prepared)| (key, Arc::new(prepared)))
                .collect(),
            known: Known {
                questions,
                references: references(),
            },
            identifiers: AtomicU64::new(0),
            bodies: Bodies::default(),
            case: Mutex::default(),
            keys: RwLock::new(ReceiptKeys::new().ok_or(no_key)?),
            sessions: Mutex::new(Sessions::new().ok_or(no_key)?),
            records: Mutex::default(),
            computed: Mutex::default(),
            watch: Watch::default(),
            stopped: watch::Sender::new(false),
        })
    }

    /// The result of the query whose canonical form is `key`.
    pub(crate) fn result(&self, key: &str) -> Option<Arc<Prepared>> {
        self.results.get(key).cloned()
    }

    /// What the case asks.
    pub(crate) fn case(&self) -> MutexGuard<'_, Case> {
        held(&self.case)
    }

    /// Puts `case` in the place of the one before, or says why it cannot be taken. A new receipt
    /// key signs from the instant it is published.
    pub(crate) fn take_case(&self, case: Case) -> Result<(), String> {
        let mut keys = self.keys.write().unwrap_or_else(PoisonError::into_inner);
        self.known.check(&case, keys.count())?;
        if let Some(place) = case.receipt_key {
            keys.publish_until(place);
        }
        self.stopped.send_replace(case.stopped);
        *self.case() = case;
        Ok(())
    }

    /// Puts everything as at the start: the case, the keys, the sessions, the requests, those in
    /// course included, the results computed and what was seen.
    pub(crate) fn start_again(&self) {
        let mut keys = self.keys.write().unwrap_or_else(PoisonError::into_inner);
        keys.start_again();
        self.stopped.send_replace(false);
        *self.case() = Case::default();
        self.watch.forget();
        self.sessions().forget();
        self.records().clear();
        held(&self.computed).clear();
    }

    /// The keys of the receipts.
    pub(crate) fn keys(&self) -> RwLockReadGuard<'_, ReceiptKeys> {
        self.keys.read().unwrap_or_else(PoisonError::into_inner)
    }

    /// The sessions.
    pub(crate) fn sessions(&self) -> MutexGuard<'_, Sessions> {
        held(&self.sessions)
    }

    /// The requests.
    pub(crate) fn records(&self) -> MutexGuard<'_, HashMap<String, Record>> {
        held(&self.records)
    }

    /// What is current: the version of the model and the publication.
    pub(crate) fn current(&self) -> Current {
        let case = self.case();
        let or = |given: &Option<String>, usual: &str| given.as_deref().unwrap_or(usual).to_owned();
        Current {
            model: or(&case.model, model::VERSION),
            manifest_id: or(&case.manifest_id, MANIFEST),
        }
    }

    /// When the result that `asked` names was first computed, and whether that was before this
    /// request: then it comes from the cache.
    pub(crate) fn computed(&self, asked: Computed) -> (Duration, bool) {
        let mut computed = held(&self.computed);
        if let Some(before) = computed.get(&asked) {
            return (*before, true);
        }
        let instant = instant::now();
        computed.insert(asked, instant);
        (instant, false)
    }

    /// The queries in course, as the control address says them: the only way to know one whose
    /// answer has not started.
    pub(crate) fn running(&self) -> Value {
        let records = self.records();
        let running: BTreeMap<&String, &String> = records
            .iter()
            .filter(|(_, record)| record.state == State::Running)
            .map(|(request_id, record)| (request_id, &record.person))
            .collect();
        json!(running)
    }

    /// A new identifier of a request or a session: a UUID of version 7, whose last bits are the
    /// number of those made before it. Nothing here is a secret, so nothing has to be random.
    pub(crate) fn new_identifier(&self) -> String {
        let number = self.identifiers.fetch_add(1, Ordering::Relaxed);
        let mut last = [0; 10];
        last[2..].copy_from_slice(&number.to_be_bytes());
        let milliseconds = u64::try_from(instant::now().as_millis()).unwrap_or(u64::MAX);
        Builder::from_unix_timestamp_millis(milliseconds, &last)
            .into_uuid()
            .to_string()
    }
}

/// The references of the whole catalog.
fn references() -> BTreeSet<String> {
    let catalog = model::catalog(model::VERSION, &[]);
    let entries = |of: &Value, kind: &str| of[kind].as_array().cloned().unwrap_or_default();
    let datasets = entries(&catalog, "datasets");
    let fields = datasets
        .iter()
        .flat_map(|dataset| entries(dataset, "fields"));
    let every = fields.chain(entries(&catalog, "metrics"));
    every
        .chain(datasets.iter().cloned())
        .filter_map(|entry| entry["reference"].as_str().map(str::to_owned))
        .collect()
}
