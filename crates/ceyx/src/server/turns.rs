//! The turns of Maintenance of this server (STO-7.4, CON-53.3, CON-53.4), once its index is
//! loaded: a day of the activity log closed (STO-8.3), a snapshot of the index (STO-5.5), a
//! step of cleaning with the record of the activity records it removed (STO-9.3, CON-15.8) and
//! the monthly verification (STO-11.6). Every turn is taken by the step it creates, so any
//! number of servers may try. A turn that fails is tried again; its code goes to the log. Each
//! turn this server took, or that failed, is counted with its time (ADM-6.11).

use std::future::Future;
use std::time::Duration;

use ceyx_clock_and_randomness::Clock;
use ceyx_commands::RemovedDays;
use ceyx_contracts::error::Failure;
use ceyx_http_server::CURRENT_VERSION;
use ceyx_index::snapshot::{IndexToSnapshot, Readiness};
use ceyx_maintenance::cleaning::{Cleaned, CleaningInputs};
use ceyx_maintenance::{CleaningBy, DayClosed, Snapshotted, Turns, Verified};
use ceyx_storage::bundle::parse_version;
use ceyx_storage::work::{CleaningDue, Work, cleaning_due, read_work, snapshots_due};
use ceyx_telemetry::{MaintenanceWork, Metrics, Outcome};

use super::handlers::ServerPorts;
use super::shared::Shared;

/// How often the turns are looked at: each is due by its own time (CON-53.4).
const TURNS_EVERY: Duration = Duration::from_secs(30);

/// Takes the turns that are due, until `shared` is stopping.
pub(crate) async fn take_turns(shared: &'static Shared) {
    while !shared.is_stopping() {
        if shared.library.start.readiness() == Ok(Readiness::Ready) {
            turns_once(shared).await;
        }
        shared.pause(TURNS_EVERY).await;
    }
}

/// Each turn once, in order; one that fails does not stop the others. None is taken while the
/// server is read-only: every one of them writes (ADM-6.6).
pub(super) async fn turns_once(shared: &'static Shared) {
    let Some(feed) = *shared.feed.read().await else {
        return;
    };
    if shared.proving.is_read_only() {
        return;
    }
    let library = &shared.library;
    let ports = ServerPorts(shared);
    let turns = Turns {
        writer: &library.writer,
        feed,
        condemned: &ports,
        settings: library.settings.turns,
    };
    let (clock, metrics) = (shared.clock, &shared.metrics);
    let close = close_day(shared, &turns);
    counted(clock, metrics, MaintenanceWork::DayClose, close).await;
    let snapshot = snapshot(shared, &turns);
    counted(clock, metrics, MaintenanceWork::Snapshots, snapshot).await;
    let clean = clean(shared, &turns);
    counted(clock, metrics, MaintenanceWork::Cleaning, clean).await;
    let verify = async {
        let verified = turns.verification_turn().await?;
        Ok(matches!(verified, Verified::Done(_)))
    };
    counted(clock, metrics, MaintenanceWork::Verification, verify).await;
}

/// The turn of the day close, and whether this server took it; the day closed is counted.
///
/// # Errors
///
/// The failures of storage, of signing and of the feed.
async fn close_day(shared: &Shared, turns: &Turns<'_, '_>) -> Result<bool, Failure> {
    let closed = turns.day_close_turn(&shared.library.signing).await?;
    let took = matches!(closed, DayClosed::Closed(_));
    if took {
        shared.metrics.activity_day_closed();
    }
    Ok(took)
}

/// Runs `turn`, which answers whether this server took it, and counts it with its time when it
/// did or when it failed (ADM-6.11); the code of a failure goes to the log. A look that found nothing due is
/// no turn.
pub(super) async fn counted(
    clock: &dyn Clock,
    metrics: &Metrics,
    work: MaintenanceWork,
    turn: impl Future<Output = Result<bool, Failure>>,
) {
    let started = clock.monotonic();
    let outcome = match turn.await {
        Ok(false) => return,
        Ok(true) => Outcome::Ok,
        Err(failure) => {
            let work = work.name();
            tracing::warn!(event = "turn_failed", work, code = failure.code_text());
            Outcome::Error(failure.class())
        }
    };
    let passed = clock.monotonic().duration_since(started);
    let seconds = passed.unwrap_or_default().as_secs_f64();
    metrics.maintenance_turn_done(work, outcome, seconds);
}

/// The turn of snapshots, and whether this server took it: the index is read out only when one
/// is due (STO-5.5).
///
/// # Errors
///
/// The failures of storage and of the feed.
async fn snapshot(shared: &Shared, turns: &Turns<'_, '_>) -> Result<bool, Failure> {
    let library = &shared.library;
    let records = library.following.records_after();
    let held = read_work(shared.store, Work::Snapshots).await?;
    let settings = &turns.settings;
    if !snapshots_due(
        shared.clock,
        &held,
        settings.snapshot_every,
        records,
        settings.snapshot_records,
    )? {
        return Ok(false);
    }
    let Some((positions, sessions)) = library.following.for_snapshot(&shared.index)? else {
        return Ok(false);
    };
    let source = IndexToSnapshot::new(&library.index, sessions, positions);
    let snapshotted = turns.snapshots_turn(&source, records).await?;
    Ok(snapshotted == Snapshotted::Written)
}

/// The turn of cleaning, and the record of the activity records it removed (CON-15.8); the days
/// past their time are listed only when a step is due. It answers whether this server took it.
///
/// # Errors
///
/// The failures of storage and of the feed; `CYX_ACT_UNAVAILABLE` when the record cannot be
/// written.
async fn clean(shared: &Shared, turns: &Turns<'_, '_>) -> Result<bool, Failure> {
    let settings = &turns.settings;
    if settings.cleaning == CleaningBy::Command {
        return Ok(false);
    }
    let (store, clock) = (shared.store, shared.clock);
    let held = read_work(store, Work::Cleaning).await?;
    let due = cleaning_due(
        store,
        clock,
        &held,
        settings.removal_wait,
        settings.cleaning_every,
    )
    .await?;
    if due == CleaningDue::NotYet {
        return Ok(false);
    }
    let days = RemovedDays::before(store, clock, settings.keep_activity_days).await?;
    let mut alive = vec![CURRENT_VERSION];
    alive.extend(
        shared
            .library
            .following
            .alive()
            .iter()
            .filter_map(|server| parse_version(server.version.as_str())),
    );
    let inputs = CleaningInputs {
        alive: &alive,
        sealed: &shared.sealed_steps(),
        forms: &shared.library.forms,
        levels: shared.library.settings.levels,
    };
    let cleaned = turns.cleaning_turn(inputs).await?;
    if let Cleaned::Deleted(_) = cleaned {
        let removed = days.removed(store).await?;
        if removed > 0 {
            shared.recorder.records_removed(removed).await?;
        }
    }
    Ok(matches!(
        cleaned,
        Cleaned::Condemned(_) | Cleaned::Deleted(_)
    ))
}
