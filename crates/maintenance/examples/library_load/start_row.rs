//! The row STO-12.7: a server starting without a snapshot, then with one and 5 000 feed records
//! after it, under the delay of STO-12.1.

use std::sync::Arc;
use std::time::Duration;

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_index::library::LibraryIndex;
use ceyx_index::snapshot::{
    IndexToSnapshot, Positions, Readiness, SnapshotTaken, Started, take_snapshot,
};
use ceyx_library::entry::{entry_body, entry_sequence, read_entry};
use ceyx_storage::feed::{FeedRecord, Outcome};
use ceyx_storage::sequence::{ContentName, NewStep, StepHolding, StepNumber, WriteOutcome};
use ceyx_storage::store::ObjectStore;
use ceyx_storage::tree::{ReadFuture, Several};

use crate::follower::FollowingServer;
use crate::library::{LibraryServer, NoneCondemned, kept};
use crate::processor::processor_time;
use crate::reference::StartTime;
use crate::report::Row;
use crate::run::Run;
use crate::stores::ServerStore;

/// The bound of a start with a snapshot (STO-12.7).
const SNAPSHOT_BOUND: Duration = Duration::from_secs(30);

/// The bound of a start without one (STO-12.7).
const REBUILD_BOUND: Duration = Duration::from_mins(10);

/// The records after the snapshot (STO-12.7): an act writes two, its announcement and "done".
const RECORDS_AFTER: usize = 5_000;

/// The records of one feed object at most (STO-5.14).
const RECORDS_AT_ONCE: usize = 1_000;

/// A server that started, its store, and the row of its start.
pub(crate) struct StartedServer {
    /// The server.
    pub(crate) server: FollowingServer,
    /// Its store.
    pub(crate) store: &'static ServerStore,
    /// How long its start took.
    pub(crate) time: StartTime,
    /// The row.
    pub(crate) row: Row,
}

/// Starts a server on `installation` from `snapshot`, or without one, and times it until it is
/// ready (STO-5.16).
///
/// # Errors
///
/// The failure of the start.
pub(crate) async fn time_start(
    run: &Run,
    installation: &Arc<dyn ObjectStore>,
    snapshot: Option<&ContentName>,
) -> Result<StartedServer, Failure> {
    let store = run.server_store(installation);
    let processor_before = processor_time();
    let start = run.clock.monotonic();
    let (server, started) =
        FollowingServer::start(store, run.clock, run.randomness, snapshot).await?;
    let took = run.since(start);
    let time = StartTime {
        ready: took,
        processor: processor_time()
            .zip(processor_before)
            .map(|(after, before)| after.saturating_sub(before)),
    };
    let (name, bound) = if snapshot.is_some() {
        ("STO-12.7 with a snapshot", SNAPSHOT_BOUND)
    } else {
        ("STO-12.7 without a snapshot", REBUILD_BOUND)
    };
    let mut failures = Vec::new();
    if took >= bound {
        failures.push(format!("ready in under {} s", bound.as_secs()));
    }
    if matches!(started, Started::FromSnapshot(_)) != snapshot.is_some() {
        failures.push("started from the snapshot when there is one".to_owned());
    }
    if server.ready_early || server.start.readiness()? != Readiness::Ready {
        failures.push("not ready until its index is loaded".to_owned());
    }
    let measured = format!(
        "ready after {}, {} sequences in the index, {} storage requests",
        time.told(),
        server.index.states()?.len(),
        store.requests(),
    );
    Ok(StartedServer {
        server,
        store,
        time,
        row: Row::new(name, measured, failures),
    })
}

/// Takes a snapshot of `index` in `store` (STO-5.5), at no position: no feed was written yet.
///
/// # Errors
///
/// The failure of storage; [`Failure::internal`] when a limit refuses it.
pub(crate) async fn snapshot_of(
    index: &LibraryIndex,
    store: &dyn ObjectStore,
) -> Result<ContentName, Failure> {
    let source = IndexToSnapshot::new(index, Vec::new(), Positions::default());
    match take_snapshot(store, &NoneCondemned, &source).await? {
        SnapshotTaken::Written(name) => Ok(name),
        SnapshotTaken::NotTaken => Err(Failure::internal()),
    }
}

/// Changes entries of `ids` in `installation`, without the delay, until the feed of the server
/// that changes them holds 5 000 records (STO-12.7): each act announced, its step written, then
/// "done", in groups as a server writes them (STO-5.14). Answers the entries changed.
///
/// # Errors
///
/// The failure of storage.
pub(crate) async fn write_changes<'a>(
    run: &Run,
    installation: &Arc<dyn ObjectStore>,
    ids: &'a [Identifier],
) -> Result<&'a [Identifier], Failure> {
    let store: &'static Arc<dyn ObjectStore> = kept(Arc::clone(installation));
    let server =
        LibraryServer::start(&**store, run.clock, run.randomness, kept(NoneCondemned)).await?;
    let changed = ids.get(..RECORDS_AFTER / 2).unwrap_or(ids);
    let second = StepNumber::FIRST.next().ok_or_else(Failure::internal)?;
    for group in changed.chunks(RECORDS_AT_ONCE) {
        let mut announced = Vec::with_capacity(group.len());
        let mut done = Vec::with_capacity(group.len());
        for id in group {
            let sequence = entry_sequence(id)?;
            announced.push(FeedRecord::Announcement {
                sequence: sequence.clone(),
                number: second,
            });
            done.push(FeedRecord::Done {
                sequence,
                number: second,
                outcome: Outcome::Done,
            });
        }
        write_records(&server, announced).await?;
        let steps = group
            .iter()
            .map(|id| -> ReadFuture<'_, _> { Box::pin(rename(&server, id)) });
        let mut steps = Several::new(steps);
        while let Some(written) = steps.next().await {
            written?;
        }
        write_records(&server, done).await?;
    }
    Ok(changed)
}

/// Writes `records` in the feed of `server`.
async fn write_records(server: &LibraryServer, records: Vec<FeedRecord>) -> Result<(), Failure> {
    let mut feed = server.feed.lock().await;
    feed.write(records).await.failure.map_or(Ok(()), Err)
}

/// Writes the next step of the entry `id`, its name changed.
async fn rename(server: &LibraryServer, id: &Identifier) -> Result<(), Failure> {
    let stored = read_entry(server.store, id)
        .await?
        .ok_or_else(Failure::internal)?;
    let mut state = stored.state;
    state.name = format!("{} again", state.name);
    let step = NewStep {
        holding: StepHolding::State(entry_body(&state)?),
        record_id: None,
        claim: None,
    };
    let written = server
        .writer
        .write(&entry_sequence(id)?, Some(&stored.last), step)
        .await?;
    match written {
        WriteOutcome::Written(_) => Ok(()),
        WriteOutcome::Taken(_) => Err(Failure::internal()),
    }
}

/// Whether `index` holds the last step of every one of `changed`, the second.
///
/// # Errors
///
/// [`Failure::internal`] when the index is broken.
pub(crate) fn holds_changes(index: &LibraryIndex, changed: &[Identifier]) -> Result<bool, Failure> {
    for id in changed {
        if index
            .entry_state(id)?
            .is_none_or(|state| state.number.get() != 2)
        {
            return Ok(false);
        }
    }
    Ok(true)
}
