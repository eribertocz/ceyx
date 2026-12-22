//! The object a chain that is not whole names: the first that does not follow (ADM-7.15,
//! CON-15.11, STO-8.6).

use std::collections::BTreeSet;

use ceyx_activity_log::verify::FindingKind;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{ActivityRecordAct, ActivityRecordDocument};
use ceyx_storage::sequence::{SequenceName, StepNumber};
use ceyx_storage::store::{ObjectName, ObjectStore};

use super::records::{LogStep, identity_text, read_records};

/// The objects of the steps `numbers` of the chain `chain` that are damaged.
///
/// # Errors
///
/// The failure of the store, other than a damaged step.
pub(super) async fn damaged_steps(
    store: &dyn ObjectStore,
    chain: &SequenceName,
    numbers: &BTreeSet<StepNumber>,
) -> Result<Vec<ObjectName>, Failure> {
    let mut damaged = Vec::new();
    for number in numbers {
        if matches!(read_records(store, chain, *number).await?, LogStep::Damaged) {
            damaged.push(chain.step_object(*number)?);
        }
    }
    Ok(damaged)
}

/// The object after the end of the chain `chain`, when one of its steps `numbers` follows a
/// step that is absent: it was written after the end the chain has (STO-8.6).
///
/// # Errors
///
/// [`Failure::internal`] for a name that is not one, which its form excludes.
pub(super) fn after_a_gap(
    chain: &SequenceName,
    numbers: &BTreeSet<StepNumber>,
) -> Result<Option<ObjectName>, Failure> {
    let mut expected = Some(StepNumber::FIRST);
    for number in numbers {
        if Some(*number) != expected {
            return chain.step_object(*number).map(Some);
        }
        expected = number.next();
    }
    Ok(None)
}

/// The object of a chain that is not whole.
pub(super) enum NotFollowing {
    /// This object, inside the chain.
    Inside(ObjectName),
    /// Its first object, though the chain is whole in itself: what is wrong is before it.
    AtItsStart(ObjectName),
}

/// The name of the first object of the chain `chain` of `store` that does not follow, found
/// not whole as `kind`: the step whose first record out of place does not name the record
/// before it, or comes after `chain_closed`; the step missing after the last, when the chain
/// is not closed; the closing step, when its count or its identity is not that of the digest;
/// or its first step, when it does not name the end of the chain before it of its server, or no
/// digest lists it.
///
/// # Errors
///
/// The failure of the store.
pub(super) async fn first_not_following(
    store: &dyn ObjectStore,
    chain: &SequenceName,
    kind: FindingKind,
) -> Result<NotFollowing, Failure> {
    let mut last: Option<(StepNumber, ActivityRecordDocument)> = None;
    let mut next = Some(StepNumber::FIRST);
    while let Some(number) = next {
        let LogStep::Found(records) = read_records(store, chain, number).await? else {
            break;
        };
        for record in records {
            if !follows(last.as_ref().map(|(_, record)| record), &record) {
                return chain.step_object(number).map(NotFollowing::Inside);
            }
            last = Some((number, record));
        }
        next = number.next();
    }
    let closed = last
        .as_ref()
        .filter(|(_, record)| record.act == ActivityRecordAct::ChainClosed);
    let number = match (closed, next) {
        (None, Some(missing)) => missing,
        (Some((closing, _)), _) if kind == FindingKind::WrongCount => *closing,
        _ => {
            return chain
                .step_object(StepNumber::FIRST)
                .map(NotFollowing::AtItsStart);
        }
    };
    chain.step_object(number).map(NotFollowing::Inside)
}

/// Whether `record` follows `before`, the record before it in the chain, `None` for the first.
fn follows(before: Option<&ActivityRecordDocument>, record: &ActivityRecordDocument) -> bool {
    let Some(before) = before else {
        return record.act == ActivityRecordAct::ChainOpened;
    };
    before.act != ActivityRecordAct::ChainClosed
        && record
            .previous
            .as_ref()
            .is_some_and(|previous| previous.as_str() == identity_text(before))
}
