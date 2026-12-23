//! The joined day (STO-8.2, CON-57, CON-58): the records of every closed chain of a day, in the
//! order of `at` and then of `record_id`, 1 000 per part, each `attempted` record with the
//! outcome a reader receives.

use ceyx_contracts::document::canonical_bytes;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    ActivityDayContract, ActivityDayDocument, ActivityDayRecordsItem,
    ActivityDayRecordsItemDelivered, ActivityJoinedContentName, ActivityJoinedContract,
    ActivityJoinedDocument, ActivityRecordDocument, ActivityRecordOutcome, Date, StepBody,
    write_activity_day, write_activity_joined,
};
use ceyx_storage::removal::{CondemnedContent, save_content};
use ceyx_storage::sequence::{NewStep, SequenceName, StepHolding, StepWriter, WriteOutcome};

use super::chains::chains_of;
use crate::chain::failures::corrupt;
use crate::chain::records::{Day, hexadecimal, safe_count};
use crate::read::{Delivered, KeptSteps, outcomes};

/// The records of one part of a joined day (CON-58.1).
const RECORDS_PER_PART: usize = 1_000;

/// The one version of `ceyx.activity_joined` and `ceyx.activity_day`.
const JOINED_VERSION: &str = "1.0.0";

/// The name of the contract of the joined day (CON-57.1).
const JOINED_CONTRACT: &str = "ceyx.activity_joined";

/// The sequence of the joined day `day`: `activity/<day>/joined` (CON-57.1).
///
/// # Errors
///
/// [`Failure::internal`] when the name is not a sequence name, which its form excludes.
pub(crate) fn joined_sequence(day: &Day) -> Result<SequenceName, Failure> {
    SequenceName::new(&format!("activity/{}/joined", day.as_str()))
}

/// Whether `joined` is whole as the joined day of `day` (CON-57.3): its `day` is `day`, and
/// it names `count` divided by 1 000, rounded up, parts. Any other body is damaged.
pub(crate) fn is_whole_joined(joined: &ActivityJoinedDocument, day: &Day) -> bool {
    let parts = u64::try_from(joined.count.get())
        .ok()
        .map(|count| count.div_ceil(RECORDS_PER_PART as u64));
    joined.day.as_str() == day.as_str() && parts == u64::try_from(joined.parts.len()).ok()
}

/// Joins `day`, whose chains are all closed (STO-8.2): writes its parts, each a
/// `ceyx.activity_day` content (CON-58), then the one step of `activity/<day>/joined`, of kind
/// `state`, holding the `ceyx.activity_joined` that names them in order (CON-57). The parts
/// depend only on the closed chains and on the steps they name, so two turns at once write the
/// same body; when another wrote the step first, its body is answered. The generation of each
/// part is the first that `condemned` does not hold (STO-9.6).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a chain of the day is still open or damaged; the failures of the
/// store and of [`StepWriter::write`].
pub async fn join_day(
    steps: &StepWriter<'_>,
    day: &str,
    condemned: &dyn CondemnedContent,
) -> Result<ActivityJoinedDocument, Failure> {
    let day = Day::parse(day).ok_or_else(Failure::internal)?;
    let date = Date::parse(day.as_str()).ok_or_else(Failure::internal)?;
    let records = day_records(steps, &day).await?;
    let mut parts = Vec::new();
    for chunk in records.chunks(RECORDS_PER_PART) {
        let part = ActivityDayDocument {
            contract: ActivityDayContract::CeyxActivityDay,
            contract_version: JOINED_VERSION.to_owned(),
            day: date.clone(),
            records: chunk.to_vec(),
        };
        let bytes = canonical_bytes(&write_activity_day(&part));
        let name = save_content(steps.store, bytes, condemned).await?;
        parts.push(ActivityJoinedContentName {
            generation: safe_count(
                usize::try_from(name.generation()).map_err(|_| Failure::internal())?,
            )?,
            sha256: hexadecimal(&name.digest()),
        });
    }
    let joined = ActivityJoinedDocument {
        contract: ActivityJoinedContract::CeyxActivityJoined,
        contract_version: JOINED_VERSION.to_owned(),
        count: safe_count(records.len())?,
        day: date,
        parts,
    };
    let step = NewStep {
        holding: StepHolding::State(StepBody {
            contract: JOINED_CONTRACT.to_owned(),
            contract_version: JOINED_VERSION.to_owned(),
            as_read: write_activity_joined(&joined),
        }),
        record_id: None,
        claim: None,
    };
    match steps.write(&joined_sequence(&day)?, None, step).await? {
        WriteOutcome::Written(_) | WriteOutcome::Taken(_) => Ok(joined),
    }
}

/// The records of every chain of `day`, closed, in the order of `at` and then of `record_id`
/// in byte order, each `attempted` one with the outcome it delivers (CON-58.1, CON-58.3).
async fn day_records(
    steps: &StepWriter<'_>,
    day: &Day,
) -> Result<Vec<ActivityDayRecordsItem>, Failure> {
    let mut records: Vec<ActivityRecordDocument> = Vec::new();
    for chain in chains_of(steps.store, day).await? {
        if !chain.is_closed() {
            return Err(corrupt());
        }
        records.extend(chain.records);
    }
    records.sort_by(|first, second| {
        (first.at.as_str(), first.record_id.as_str().as_bytes())
            .cmp(&(second.at.as_str(), second.record_id.as_str().as_bytes()))
    });
    let given: Vec<&ActivityRecordDocument> = records.iter().collect();
    let outcomes = outcomes(steps.store, &KeptSteps::default(), &given).await?;
    let items = records.into_iter().zip(outcomes).map(|(record, outcome)| {
        let delivered = match outcome {
            Delivered::Done => ActivityDayRecordsItemDelivered::Done,
            _ => ActivityDayRecordsItemDelivered::NotDone,
        };
        ActivityDayRecordsItem {
            delivered: (record.outcome == ActivityRecordOutcome::Attempted).then_some(delivered),
            record: Box::new(record),
        }
    });
    Ok(items.collect())
}
