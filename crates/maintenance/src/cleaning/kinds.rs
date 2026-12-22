//! What cleaning removes in 0.3.0, kind by kind, each when STO-2.1 says (STO-9.10). What a
//! step names is found by reading the sequences in storage, never from the index (STO-9.1).

use std::collections::BTreeSet;

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::Instant;
use ceyx_storage::sequence::{SequenceName, Step, StepNumber, StepRead, read_step};
use ceyx_storage::store::{ObjectName, ObjectStore};

/// Every name of the store that starts with `prefix`.
///
/// # Errors
///
/// The failure of the store.
pub(super) async fn names_under(
    store: &dyn ObjectStore,
    prefix: &str,
) -> Result<Vec<ObjectName>, Failure> {
    store.list(prefix).await
}

/// The sequences of the step objects under `prefix`: each name without its last two parts,
/// the block and the number (STO-3.5).
///
/// # Errors
///
/// The failure of the store.
pub(super) async fn sequences_under(
    store: &dyn ObjectStore,
    prefix: &str,
) -> Result<BTreeSet<SequenceName>, Failure> {
    let mut sequences = BTreeSet::new();
    for name in store.list(prefix).await? {
        let mut parts = name.as_str().rsplitn(3, '/');
        let (Some(_), Some(_), Some(sequence)) = (parts.next(), parts.next(), parts.next()) else {
            continue;
        };
        if let Ok(sequence) = SequenceName::new(sequence) {
            sequences.insert(sequence);
        }
    }
    Ok(sequences)
}

/// Every step object of `sequence`.
///
/// # Errors
///
/// The failure of the store.
pub(super) async fn objects_of(
    store: &dyn ObjectStore,
    sequence: &SequenceName,
) -> Result<Vec<ObjectName>, Failure> {
    let listed = store.list(&sequence.list_prefix()).await?;
    Ok(listed
        .into_iter()
        .filter(|name| sequence.step_number_of(name).is_some())
        .collect())
}

/// The steps of `sequence` the store lists, in the order of their numbers: cleaning removes the
/// first steps of some sequences, whose first listed step is then their start (STO-11.13).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step is damaged; the failure of the store.
pub(super) async fn steps_of(
    store: &dyn ObjectStore,
    sequence: &SequenceName,
) -> Result<Vec<Step>, Failure> {
    let mut numbers: Vec<StepNumber> = objects_of(store, sequence)
        .await?
        .iter()
        .filter_map(|name| sequence.step_number_of(name))
        .collect();
    numbers.sort_unstable();
    let mut steps = Vec::with_capacity(numbers.len());
    for number in numbers {
        if let StepRead::Found(step) = read_step(store, sequence, number).await? {
            steps.push(step);
        }
    }
    Ok(steps)
}

/// The instant `instant` writes, or `None` when it is not of the form of CON-1.12.
pub(super) fn wall_time_of(instant: &Instant) -> Option<WallTime> {
    let text = instant.as_str();
    let days = crate::calendar::civil_days(text.get(..10)?)?;
    let number = |range: std::ops::Range<usize>| text.get(range)?.parse::<i128>().ok();
    let seconds = number(11..13)? * 3_600 + number(14..16)? * 60 + number(17..19)?;
    let digits = text.get(20..text.len().checked_sub(1)?).unwrap_or_default();
    let fraction = if digits.is_empty() {
        0
    } else {
        digits.parse::<i128>().ok()? * 10_i128.pow(9 - u32::try_from(digits.len()).ok()?)
    };
    Some(WallTime::from_unix_nanoseconds(
        (i128::from(days) * 86_400 + seconds) * 1_000_000_000 + fraction,
    ))
}

/// Whether `instant` is more than `age` before `now`.
pub(super) fn older_than(instant: &Instant, now: WallTime, age: std::time::Duration) -> bool {
    let Ok(age) = i128::try_from(age.as_nanos()) else {
        return false;
    };
    wall_time_of(instant).is_some_and(|at| at.unix_nanoseconds() + age < now.unix_nanoseconds())
}
