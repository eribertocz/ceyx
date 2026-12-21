//! The day close (STO-8.4, CON-15.12): the record `day_closed` that lists a day's chains with
//! their heads and counts, signed, written as the next step of `activity/digests`.

use ceyx_contracts::document::canonical_bytes;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    ActivityRecordAct, ActivityRecordActedOn, ActivityRecordActedOnKind, ActivityRecordChainHead,
    ActivityRecordDocument, StepBody, write_activity_record,
};
use ceyx_crypto::{SignedContent, SigningKey, sign_compact_jws};
use ceyx_storage::sequence::{
    NewStep, SequenceName, Step, StepHolding, StepWriter, WriteOutcome, end_of,
};
use ceyx_storage::store::ObjectStore;

use super::close_chains::ClosedChain;
use super::join::joined_sequence;
use super::records::record_of_step;
use crate::chain::failures::corrupt;
use crate::chain::records::{Day, server_record};

/// The sequence of the digests (STO-2.3).
pub(crate) const DIGESTS: &str = "activity/digests";

/// The most times the digests are read again after another server wrote first.
const MOST_TRIES: usize = 10;

/// The event of the line of the technical log of a day close (CON-15.12).
const DAY_CLOSED_EVENT: &str = "activity_day_closed";

/// The digests sequence.
///
/// # Errors
///
/// [`Failure::internal`], which its form excludes.
pub(crate) fn digests() -> Result<SequenceName, Failure> {
    SequenceName::new(DIGESTS)
}

/// The day a `day_closed` record closes: the `<day>` of the joined day its `object` names.
pub(crate) fn day_of_digest(record: &ActivityRecordDocument) -> Option<Day> {
    let id = record.object.as_ref()?.id.as_deref()?;
    let day = id.strip_prefix("activity/")?.strip_suffix("/joined")?;
    Day::parse(day)
}

/// Closes `day` (STO-8.4, CON-15.12) as the server of `steps`, whose chains are `chains`, all
/// closed: creates the next step of `activity/digests`, one `day_closed` listing the chains in
/// byte order of their server, naming the `checksum` of the step before it, absent only for
/// the first day, and signed with `key` as a JWS of `typ` `ceyx-day-digest+jws` whose payload
/// is the record without `signature`. When the last digest already closes `day`, it is
/// answered and nothing is written: two servers closing the same day give one digest. The
/// technical log gets one line with the event `activity_day_closed`.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a digest is damaged or the digests are still taken after 10 tries;
/// [`Failure::internal`] for more than 1 000 chains; the failures of the store, of signing and
/// of [`StepWriter::write`].
pub async fn close_day(
    steps: &StepWriter<'_>,
    day: &str,
    chains: &[ClosedChain],
    key: &SigningKey,
) -> Result<ActivityRecordDocument, Failure> {
    let day = Day::parse(day).ok_or_else(Failure::internal)?;
    let sequence = digests()?;
    let mut last = end_of(steps.store, &sequence).await?;
    for _ in 0..MOST_TRIES {
        if let Some(step) = &last {
            let record = record_of_step(step)?;
            if day_of_digest(&record).as_ref() == Some(&day) {
                return Ok(record);
            }
        }
        let record = signed_digest(steps, &day, chains, last.as_ref(), key)?;
        let step = NewStep {
            holding: StepHolding::Change(StepBody {
                contract: "ceyx.activity_record".to_owned(),
                contract_version: record.contract_version.clone(),
                as_read: write_activity_record(&record),
            }),
            record_id: None,
            claim: None,
        };
        match steps.write(&sequence, last.as_ref(), step).await? {
            WriteOutcome::Written(_) => {
                tracing::info!(event = DAY_CLOSED_EVENT, day = day.as_str());
                return Ok(record);
            }
            WriteOutcome::Taken(taken) => last = Some(taken),
        }
    }
    Err(corrupt())
}

/// The record `day_closed` of `day`, after the digest `last`, signed with `key`.
fn signed_digest(
    steps: &StepWriter<'_>,
    day: &Day,
    chains: &[ClosedChain],
    last: Option<&Step>,
    key: &SigningKey,
) -> Result<ActivityRecordDocument, Failure> {
    let mut record = server_record(steps, ActivityRecordAct::DayClosed)?;
    record.object = Some(ActivityRecordActedOn {
        id: Some(joined_sequence(day)?.as_str().to_owned()),
        kind: ActivityRecordActedOnKind::Log,
        person: None,
        version: None,
    });
    let mut heads: Vec<ActivityRecordChainHead> = chains
        .iter()
        .map(|chain| {
            Ok(ActivityRecordChainHead {
                count: ceyx_contracts::document::SafeInteger::new(chain.count)
                    .ok_or_else(Failure::internal)?,
                head: chain.head.clone(),
                server: chain.server.clone(),
            })
        })
        .collect::<Result<_, Failure>>()?;
    heads.sort_by(|first, second| first.server.as_str().cmp(second.server.as_str()));
    record.chains = Some(heads);
    record.previous = last.map(|step| step.document().checksum.clone());
    let payload = canonical_bytes(&write_activity_record(&record));
    record.signature = Some(sign_compact_jws(key, SignedContent::DayDigest, &payload)?);
    Ok(record)
}

/// The digests, every step from 1 to the first absent one, each with its `day_closed`.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step is damaged; the failure of the store.
pub(crate) async fn read_digests(
    store: &dyn ObjectStore,
) -> Result<Vec<(Step, ActivityRecordDocument)>, Failure> {
    let sequence = digests()?;
    let mut digests = Vec::new();
    let mut number = Some(ceyx_storage::sequence::StepNumber::FIRST);
    while let Some(current) = number {
        match ceyx_storage::sequence::read_step(store, &sequence, current).await? {
            ceyx_storage::sequence::StepRead::Found(step) => {
                let record = record_of_step(&step)?;
                digests.push((step, record));
                number = current.next();
            }
            ceyx_storage::sequence::StepRead::Absent => break,
        }
    }
    Ok(digests)
}
