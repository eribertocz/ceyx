//! The turns of Maintenance of this server (STO-7.4, CON-53.3, CON-53.4), once its index is
//! loaded: a day of the activity log closed (STO-8.3), a snapshot of the index (STO-5.5), a
//! step of cleaning with the record of the activity records it removed (STO-9.3, CON-15.8) and
//! the monthly verification (STO-11.6). Every turn is taken by the step it creates, so any
//! number of servers may try. A turn that fails is tried again; its code goes to the log.

use std::time::Duration;

use ceyx_commands::RemovedDays;
use ceyx_contracts::error::Failure;
use ceyx_http_server::CURRENT_VERSION;
use ceyx_index::snapshot::{IndexToSnapshot, Readiness};
use ceyx_maintenance::cleaning::{Cleaned, CleaningInputs};
use ceyx_maintenance::{CleaningBy, Turns};
use ceyx_storage::bundle::parse_version;
use ceyx_storage::work::{CleaningDue, Work, cleaning_due, read_work, snapshots_due};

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
        shared.clock.sleep(TURNS_EVERY).await;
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
    let closed = turns.day_close_turn(&library.signing).await;
    log_failure("day_close", &closed);
    log_failure("snapshots", &snapshot(shared, &turns).await);
    log_failure("cleaning", &clean(shared, &turns).await);
    log_failure("verification", &turns.verification_turn().await);
}

/// Writes in the log the code of the failure of the turn `work`, if it failed.
fn log_failure<Answer>(work: &'static str, outcome: &Result<Answer, Failure>) {
    if let Err(failure) = outcome {
        tracing::warn!(event = "turn_failed", work, code = failure.code_text());
    }
}

/// The turn of snapshots: the index is read out only when one is due (STO-5.5).
///
/// # Errors
///
/// The failures of storage and of the feed.
async fn snapshot(shared: &Shared, turns: &Turns<'_, '_>) -> Result<(), Failure> {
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
        return Ok(());
    }
    let Some((positions, sessions)) = library.following.for_snapshot(&shared.index)? else {
        return Ok(());
    };
    let source = IndexToSnapshot::new(&library.index, sessions, positions);
    turns.snapshots_turn(&source, records).await.map(|_| ())
}

/// The turn of cleaning, and the record of the activity records it removed (CON-15.8); the days
/// past their time are listed only when a step is due.
///
/// # Errors
///
/// The failures of storage and of the feed; `CYX_ACT_UNAVAILABLE` when the record cannot be
/// written.
async fn clean(shared: &Shared, turns: &Turns<'_, '_>) -> Result<(), Failure> {
    let settings = &turns.settings;
    if settings.cleaning == CleaningBy::Command {
        return Ok(());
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
        return Ok(());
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
    if let Cleaned::Deleted(_) = turns.cleaning_turn(inputs).await? {
        let removed = days.removed(store).await?;
        if removed > 0 {
            shared.recorder.records_removed(removed).await?;
        }
    }
    Ok(())
}
