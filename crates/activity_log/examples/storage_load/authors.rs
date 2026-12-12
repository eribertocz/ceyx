//! One author of STO-12.3: an edit saved every 500 ms on its own monotonic grid, for 600
//! edits, as the server saves one (STO-3.3, STO-3.8, STO-6.4, STO-6.5).

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use ceyx_clock_and_randomness::{Period, every, new_identifier};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{EditDocument, EditPersonIdentity, EditStoredDoor, Uuid};
use ceyx_storage::draft::{
    Author, Draft, HeldDraft, SaveOutcome, find_key, read_draft, refresh, save_edit,
};
use ceyx_storage::sequence::{Step, StepWriter};

use crate::delayed_store::DelayedStore;
use crate::documents::{Unchanged, edit_on};
use crate::servers::Ports;
use crate::verdict::{AuthorTally, SavedEdit};

/// The time between two edits of an author.
const SAVE_PERIOD: Duration = Duration::from_millis(500);

/// The edits of an author in the measurement: 5 minutes of one every 500 ms.
pub(crate) const EDITS: usize = 600;

/// The issuer of the invented people of the measurement.
const ISSUER: &str = "https://id.example.org";

/// The draft one server keeps in memory (STO-6.5), shared by the server's authors on that
/// draft; `None` before it is read. Its lock makes the saves of one draft on one server one at a
/// time, each with its refresh.
pub(crate) type ServerDraft = tokio::sync::Mutex<Option<HeldDraft>>;

/// Everything one author works with.
pub(crate) struct AuthorSetup {
    /// The number of the author, 1 to 50.
    pub(crate) number: usize,
    /// The server of the author, 0 to 2.
    pub(crate) server: usize,
    /// The identity of that server, for its step writer.
    pub(crate) identity: Uuid,
    /// The draft of the author, an index of the drafts of the run.
    pub(crate) draft_index: usize,
    /// Whether the draft is the shared one.
    pub(crate) shared: bool,
    /// The draft.
    pub(crate) draft: Arc<Draft>,
    /// The draft as the author's server holds it, shared by its authors on that draft.
    pub(crate) held: Arc<ServerDraft>,
    /// The store of the author on its server.
    pub(crate) store: DelayedStore,
    /// The edit every edit is made from.
    pub(crate) template: Arc<EditDocument>,
    /// The answers given by the author's server so far, shared by its authors.
    pub(crate) answers: Arc<AtomicU64>,
    /// The ports.
    pub(crate) ports: Ports,
    /// The edits the author saves: [`EDITS`] in the measurement.
    pub(crate) edits: usize,
}

/// How a save was answered.
enum Answer {
    /// The edit is saved.
    Saved,
    /// Another writer took the step and the edit is not in it: `conflict`.
    Conflict,
}

/// Runs the author: saves its edits on its grid, and answers what it measured.
pub(crate) async fn run_author(setup: AuthorSetup) -> AuthorTally {
    let mut tally = AuthorTally {
        number: setup.number,
        draft: setup.draft_index,
        shared: setup.shared,
        saved: Vec::new(),
        conflicts: 0,
        conflicts_after_lost: 0,
        failures: Vec::new(),
        save_times: Vec::with_capacity(setup.edits),
        requests: setup.store.requests(),
    };
    if let Some(period) = Period::new(SAVE_PERIOD) {
        let mut grid = every(&*setup.ports.clock, period);
        for _ in 0..setup.edits {
            grid.tick().await;
            save_one(&setup, &mut tally).await;
        }
    } else {
        tally
            .failures
            .push(Failure::internal().code_text().to_owned());
    }
    tally.requests = setup.store.requests();
    tally
}

/// The draft the author's server holds, read from storage the first time (STO-6.2).
///
/// # Errors
///
/// The failure of reading the draft.
async fn held_draft(setup: &AuthorSetup, held: Option<HeldDraft>) -> Result<HeldDraft, Failure> {
    match held {
        Some(held) => Ok(held),
        None => read_draft(&setup.store, &setup.draft, &Unchanged).await,
    }
}

/// Saves one new edit on the draft the author's server holds, its saves of that draft one at a
/// time, and records how it was answered and how long it took.
async fn save_one(setup: &AuthorSetup, tally: &mut AuthorTally) {
    let mut server_draft = setup.held.lock().await;
    let held = match held_draft(setup, server_draft.take()).await {
        Ok(held) => held,
        Err(failure) => {
            tally.failures.push(failure.code_text().to_owned());
            return;
        }
    };
    let clock = &*setup.ports.clock;
    let lost_before = setup.store.requests().lost_answers;
    let key = match new_identifier(clock, &*setup.ports.randomness) {
        Ok(identifier) => identifier.hyphenated().to_string(),
        Err(failure) => {
            tally.failures.push(failure.code_text().to_owned());
            *server_draft = Some(held);
            return;
        }
    };
    let started = clock.monotonic();
    let answer = save(setup, &held, &key).await;
    let elapsed = clock
        .monotonic()
        .duration_since(started)
        .unwrap_or_default();
    tally.save_times.push(elapsed);
    let lost = setup.store.requests().lost_answers > lost_before;
    *server_draft = Some(match answer {
        Ok((Answer::Saved, next)) => {
            let answer = setup.answers.fetch_add(1, Ordering::SeqCst) + 1;
            tally.saved.push(SavedEdit {
                key,
                server: setup.server,
                answer,
            });
            next
        }
        Ok((Answer::Conflict, next)) => {
            tally.conflicts += 1;
            tally.conflicts_after_lost += u64::from(lost);
            next
        }
        Err(failure) => {
            tally.failures.push(failure.code_text().to_owned());
            held
        }
    });
}

/// Saves the edit of `key` on `held` as the server does: `save_edit`; when the step is taken,
/// `refresh` and `find_key` from the edit's base (STO-6.4): found, it was saved; not found, it
/// is a `conflict` and the author goes on from the refreshed draft.
///
/// # Errors
///
/// The failure of the store or of the documents.
async fn save(
    setup: &AuthorSetup,
    held: &HeldDraft,
    key: &str,
) -> Result<(Answer, HeldDraft), Failure> {
    let edit = edit_on(&setup.template, held.version(), key.to_owned())?;
    let writer = StepWriter {
        store: &setup.store,
        clock: &*setup.ports.clock,
        randomness: &*setup.ports.randomness,
        server: setup.identity.clone(),
    };
    let author = author_of(setup.number);
    match save_edit(&writer, &setup.draft, held, &edit, &author, false, 0).await? {
        SaveOutcome::Saved(step) => {
            let next = held.clone().after_save(step, held.version().clone())?;
            Ok((Answer::Saved, next))
        }
        SaveOutcome::Taken => {
            let base = held.last().map(Step::number);
            let refreshed = refresh(&setup.store, &setup.draft, held, &Unchanged).await?;
            let found = find_key(&setup.store, &setup.draft, base, key, &Unchanged).await?;
            let answer = if found.is_some() {
                Answer::Saved
            } else {
                Answer::Conflict
            };
            Ok((answer, refreshed))
        }
    }
}

/// The invented person of author `number`, through the door `browser` (CON-5.22).
fn author_of(number: usize) -> Author {
    Author {
        person: EditPersonIdentity {
            issuer: ISSUER.to_owned(),
            subject: format!("load-author-{number}"),
        },
        door: EditStoredDoor::Browser,
        client: None,
    }
}
