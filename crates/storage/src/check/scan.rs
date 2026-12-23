//! Reading a whole store: its contents and its sequences (STO-11.1, STO-11.13).

use std::collections::BTreeMap;

use ceyx_contracts::error::Failure;

use super::names::Listing;
use super::report::StoreReport;
use crate::sequence::{
    ContentName, SequenceName, Step, StepNumber, StepRead, first_gap, named_contents, read_content,
    read_step,
};
use crate::session::{LONGEST_SEALED_STEP, SHORTEST_SEALED_STEP, is_sealed};
use crate::store::{ObjectName, ObjectStore, ReadOutcome, corrupt};

/// The prefixes of the sequences that cleaning removes whole without a last step that says so:
/// the days of the activity log, the sessions with their renewal claims, and the sign-in
/// attempts (STO-9.10 items 2 and 6).
const REMOVED_WHOLE: [&str; 4] = [
    "activity/",
    "sessions/",
    "renewal_claims/",
    "sign_in_attempts/",
];

/// What reading a content object found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ContentHealth {
    /// It matches its name.
    Verified,
    /// It does not match its name.
    Damaged,
}

/// Checks the whole of `store` (STO-11.1, STO-11.13): every name is listed and sorted; every
/// content object is read and verified against its name; the steps of every sequence are read
/// from their start in the order of their numbers. A step is unusable when it is a gap
/// ([`first_gap`]), damaged (CON-37.3), or names content that is absent or damaged; the first
/// unusable step of a sequence and every listed step after it are dropped. A step of a sealed
/// sequence (STO-7.6) is never opened: it is damaged only when shorter than 37 or longer than
/// 5 000 036 bytes, and it names no content (STO-11.19); no key is held. Proof objects and
/// other names are not read. Nothing is created, written or deleted.
///
/// Servers may write and clean `store` meanwhile (STO-11.1): content named but not listed is
/// read before its step is judged, and a sequence that changed since it was listed is listed and
/// judged again before one of its steps is dropped.
///
/// # Errors
///
/// The failure of the store, other than a damaged object: `CYX_STO_UNAVAILABLE` when it cannot
/// be read.
pub async fn check_store(store: &dyn ObjectStore) -> Result<StoreReport, Failure> {
    let listing = Listing::of(store.list("").await?);
    let mut health = verify_contents(store, &listing.contents).await?;
    let mut dropped = Vec::new();
    for (sequence, numbers) in listing.sequences {
        dropped.extend(dropped_steps(store, &sequence, numbers, &mut health).await?);
    }
    let damaged = health
        .iter()
        .filter(|(_, health)| **health == ContentHealth::Damaged)
        .map(|(name, _)| name.clone())
        .collect();
    Ok(StoreReport::new(damaged, dropped))
}

/// What reading each of `contents` found, by object name. A content listed but absent when
/// read is left out: it is absent.
async fn verify_contents(
    store: &dyn ObjectStore,
    contents: &BTreeMap<ObjectName, ContentName>,
) -> Result<BTreeMap<ObjectName, ContentHealth>, Failure> {
    let mut health = BTreeMap::new();
    for (object, name) in contents {
        if let Some(found) = verify_content(store, name).await? {
            health.insert(object.clone(), found);
        }
    }
    Ok(health)
}

/// What reading the content `name` finds, or `None` when it is absent.
async fn verify_content(
    store: &dyn ObjectStore,
    name: &ContentName,
) -> Result<Option<ContentHealth>, Failure> {
    match read_content(store, name, u64::MAX).await {
        Ok(ReadOutcome::Found(_)) => Ok(Some(ContentHealth::Verified)),
        Ok(ReadOutcome::Absent) => Ok(None),
        Err(failure) if failure == corrupt() => Ok(Some(ContentHealth::Damaged)),
        Err(failure) => Err(failure),
    }
}

/// The object names of the steps of `sequence` a restore would drop: its first unusable step
/// and every one of `numbers`, its listed steps in increasing order, after it.
///
/// Before a step is dropped the sequence is listed again: when a step listed before is gone, or
/// one that was missed is there, it is judged again as it is now. Cleaning deletes the steps of
/// a sequence in the order of their numbers, and before the content they name (STO-9.10), so
/// what it removed since the first list is seen in the next one.
async fn dropped_steps(
    store: &dyn ObjectStore,
    sequence: &SequenceName,
    mut numbers: Vec<StepNumber>,
    health: &mut BTreeMap<ObjectName, ContentHealth>,
) -> Result<Vec<ObjectName>, Failure> {
    let mut being_removed = false;
    while let Some(last) = numbers.last().copied() {
        let gap = |step: Option<&Step>| {
            if being_removed {
                hole_in(&numbers)
            } else {
                first_gap(sequence, &numbers, step)
            }
        };
        let Some(unusable) = first_unusable(store, sequence, &numbers, gap, health).await? else {
            return Ok(Vec::new());
        };
        let listing = Listing::of(store.list(&sequence.list_prefix()).await?);
        let now = listing.sequences.get(sequence).cloned().unwrap_or_default();
        if now
            .iter()
            .take_while(|number| **number <= last)
            .eq(&numbers)
        {
            return numbers
                .iter()
                .filter(|number| **number >= unusable)
                .map(|number| sequence.step_object(*number))
                .collect();
        }
        being_removed |= is_removed_whole(sequence) && now.first() > numbers.first();
        numbers = now;
    }
    Ok(Vec::new())
}

/// Whether cleaning removes `sequence` whole without a last step that says so (STO-9.10 items 2
/// and 6): while it does, the first step left is the start of the sequence.
fn is_removed_whole(sequence: &SequenceName) -> bool {
    REMOVED_WHOLE
        .iter()
        .any(|prefix| sequence.as_str().starts_with(prefix))
}

/// The first number absent between two of `numbers`, in increasing order.
fn hole_in(numbers: &[StepNumber]) -> Option<StepNumber> {
    numbers.windows(2).find_map(|pair| {
        let next = pair.first()?.next();
        (next != pair.last().copied()).then_some(next).flatten()
    })
}

/// The first unusable step of `sequence`, whose listed steps are `numbers`, in increasing order,
/// or `None` when every one is usable (STO-11.13). `gap` gives their first gap from the last of
/// them, when it is read.
async fn first_unusable(
    store: &dyn ObjectStore,
    sequence: &SequenceName,
    numbers: &[StepNumber],
    gap: impl Fn(Option<&Step>) -> Option<StepNumber>,
    health: &mut BTreeMap<ObjectName, ContentHealth>,
) -> Result<Option<StepNumber>, Failure> {
    let sealed = is_sealed(sequence);
    let last = match numbers.last() {
        Some(last) if !sealed => whole_step(store, sequence, *last).await?,
        _ => None,
    };
    let gap = gap(last.as_ref());
    for number in numbers {
        if gap.is_some_and(|gap| gap < *number) {
            return Ok(gap);
        }
        let usable = if sealed {
            sealed_step_usable(store, sequence, *number).await?
        } else {
            step_usable(store, sequence, *number, health).await?
        };
        if !usable {
            return Ok(Some(*number));
        }
    }
    Ok(None)
}

/// Step `number` of `sequence`, or `None` when it is absent or damaged (CON-37.3).
async fn whole_step(
    store: &dyn ObjectStore,
    sequence: &SequenceName,
    number: StepNumber,
) -> Result<Option<Step>, Failure> {
    match read_step(store, sequence, number).await {
        Ok(StepRead::Found(step)) => Ok(Some(step)),
        Ok(StepRead::Absent) => Ok(None),
        Err(failure) if failure == corrupt() => Ok(None),
        Err(failure) => Err(failure),
    }
}

/// Whether step `number` of `sequence` is usable (STO-11.13): present, not damaged
/// (CON-37.3), and naming no content, or verified content only. Content that `health` does not
/// hold is read, and what is found is added to it: it may be written since the store was listed.
async fn step_usable(
    store: &dyn ObjectStore,
    sequence: &SequenceName,
    number: StepNumber,
    health: &mut BTreeMap<ObjectName, ContentHealth>,
) -> Result<bool, Failure> {
    let Some(step) = whole_step(store, sequence, number).await? else {
        return Ok(false);
    };
    for content in named_contents(store, &step).await? {
        let object = content.object_name()?;
        if !health.contains_key(&object)
            && let Some(found) = verify_content(store, &content).await?
        {
            health.insert(object.clone(), found);
        }
        if health.get(&object) != Some(&ContentHealth::Verified) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Whether step `number` of the sealed `sequence` is usable (STO-11.19): present and of 37 to
/// 5 000 036 bytes. It is never opened, and it names no content.
async fn sealed_step_usable(
    store: &dyn ObjectStore,
    sequence: &SequenceName,
    number: StepNumber,
) -> Result<bool, Failure> {
    match store
        .read(&sequence.step_object(number)?, LONGEST_SEALED_STEP)
        .await
    {
        Ok(ReadOutcome::Found(bytes)) => Ok(u64::try_from(bytes.len())
            .is_ok_and(|length| (SHORTEST_SEALED_STEP..=LONGEST_SEALED_STEP).contains(&length))),
        Ok(ReadOutcome::Absent) => Ok(false),
        Err(failure) if failure == corrupt() => Ok(false),
        Err(failure) => Err(failure),
    }
}
