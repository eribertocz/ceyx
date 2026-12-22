//! The start of the index of a server (STO-5.5, STO-5.16, CON-54.4): the condemned names, the
//! files of the browser application stored (STO-11.7, CON-59.3), then the index from the last
//! snapshot it can verify, or built from storage after the ends of the feeds were noted; and
//! the follower that goes on from there. The server is not ready until the feeds after it were
//! read (ADM-6.1).

use std::collections::BTreeMap;

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_http_server::CURRENT_VERSION;
use ceyx_index::follow::{FeedSink, Follower};
use ceyx_index::session::is_session_sequence;
use ceyx_index::snapshot::load_snapshot;
use ceyx_storage::bundle::store_application;
use ceyx_storage::feed::{FeedRecord, Notice};
use ceyx_storage::sequence::{ContentName, SequenceName, StepNumber, StepPlace};
use ceyx_storage::store::ObjectStore;
use ceyx_storage::work::{Work, WorkStep, read_work};

use super::application::stored_files;
use super::shared::Shared;
use super::watched_store::sequence_of_step;

/// The prefix of the sequences of sessions (STO-2.3).
const SESSIONS: &str = "sessions/";

/// Reads the condemned names, then stores the files of the browser application of this version
/// and names them in `bundles` (STO-11.7, CON-59.3); nothing is stored by an executable without
/// the application (CIN-4.6). The hashed files of the other versions are then known (ADM-11.1).
///
/// # Errors
///
/// The failures of the store; `CYX_STO_CORRUPT` when a step read is damaged.
pub(super) async fn store_bundles(shared: &Shared) -> Result<(), Failure> {
    let library = &shared.library;
    library.condemned.read(shared.store).await?;
    let files = stored_files();
    if !files.is_empty() {
        store_application(&library.writer, &library.condemned, CURRENT_VERSION, &files).await?;
    }
    library.application.refresh(shared.store).await
}

/// Loads the index of `shared` and answers the follower that goes on from it, reading through
/// `view` and handing what the start already knows to `sinks`.
///
/// # Errors
///
/// The failures of the store; `CYX_STO_CORRUPT` when storage is damaged while the index is built
/// without a snapshot.
pub(super) async fn begin<'view>(
    shared: &'static Shared,
    view: &'view dyn ObjectStore,
    sinks: &dyn FeedSink,
) -> Result<Follower<'view>, Failure> {
    let library = &shared.library;
    if let Some(name) = last_snapshot(shared.store).await? {
        match load_snapshot(shared.store, &library.forms, &library.index, &name).await {
            Ok(loaded) => {
                note_sessions(shared, sinks, loaded.sessions);
                return Follower::after(
                    view,
                    shared.clock,
                    shared.randomness,
                    shared.server.clone(),
                    &loaded.positions,
                );
            }
            Err(failure) if !is_corrupt(&failure) => return Err(failure),
            Err(_) => tracing::warn!(event = "snapshot_not_verified"),
        }
    }
    let ends = Follower::from_ends(view, shared.clock, shared.randomness, shared.server.clone());
    let follower = ends.await?;
    library
        .start
        .start(shared.store, &library.forms, &library.index, None)
        .await?;
    note_sessions(shared, sinks, stored_sessions(shared.store).await?);
    Ok(follower)
}

/// The snapshot the last step of `work/snapshots` names (CON-54.4), or `None` before the first
/// and when its sequence is damaged: the index is then built from storage (STO-5.16).
///
/// # Errors
///
/// The failure of the store.
async fn last_snapshot(store: &dyn ObjectStore) -> Result<Option<ContentName>, Failure> {
    match read_work(store, Work::Snapshots).await {
        Ok(held) => Ok(match held.state() {
            Some((_, WorkStep::Snapshots { snapshot })) => Some(*snapshot),
            _ => None,
        }),
        Err(failure) if is_corrupt(&failure) => Ok(None),
        Err(failure) => Err(failure),
    }
}

/// The last step listed of each session of `store`.
///
/// # Errors
///
/// The failure of the store.
async fn stored_sessions(store: &dyn ObjectStore) -> Result<Vec<StepPlace>, Failure> {
    let mut last: BTreeMap<SequenceName, StepNumber> = BTreeMap::new();
    for name in store.list(SESSIONS).await? {
        let sequence = sequence_of_step(&name).filter(is_session_sequence);
        if let Some(sequence) = sequence
            && let Some(number) = sequence.step_number_of(&name)
        {
            let held = last.entry(sequence).or_insert(number);
            *held = (*held).max(number);
        }
    }
    Ok(last
        .into_iter()
        .map(|(sequence, number)| StepPlace { sequence, number })
        .collect())
}

/// Hands `sessions` to `sinks` as the notices of their steps, so that each is read from its
/// sealed step (CON-54.3, STO-7.7).
fn note_sessions(shared: &Shared, sinks: &dyn FeedSink, sessions: Vec<StepPlace>) {
    for place in sessions {
        let notice = FeedRecord::Notice(Notice::SessionStep {
            sequence: place.sequence.clone(),
            number: place.number,
        });
        sinks.record(&shared.server, &place, &[notice]);
    }
}

/// Whether `failure` is `CYX_STO_CORRUPT`.
pub(super) fn is_corrupt(failure: &Failure) -> bool {
    *failure == Failure::new(ErrorCode::STO_CORRUPT)
}
