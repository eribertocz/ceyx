//! The laboratory: the results built beforehand, what the case asks and what each request
//! leaves behind it.

use std::collections::HashMap;
use std::error::Error;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, RwLock, RwLockReadGuard};
use std::time::Duration;

use ceyx_perf_fixtures::{Built, Fixture, Question, model};
use hyper::body::Bytes;
use serde_json::{Value, json};
use tokio::sync::watch;
use uuid::Builder;

use crate::body::Ending;
use crate::case::Case;
use crate::instant;
use crate::operation::Operation;
use crate::receipts::ReceiptKeys;
use crate::seen::{Turn, Watch};
use crate::sessions::{Current, Sessions};

/// The current publication when no case says another.
const MANIFEST: &str = "m-2026-11-28-01";

/// A result ready to be answered.
pub(crate) struct Prepared {
    /// The question.
    pub(crate) question: Question,
    /// The rows it has.
    pub(crate) rows: usize,
    /// The fingerprint of the result.
    pub(crate) fingerprint: String,
    /// The meaning of its columns, as the receipt says it.
    pub(crate) meaning: Value,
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

/// What is known of a request after it came (Accipiter API-6.1).
pub(crate) struct Record {
    /// Who asked.
    pub(crate) person: String,
    /// Its status.
    pub(crate) status: &'static str,
    /// The rows of its result.
    pub(crate) rows: usize,
    /// The bytes of its result.
    pub(crate) bytes: usize,
    /// Its receipt.
    pub(crate) receipt: String,
}

/// The laboratory, shared by every request.
pub(crate) struct Laboratory {
    /// The results, by the canonical form of their queries.
    results: HashMap<String, Arc<Prepared>>,
    /// What the case asks.
    case: Mutex<Case>,
    /// The keys of the receipts.
    keys: RwLock<ReceiptKeys>,
    /// The sessions.
    sessions: Mutex<Sessions>,
    /// The requests, by their identifiers.
    records: Mutex<HashMap<String, Record>>,
    /// When each result was first computed, by its query and its "now".
    computed: Mutex<HashMap<(String, String), Duration>>,
    /// What was seen.
    pub(crate) watch: Watch,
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
        let mut results = HashMap::new();
        for question in fixtures.iter().flat_map(|fixture| fixture.questions()) {
            let built = question.built()?;
            let prepared = Prepared {
                rows: built.rows,
                fingerprint: built.fingerprint.clone(),
                meaning: model::meaning_of(&question.columns),
                bytes: built.into(),
                question,
            };
            results.insert(prepared.question.key(), Arc::new(prepared));
        }
        let no_key = "the cryptographic library refused a test key";
        Ok(Self {
            results,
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

    /// Puts `case` in the place of the one before.
    pub(crate) fn take_case(&self, case: Case) {
        let mut keys = self.keys.write().unwrap_or_else(PoisonError::into_inner);
        keys.publish_until(case.receipt_key);
        drop(keys);
        self.stopped.send_replace(case.stopped);
        *self.case() = case;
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

    /// When the result of `query` at `now` was first computed, and whether that was before this
    /// request: then it comes from the cache.
    pub(crate) fn computed(&self, query: String, now: String) -> (Duration, bool) {
        let mut computed = held(&self.computed);
        if let Some(before) = computed.get(&(query.clone(), now.clone())) {
            return (*before, true);
        }
        let instant = instant::now();
        computed.insert((query, now), instant);
        (instant, false)
    }

    /// Forgets the results computed, as a new cache.
    pub(crate) fn empty_cache(&self) {
        held(&self.computed).clear();
    }
}

/// How many identifiers were made.
static IDENTIFIERS: AtomicU64 = AtomicU64::new(0);

/// A new identifier of a request or a session: a UUID of version 7, whose last bits are the
/// number of those made before it. Nothing here is a secret, so nothing has to be random.
pub(crate) fn new_identifier() -> String {
    let [_, _, number @ ..] = u128::from(IDENTIFIERS.fetch_add(1, Ordering::Relaxed)).to_be_bytes();
    let [_, _, _, _, last @ ..] = number;
    let milliseconds = u64::try_from(instant::now().as_millis()).unwrap_or(u64::MAX);
    Builder::from_unix_timestamp_millis(milliseconds, &last)
        .into_uuid()
        .to_string()
}

/// A request in course, from its head to the last byte of its answer. When it is dropped before
/// its end is told, the caller left it.
pub(crate) struct Course {
    /// The laboratory.
    pub(crate) laboratory: Arc<Laboratory>,
    /// The function.
    pub(crate) operation: Operation,
    /// The identifier.
    pub(crate) request_id: String,
    /// Its place in the limits of its person, while it lasts.
    pub(crate) turn: Option<Turn>,
    /// Whether its end was told.
    is_over: bool,
}

impl Course {
    /// The request `request_id` of `operation`.
    pub(crate) fn new(
        laboratory: Arc<Laboratory>,
        operation: Operation,
        request_id: String,
    ) -> Self {
        Self {
            laboratory,
            operation,
            request_id,
            turn: None,
            is_over: false,
        }
    }

    /// Ends the request: a result that was taken whole has its receipt from now on.
    pub(crate) fn end(&mut self, ending: Ending) {
        self.is_over = true;
        // The place is free before the caller has the last byte.
        self.turn = None;
        let mut records = self.laboratory.records();
        let record = records.get_mut(&self.request_id);
        let was_running = record.is_none_or(|record| {
            let was_running = record.status == "running";
            if was_running {
                record.status = match ending {
                    Ending::Whole => "succeeded",
                    Ending::Cut => "failed",
                    Ending::Left => "cancelled",
                };
            }
            was_running
        });
        drop(records);
        if ending == Ending::Left && was_running {
            self.laboratory.watch.cancelled(self.operation);
        }
    }
}

impl Drop for Course {
    fn drop(&mut self) {
        if !self.is_over {
            self.end(Ending::Left);
        }
    }
}

/// The status of a request, as Accipiter answers it.
pub(crate) fn status_of(request_id: &str, record: &Record) -> Value {
    let is_sent = record.status == "succeeded";
    let error = (record.status == "cancelled" || record.status == "failed").then(|| {
        let code = if record.status == "failed" {
            "ACC_EXD_WORKER_LOST"
        } else {
            "ACC_REC_CANCELLED"
        };
        crate::problem::Problem::of(code).document(request_id)
    });
    json!({
        "request_id": request_id,
        "status": record.status,
        "queue_position": null,
        "rows_sent": if is_sent { record.rows } else { 0 },
        "bytes_sent": if is_sent { record.bytes } else { 0 },
        "error": error,
    })
}
