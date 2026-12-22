//! The row STO-12.10: a server stopped at every point of every kind of write (STO-12.23). Another
//! server settles or finishes the write; nothing is half saved, every announcement is settled
//! within 60 seconds, the index equals one built again from storage and the check of the store
//! finds no error.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_storage::check::check_store;
use ceyx_storage::store::ObjectStore;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

use crate::cleaning::CleaningServer;
use crate::follower::{FollowingServer, ROUND_EVERY};
use crate::library::{LibraryServer, NoneCondemned, kept};
use crate::memory_store::MemoryStore;
use crate::report::Row;
use crate::run::{Run, ShiftedClock};
use crate::small::{SmallData, small_data};
use crate::stop_kinds::{Kind, WritingServer, finish, write};
use crate::stopping::{StopPoint, StoppingStore};

/// The name of the row.
const ROW: &str = "STO-12.10";

/// The most time an announcement may stay unsettled (STO-12.10).
const SETTLED_WITHIN: Duration = Duration::from_mins(1);

/// The most points run at once.
const POINTS_AT_ONCE: usize = 32;

/// The hours of the clocks of the turns that finish cleaning: the ones that condemn and delete
/// what a stopped turn left (STO-9.3).
const TURN_HOURS: [i64; 4] = [0, 25, 50, 75];

/// What a kind of write starts from.
struct Start {
    /// The kind.
    kind: Kind,
    /// The objects.
    store: MemoryStore,
    /// The entries of the first author.
    entries: Vec<Identifier>,
    /// The requests the write makes.
    requests: usize,
}

/// What the points of a kind gave.
#[derive(Clone, Debug, Default)]
struct Stopped {
    /// The points run.
    points: usize,
    /// The longest an announcement stayed unsettled.
    settled: Duration,
    /// Each "must be" that did not hold, with the points where.
    failures: BTreeMap<&'static str, Vec<StopPoint>>,
}

/// A server on `store` that writes: its acts and its turns.
async fn writing_server(
    run: &Run,
    store: &'static dyn ObjectStore,
) -> Result<WritingServer, Failure> {
    let none = kept(NoneCondemned);
    Ok(WritingServer {
        library: LibraryServer::start(store, run.clock, run.randomness, none).await?,
        cleaning: CleaningServer::start(store, run.clock, run.randomness).await?,
    })
}

/// What the write of `kind` starts from, and how many requests it makes, counted once in memory.
async fn start_of(run: &Run, kind: Kind, data: &SmallData) -> Result<Start, Failure> {
    let store = kept(data.store.copy()?);
    if kind == Kind::Delete {
        // The turn that deletes is due a day after the one that condemned.
        let clock = kept(ShiftedClock::new(run.clock, -25));
        CleaningServer::start(store, clock, run.randomness)
            .await?
            .turn()
            .await?;
    }
    let counted: Arc<dyn ObjectStore> = Arc::new(store.copy()?);
    let counted = kept(StoppingStore::new(counted, StopPoint::Done));
    let server = writing_server(run, counted).await?;
    counted.start();
    write(kind, &server, &data.entries).await?;
    Ok(Start {
        kind,
        store: store.copy()?,
        entries: data.entries.clone(),
        requests: counted.requests(),
    })
}

/// Stops a server at `point` of the write of `start` in an installation of its own, `name`, and
/// answers what failed afterwards, and how long the announcements stayed unsettled.
async fn stop_at(
    run: Run,
    start: Arc<Start>,
    point: StopPoint,
    name: String,
) -> Result<(Duration, Vec<&'static str>), Failure> {
    let installation = run.installation(&name);
    run.copy(start.store.copy()?, &installation).await?;
    let other = run.server_store(&installation);
    let (mut other, _) = FollowingServer::start(other, run.clock, run.randomness, None).await?;
    let delayed: Arc<dyn ObjectStore> = Arc::new(run.delayed(&installation));
    let store = kept(StoppingStore::new(delayed, point));
    let server = writing_server(&run, store).await?;
    store.start();
    tokio::select! {
        written = write(start.kind, &server, &start.entries) => written?,
        () = store.reached() => {}
    }
    let stopped = run.clock.monotonic();
    let mut failures = Vec::new();
    other.round().await?;
    while !other.is_settled() && run.since(stopped) <= 2 * SETTLED_WITHIN {
        run.clock.sleep(ROUND_EVERY).await;
        other.round().await?;
    }
    let settled = run.since(stopped);
    if !other.is_settled() || settled > SETTLED_WITHIN {
        failures.push("every announcement settled within 60 seconds");
    }
    if !finished(&run, &start, &mut other, &installation).await? {
        failures.push("the write finished by another server");
    }
    other.round().await?;
    if !other.equals_storage(&*installation).await? {
        failures.push("the index equal to one built again");
    }
    if !check_store(&*installation).await?.is_clean() {
        failures.push("no error in the check of the store");
    }
    Ok((settled, failures))
}

/// Finishes the write of `start` through `other`, and by the turns of later days when it cleans.
/// Answers whether it could be finished.
async fn finished(
    run: &Run,
    start: &Start,
    other: &mut FollowingServer,
    installation: &Arc<dyn ObjectStore>,
) -> Result<bool, Failure> {
    if start.kind.cleans() {
        for hours in TURN_HOURS {
            let store = run.server_store(installation);
            let clock = kept(ShiftedClock::new(run.clock, hours));
            CleaningServer::start(store, clock, run.randomness)
                .await?
                .turn()
                .await?;
            // Hours pass between two turns, and a round every 2 seconds (STO-5.3).
            other.round().await?;
        }
        return Ok(true);
    }
    let from = run.clock.monotonic();
    while run.since(from) <= SETTLED_WITHIN {
        if finish(start.kind, &other.library, &start.entries)
            .await
            .is_ok()
        {
            return Ok(true);
        }
        run.clock.sleep(ROUND_EVERY).await;
        other.round().await?;
    }
    Ok(false)
}

/// Runs every point of the write of `start`, `every`-th by `every`-th, many at once.
async fn stop_everywhere(
    run: &Run,
    start: Start,
    every: usize,
    room: &Arc<Semaphore>,
) -> Result<Stopped, Failure> {
    let start = Arc::new(start);
    let mut points = JoinSet::new();
    for (number, point) in StopPoint::every(start.requests)
        .into_iter()
        .enumerate()
        .step_by(every)
    {
        let place = Arc::clone(room)
            .acquire_owned()
            .await
            .map_err(|_| Failure::internal())?;
        let name = format!("stop-{}-{number}", start.kind.name());
        let stop = stop_at(run.clone(), Arc::clone(&start), point, name);
        points.spawn(async move {
            let _place = place;
            (point, stop.await)
        });
    }
    let mut stopped = Stopped::default();
    while let Some(ended) = points.join_next().await {
        let (point, ended) = ended.map_err(|_| Failure::internal())?;
        let (settled, failures) = ended?;
        stopped.points += 1;
        stopped.settled = stopped.settled.max(settled);
        for failure in failures {
            stopped.failures.entry(failure).or_default().push(point);
        }
    }
    Ok(stopped)
}

/// Runs `every_kind`, one point of `every` of each.
async fn measure(run: &Run, every_kind: &[Kind], every: usize) -> Result<Row, Failure> {
    let data = small_data(run).await?;
    let room = Arc::new(Semaphore::new(POINTS_AT_ONCE));
    let mut failures = Vec::new();
    let mut kinds = Vec::with_capacity(every_kind.len());
    let mut settled = Duration::ZERO;
    for kind in every_kind {
        let start = start_of(run, *kind, &data).await?;
        let stopped = stop_everywhere(run, start, every, &room).await?;
        kinds.push(format!("{} {}", kind.name(), stopped.points));
        settled = settled.max(stopped.settled);
        failures.extend(stopped.failures.iter().map(|(failure, points)| {
            let first = points.iter().min().map(|point| format!("{point:?}"));
            format!(
                "{failure} ({}, not at {} points, the first {})",
                kind.name(),
                points.len(),
                first.unwrap_or_default(),
            )
        }));
    }
    let measured = format!(
        "stopped at every point of each kind of write ({}); the last announcement settled after {:.1} s",
        kinds.join(", "),
        settled.as_secs_f64(),
    );
    Ok(Row::new(ROW, measured, failures))
}

/// The row STO-12.10, at one point of `every`: 1 for all of them (STO-12.23).
pub(crate) async fn measure_stops(run: &Run, every: usize) -> Row {
    measure_kinds(run, &Kind::EVERY, every).await
}

/// The row STO-12.10 for the kinds of write `kinds`, at one point of `every`.
pub(crate) async fn measure_kinds(run: &Run, kinds: &[Kind], every: usize) -> Row {
    measure(run, kinds, every)
        .await
        .unwrap_or_else(|failure| Row::unmeasured(ROW, &failure))
}
