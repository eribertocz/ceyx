//! The browser application of a version, 30 days after the last server of that version
//! stopped (STO-9.10 item 5, STO-11.7, CON-59.3). The `condemn` turn gives `last_seen`, the
//! instant on its clock, to a version without it that has no server alive, and leaves out a
//! version whose `last_seen` is older than `keep.browser_bundles`, in the next step of
//! `bundles`. The files of a version left out, and the steps of `bundles` that name it, are
//! named by no kept step and are condemned, but what a version kept also names.

use std::collections::BTreeSet;
use std::time::Duration;

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::Instant;
use ceyx_storage::bundle::{
    BUNDLES_SEQUENCE, StoredVersion, Version, read_bundles, read_files, versions_at, write_bundles,
};
use ceyx_storage::sequence::{SequenceName, StepWriter, state_of};
use ceyx_storage::store::{ObjectName, ObjectStore};

use super::kinds::{older_than, steps_of};

/// Gives `last_seen` at `now` to each version of `bundles` without it and without a server of
/// `alive`, and leaves out each version whose `last_seen` is older than `keep`; writes the next
/// step when that changes the list (CON-59.3). It answers whether a step was written.
///
/// # Errors
///
/// The failures of the store and of [`StepWriter::write`].
pub(super) async fn update_bundles(
    writer: &StepWriter<'_>,
    alive: &[Version],
    now: WallTime,
    keep: Duration,
) -> Result<bool, Failure> {
    let held = read_bundles(writer.store).await?;
    let instant = now
        .rfc3339()
        .and_then(|text| Instant::parse(&text))
        .ok_or_else(Failure::internal)?;
    let next: Vec<StoredVersion> = held
        .versions()
        .iter()
        .filter(|stored| {
            stored
                .last_seen
                .as_ref()
                .is_none_or(|seen| !older_than(seen, now, keep))
        })
        .map(|stored| {
            let mut kept = stored.clone();
            if kept.last_seen.is_none() && !alive.contains(&kept.version) {
                kept.last_seen = Some(instant.clone());
            }
            kept
        })
        .collect();
    if next == held.versions() || next.is_empty() {
        return Ok(false);
    }
    Ok(write_bundles(writer, &held, &next).await?.is_some())
}

/// The files of each version an older step of `bundles` names and its last state does not,
/// but what a version of the last state also names, with those older steps.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step or a list of files is damaged; the failure of the store.
pub(super) async fn left_out(store: &dyn ObjectStore) -> Result<BTreeSet<ObjectName>, Failure> {
    let held = read_bundles(store).await?;
    let kept: Vec<&StoredVersion> = held.versions().iter().collect();
    let mut protected = BTreeSet::new();
    for stored in &kept {
        protected.extend(version_objects(store, stored).await?);
    }
    let sequence = SequenceName::new(BUNDLES_SEQUENCE)?;
    let mut found = BTreeSet::new();
    let last = held.last().map(ceyx_storage::sequence::Step::number);
    for step in steps_of(store, &sequence).await? {
        if Some(step.number()) == last {
            continue;
        }
        let Some(state) = state_of(store, Some(step.clone())).await? else {
            continue;
        };
        let older = versions_at(&state)?;
        let gone: Vec<&StoredVersion> = older
            .iter()
            .filter(|stored| !kept.iter().any(|kept| kept.version == stored.version))
            .collect();
        if gone.is_empty() {
            continue;
        }
        found.insert(sequence.step_object(step.number())?);
        for stored in gone {
            found.extend(version_objects(store, stored).await?);
        }
    }
    Ok(found.difference(&protected).cloned().collect())
}

/// The objects of the files of `stored` and of its list of files.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the list is damaged; the failure of the store.
async fn version_objects(
    store: &dyn ObjectStore,
    stored: &StoredVersion,
) -> Result<BTreeSet<ObjectName>, Failure> {
    let mut objects = BTreeSet::from([stored.files.object_name()?]);
    if let Ok(files) = read_files(store, &stored.version, &stored.files).await {
        for file in files {
            objects.insert(file.content.object_name()?);
        }
    }
    Ok(objects)
}
