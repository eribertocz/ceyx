//! The other kinds cleaning removes in 0.3.0 (STO-9.10 items 2, 4, 6 and 7): activity records
//! past their keeping time, as whole days (STO-8.5); feeds and the registry covered by a
//! snapshot plus their keeping, and snapshots older than the last 3 after 24 hours (STO-5.5);
//! sessions ended more than one day ago with their renewal claims, and sign-in attempts older
//! than 10 minutes plus one day (SGN-3.2); and its own work: steps of the work sequences and
//! condemned lists older than 30 days, and proof objects older than 24 hours.

use std::collections::BTreeSet;
use std::time::Duration;

use ceyx_activity_log::day::{KeepingTime, expired_days};
use ceyx_clock_and_randomness::{Clock, WallTime};
use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, read_document,
};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    SnapshotDocument, read_activity_joined, read_snapshot, read_work_step,
};
use ceyx_index::session::SessionState;
use ceyx_storage::sequence::read_content;
use ceyx_storage::sequence::{ContentName, SequenceName, Step, StepNumber};
use ceyx_storage::session::{SealedRead, SealedSteps};
use ceyx_storage::store::ReadOutcome;
use ceyx_storage::store::{ObjectName, ObjectStore};
use ceyx_text::normalization::is_nfc;

use super::kinds::{names_under, objects_of, older_than, sequences_under, steps_of};
use crate::turn::body_of;

/// The sequence of the servers (STO-2.3).
const REGISTRY: &str = "registry";

/// One day.
const DAY: Duration = Duration::from_hours(24);

/// The age after which an ended session goes: one day (STO-9.10 item 6).
const SESSION_AGE: Duration = DAY;

/// The age after which a sign-in attempt goes: 10 minutes plus one day (SGN-3.2).
const ATTEMPT_AGE: Duration = Duration::from_mins(24 * 60 + 10);

/// The age after which the steps of a work sequence and the condemned lists go: 30 days.
const WORK_AGE: Duration = Duration::from_hours(30 * 24);

/// The age after which a proof object goes: 24 hours.
const PROOF_AGE: Duration = DAY;

/// The snapshots kept, the newest (STO-5.5).
const KEPT_SNAPSHOTS: usize = 3;

/// The most bytes of a snapshot: 8 MB (CON-54.5).
const MOST_SNAPSHOT_BYTES: u64 = 8_000_000;

/// The greatest depth of a snapshot (CON-54.5).
const DEEPEST_SNAPSHOT: u32 = 4;

/// The age after which a snapshot beyond the last 3 goes: 24 hours (STO-5.5).
const SNAPSHOT_AGE: Duration = DAY;

/// The names of the days past their keeping of `days` on the clock `clock`, with the parts of
/// each joined day, which hold its records (STO-8.5).
///
/// # Errors
///
/// The failures of [`expired_days`]; `CYX_STO_CORRUPT` when a joined day is damaged.
pub(super) async fn expired_activity(
    store: &dyn ObjectStore,
    clock: &dyn Clock,
    days: u32,
) -> Result<BTreeSet<ObjectName>, Failure> {
    let keeping = KeepingTime::new(days).ok_or_else(Failure::internal)?;
    let mut names = BTreeSet::new();
    for day in expired_days(store, clock, keeping).await? {
        let joined = SequenceName::new(&format!("activity/{}/joined", day.day))?;
        for step in steps_of(store, &joined).await? {
            for part in parts_named(&step) {
                names.insert(part.object_name()?);
            }
        }
        names.extend(day.names);
    }
    Ok(names)
}

/// The sessions ended more than a day before `now`, with their renewal claims, and the sign-in
/// attempts older than 10 minutes plus a day.
///
/// # Errors
///
/// The failure of the store.
pub(super) async fn sealed_past(
    sealed: &SealedSteps<'_>,
    now: WallTime,
) -> Result<BTreeSet<ObjectName>, Failure> {
    let store = sealed.store;
    let mut found = BTreeSet::new();
    for sequence in sequences_under(store, "sessions/").await? {
        let ended = match sealed.end(&sequence, None).await? {
            SealedRead::Found(step) => {
                matches!(SessionState::of(&step), SessionState::Ended)
                    && older_than(&step.document().at, now, SESSION_AGE)
            }
            SealedRead::NotOpened | SealedRead::Absent => false,
        };
        if ended {
            found.extend(objects_of(store, &sequence).await?);
            let digits = sequence.as_str().trim_start_matches("sessions/");
            found.extend(names_under(store, &format!("renewal_claims/{digits}/")).await?);
        }
    }
    for sequence in sequences_under(store, "sign_in_attempts/").await? {
        let started = match sealed.read(&sequence, StepNumber::FIRST).await? {
            SealedRead::Found(step) => older_than(&step.document().at, now, ATTEMPT_AGE),
            SealedRead::NotOpened | SealedRead::Absent => false,
        };
        if started {
            found.extend(objects_of(store, &sequence).await?);
        }
    }
    Ok(found)
}

/// The steps of the work sequences older than 30 days but the last of each, the condemned
/// lists only they name, and the proof objects older than 24 hours.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step is damaged; the failure of the store.
pub(super) async fn own_work(
    store: &dyn ObjectStore,
    now: WallTime,
) -> Result<BTreeSet<ObjectName>, Failure> {
    let mut found = BTreeSet::new();
    for work in ["cleaning", "day_close", "verification"] {
        let sequence = SequenceName::new(&format!("work/{work}"))?;
        let steps = steps_of(store, &sequence).await?;
        let last = steps.last().map(Step::number);
        let mut lists = BTreeSet::new();
        let mut kept = BTreeSet::new();
        for step in &steps {
            let goes =
                Some(step.number()) != last && older_than(&step.document().at, now, WORK_AGE);
            let named = condemned_named(step)
                .map(|list| list.object_name())
                .transpose()?;
            if goes {
                found.insert(sequence.step_object(step.number())?);
                lists.extend(named);
            } else {
                kept.extend(named);
            }
        }
        found.extend(lists.difference(&kept).cloned());
    }
    for name in names_under(store, "proof/").await? {
        if proof_time(&name).is_some_and(|at| at + nanoseconds(PROOF_AGE) < now.unix_nanoseconds())
        {
            found.insert(name);
        }
    }
    Ok(found)
}

/// The snapshots older than the last 3 after 24 hours, their steps and the parts no snapshot
/// kept names too, and the steps of the feeds and of the registry a snapshot older than `keep_feeds` covers (STO-5.5).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step or a snapshot is damaged; the failure of the store.
pub(super) async fn covered_by_snapshots(
    store: &dyn ObjectStore,
    now: WallTime,
    keep_feeds: Duration,
) -> Result<BTreeSet<ObjectName>, Failure> {
    let sequence = SequenceName::new("work/snapshots")?;
    let steps = steps_of(store, &sequence).await?;
    let mut found = BTreeSet::new();
    let mut old = BTreeSet::new();
    let mut kept = BTreeSet::new();
    let older = steps.len().saturating_sub(KEPT_SNAPSHOTS);
    for (index, step) in steps.iter().enumerate() {
        let named = match snapshot_named(step) {
            Some(snapshot) => snapshot_objects(store, &snapshot).await?,
            None => Vec::new(),
        };
        if index < older && older_than(&step.document().at, now, SNAPSHOT_AGE) {
            found.insert(sequence.step_object(step.number())?);
            old.extend(named);
        } else {
            kept.extend(named);
        }
    }
    found.extend(old.difference(&kept).cloned());
    let covering = steps
        .iter()
        .rev()
        .find(|step| older_than(&step.document().at, now, keep_feeds));
    if let Some(snapshot) = covering.and_then(snapshot_named) {
        found.extend(covered_steps(store, &snapshot).await?);
    }
    Ok(found)
}

/// The snapshot a step of `work/snapshots` names.
fn snapshot_named(step: &Step) -> Option<ContentName> {
    let document =
        body_of(step, ContractName::WorkStep).and_then(|read| read_work_step(&read).ok())?;
    let written = document.snapshot?;
    content_of(&written.sha256, written.generation.get())
}

/// The condemned list a step of `work/cleaning` names.
fn condemned_named(step: &Step) -> Option<ContentName> {
    let document =
        body_of(step, ContractName::WorkStep).and_then(|read| read_work_step(&read).ok())?;
    let written = document.condemned?;
    content_of(&written.sha256, written.generation.get())
}

/// The parts the joined day of `step` names.
fn parts_named(step: &Step) -> Vec<ContentName> {
    body_of(step, ContractName::ActivityJoined)
        .and_then(|read| read_activity_joined(&read).ok())
        .map(|joined| joined.parts)
        .unwrap_or_default()
        .iter()
        .filter_map(|part| content_of(&part.sha256, part.generation.get()))
        .collect()
}

/// The content name of the digits `sha256` and `generation`.
fn content_of(sha256: &str, generation: i64) -> Option<ContentName> {
    let mut digest = [0_u8; 32];
    for (index, byte) in digest.iter_mut().enumerate() {
        *byte = u8::from_str_radix(sha256.get(index * 2..index * 2 + 2)?, 16).ok()?;
    }
    ContentName::new(digest, u32::try_from(generation).ok()?).ok()
}

/// The object of `snapshot` and of each of its parts.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the snapshot is damaged; the failure of the store.
async fn snapshot_objects(
    store: &dyn ObjectStore,
    snapshot: &ContentName,
) -> Result<Vec<ObjectName>, Failure> {
    let mut objects = vec![snapshot.object_name()?];
    if let Some(document) = read_snapshot_document(store, snapshot).await? {
        for part in &document.parts {
            if let Some(name) = content_of(&part.content.sha256, part.content.generation.get()) {
                objects.push(name.object_name()?);
            }
        }
    }
    Ok(objects)
}

/// The steps of the feeds and of the registry `snapshot` covers: those at or before its
/// positions, but the last step of the registry, from whose number the next server goes on
/// (STO-9.10).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the snapshot is damaged; the failure of the store.
async fn covered_steps(
    store: &dyn ObjectStore,
    snapshot: &ContentName,
) -> Result<Vec<ObjectName>, Failure> {
    let Some(document) = read_snapshot_document(store, snapshot).await? else {
        return Ok(Vec::new());
    };
    let mut covered = Vec::new();
    let mut positions: Vec<(SequenceName, i64)> =
        vec![(SequenceName::new(REGISTRY)?, document.registry.get())];
    for feed in &document.feeds {
        positions.push((
            SequenceName::new(&format!("feeds/{}", feed.server.as_str()))?,
            feed.number.get(),
        ));
    }
    for (sequence, position) in positions {
        let names = objects_of(store, &sequence).await?;
        let number_of = |name: &ObjectName| sequence.step_number_of(name).map(StepNumber::get);
        let last = names
            .iter()
            .filter_map(&number_of)
            .max()
            .filter(|_| sequence.as_str() == REGISTRY);
        covered.extend(names.into_iter().filter(|name| {
            number_of(name).is_some_and(|number| {
                Some(number) != last && i64::try_from(number).is_ok_and(|number| number <= position)
            })
        }));
    }
    Ok(covered)
}

/// The nanoseconds of `duration`.
fn nanoseconds(duration: Duration) -> i128 {
    i128::try_from(duration.as_nanos()).unwrap_or(i128::MAX)
}

/// When the proof object `name` was written: the time of its version 7 identifier.
fn proof_time(name: &ObjectName) -> Option<i128> {
    let digits = name.as_str().strip_prefix("proof/")?.get(..12)?;
    let milliseconds = i128::from_str_radix(digits, 16).ok()?;
    Some(milliseconds * 1_000_000)
}

/// The `ceyx.snapshot` of `snapshot`, or `None` when it is absent.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when it is damaged; the failure of the store.
async fn read_snapshot_document(
    store: &dyn ObjectStore,
    snapshot: &ContentName,
) -> Result<Option<SnapshotDocument>, Failure> {
    let ReadOutcome::Found(bytes) = read_content(store, snapshot, MOST_SNAPSHOT_BYTES).await?
    else {
        return Ok(None);
    };
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(MOST_SNAPSHOT_BYTES).ok_or_else(Failure::internal)?,
        depth: MaxDepth::new(DEEPEST_SNAPSHOT).ok_or_else(Failure::internal)?,
    };
    let versions = [ContractVersion::parse("1.0.0").ok_or_else(Failure::internal)?];
    let corrupt = || Failure::new(ErrorCode::STO_CORRUPT);
    let read = read_document(&bytes, ContractName::Snapshot, &versions, limits, &is_nfc)
        .map_err(|_| corrupt())?;
    read_snapshot(&read).map(Some).map_err(|_| corrupt())
}
