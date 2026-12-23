//! What the people of a night and the night itself share: the installation, what was answered,
//! and what was found wrong while it was asked.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, MonotonicInstant};
use tokio::sync::RwLock;

use crate::installation::session::Session;
use crate::ledger::{Item, ItemKind, Ledger, Shape};
use crate::world::{Act, Outcome, World};

/// How long after an act ended a right or a session the servers may still honor it (STO-5.10).
pub(crate) const FAILS_CLOSED: Duration = Duration::from_secs(10);

/// The refusals the breakages explain at any time: the name is taken, by a creation that had no
/// answer; a slow store keeps the imports of a server under way, two at most (EXP-7.5); or the
/// server could not answer.
const EXPLAINED: [&str; 6] = [
    "no connection",
    "CYX_ACT_UNAVAILABLE",
    "CYX_EXP_IMPORT_BUSY",
    "CYX_LIB_NAME_TAKEN",
    "CYX_STO_INDEX_BEHIND",
    "CYX_STO_UNAVAILABLE",
];

/// The codes of an act made on a state that is not the last: that it changed (CON-16.9), or that
/// the item is no longer where the act needs it, in the trash bin or out of it (CON-66.2).
const LATE: [&str; 4] = [
    "CYX_LIB_NOT_FOUND",
    "CYX_LIB_STATE_CHANGED",
    "CYX_LIB_WRONG_STATE",
    STEP_TAKEN,
];

/// The answers without a clear outcome the breakages explain: the store did not say, or nobody
/// did. Any other, as a stored object that is damaged, is a defect.
const UNCLEAR: [&str; 2] = ["no answer", "CYX_STO_UNAVAILABLE"];

/// The code of an act whose step others took each time it was tried (STO-3.3).
///
/// `TREE_ACTS_REFUSED_FOR_NOW`: an act on folders gets it though nobody touched its folder, for
/// every act on folders is a step of one sequence. The night accepts that until the library tries
/// such an act again; `is_of_the_tree` and its test leave with that change.
const STEP_TAKEN: &str = "CYX_STO_CONFLICT";

/// Whether another act may have come first on the state an act names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Company {
    /// The act was asked alone.
    Alone,
    /// It was asked at once with another on the same state.
    Raced,
}

/// What is known of a session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SessionState {
    /// Signed in, and nobody signed it out.
    Alive,
    /// A sign-out had no clear answer: it may live or not.
    InDoubt,
    /// Signed out at this instant.
    Ended(MonotonicInstant),
}

/// What everybody shares.
pub(crate) struct Shared {
    /// The installation.
    pub(crate) world: Arc<dyn World>,
    /// The clock of the program.
    pub(crate) clock: Arc<dyn Clock>,
    /// Held by each person for one thing they do; taken whole by the night to look at a library
    /// nobody changes.
    pub(crate) gate: RwLock<()>,
    /// Whether the night is over.
    over: AtomicBool,
    /// What the library must hold.
    ledger: Mutex<Ledger>,
    /// The requests answered "done" whose record was not looked for yet, each with its act.
    requests: Mutex<BTreeMap<String, String>>,
    /// The sessions signed in, each with its name.
    sessions: Mutex<Vec<(String, Session, SessionState)>>,
    /// What was found wrong.
    problems: Mutex<Vec<String>>,
    /// How many acts ended in each way.
    counts: Mutex<BTreeMap<String, u64>>,
}

/// What `lock` holds, even when a task stopped with it.
fn held<Held>(lock: &Mutex<Held>) -> std::sync::MutexGuard<'_, Held> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Shared {
    /// What the people of a night on `world` share, with the time of `clock`.
    pub(crate) fn new(world: Arc<dyn World>, clock: Arc<dyn Clock>) -> Self {
        Self {
            world,
            clock,
            gate: RwLock::new(()),
            over: AtomicBool::new(false),
            ledger: Mutex::default(),
            requests: Mutex::default(),
            sessions: Mutex::default(),
            problems: Mutex::default(),
            counts: Mutex::default(),
        }
    }

    /// Whether the night is over.
    pub(crate) fn is_over(&self) -> bool {
        self.over.load(Ordering::SeqCst)
    }

    /// Ends the night: everybody stops after what they are doing.
    pub(crate) fn end(&self) {
        self.over.store(true, Ordering::SeqCst);
    }

    /// The time since `start`.
    pub(crate) fn since(&self, start: MonotonicInstant) -> Duration {
        self.clock
            .monotonic()
            .duration_since(start)
            .unwrap_or_default()
    }

    /// Uses the ledger.
    pub(crate) fn ledger<Answer>(&self, use_it: impl FnOnce(&mut Ledger) -> Answer) -> Answer {
        use_it(&mut held(&self.ledger))
    }

    /// Notes something wrong.
    pub(crate) fn wrong(&self, problem: String) {
        held(&self.problems).push(problem);
    }

    /// Takes what was found wrong so far.
    pub(crate) fn take_problems(&self) -> Vec<String> {
        std::mem::take(&mut *held(&self.problems))
    }

    /// Takes the requests answered "done" whose record was not looked for yet.
    pub(crate) fn take_requests(&self) -> BTreeMap<String, String> {
        std::mem::take(&mut *held(&self.requests))
    }

    /// How many acts ended in each way so far.
    pub(crate) fn counts(&self) -> BTreeMap<String, u64> {
        held(&self.counts).clone()
    }

    /// Counts one more `what`.
    fn count(&self, what: &str) {
        *held(&self.counts).entry(what.to_owned()).or_default() += 1;
    }

    /// Asks `act` of `session` on `server`, notes its outcome in the ledger, and answers the item
    /// when it was done.
    pub(crate) async fn act(&self, server: usize, session: &Session, act: &Act) -> Option<Item> {
        let outcome = self.world.act(server, session, act).await;
        self.note(act, outcome, Company::Alone)
    }

    /// Notes how `act`, asked in `company`, ended. A refusal nothing explains is a defect: these
    /// people ask only what they may do.
    pub(crate) fn note(&self, act: &Act, outcome: Outcome, company: Company) -> Option<Item> {
        match outcome {
            Outcome::Done(item, request) => {
                self.count("done");
                let asked = shape_asked(act);
                if item.shape != asked {
                    self.wrong(format!("answered {:?} to {asked:?}", item.shape));
                }
                held(&self.requests).insert(request, format!("{act:?}"));
                self.ledger(|ledger| ledger.done(item.clone()));
                Some(item)
            }
            Outcome::Refused(code) => {
                self.count(&format!("refused {code}"));
                let is_late = LATE.contains(&code.as_str());
                let had_unanswered = self.ledger(|ledger| {
                    let (Act::Change { item, .. } | Act::Share { folder: item, .. }) = act else {
                        return false;
                    };
                    let unanswered = ledger.has_unanswered(&item.id);
                    if is_late && unanswered {
                        // It may be that act, done late: only a look tells.
                        ledger.doubt(&item.id);
                    }
                    unanswered
                });
                let is_explained = EXPLAINED.contains(&code.as_str())
                    || (code == STEP_TAKEN && is_of_the_tree(act))
                    || (is_late && (had_unanswered || company == Company::Raced));
                if !is_explained {
                    self.wrong(format!("{act:?} refused with {code:?}"));
                }
                None
            }
            Outcome::Unknown(code) => {
                self.count(&format!("unknown {code}"));
                if !UNCLEAR.contains(&code.as_str()) {
                    self.wrong(format!("{act:?} answered {code:?}"));
                }
                let asked = shape_asked(act);
                self.ledger(|ledger| match act {
                    Act::Create { .. } => ledger.unanswered_creation(asked),
                    Act::Change { item, .. } | Act::Share { folder: item, .. } => {
                        ledger.unanswered(&item.id, asked);
                    }
                });
                None
            }
        }
    }

    /// Notes that `session`, named `name`, was signed in.
    pub(crate) fn signed_in(&self, name: String, session: Session) {
        self.count("signed in");
        held(&self.sessions).push((name, session, SessionState::Alive));
    }

    /// Notes what is known of `session` now.
    pub(crate) fn session_is(&self, session: &Session, state: SessionState) {
        for (_, found, known) in held(&self.sessions).iter_mut() {
            if found == session {
                *known = state;
            }
        }
    }

    /// The sessions of the night, each with its name and what is known of it.
    pub(crate) fn sessions(&self) -> Vec<(String, Session, SessionState)> {
        held(&self.sessions).clone()
    }

    /// Forgets `session`, which ended and was refused by every server.
    pub(crate) fn forget(&self, session: &Session) {
        held(&self.sessions).retain(|(_, found, _)| found != session);
    }
}

/// Whether `act` is a step of the one sequence of the tree of folders (CON-17.9), which it shares
/// with the acts on every other folder: one of them may take its step at any time.
fn is_of_the_tree(act: &Act) -> bool {
    match act {
        Act::Create { kind, .. } => *kind == ItemKind::Folder,
        Act::Change { item, .. } => item.shape.kind == ItemKind::Folder,
        Act::Share { .. } => false,
    }
}

/// What `act` asks its item to be.
fn shape_asked(act: &Act) -> Shape {
    match act {
        Act::Create { kind, name, place } => Shape {
            kind: *kind,
            name: name.clone(),
            place: place.clone(),
            tags: Vec::new(),
            in_trash: false,
        },
        Act::Change { item, change } => change.of(&item.shape),
        Act::Share { folder, .. } => folder.shape.clone(),
    }
}
