//! The body of a step of a chain, one `ceyx.activity_group`: written from the waiting records
//! within its limits, and read strictly (STO-8.6, CON-41.1).

use std::collections::VecDeque;

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, canonical_bytes,
    read_document,
};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    ActivityGroupContract, ActivityGroupDocument, ActivityRecordAct, ActivityRecordDocument,
    Identity, StepBody, StepKind, Uuid, read_activity_group, write_activity_group,
    write_activity_record,
};
use ceyx_storage::sequence::Step;
use ceyx_text::normalization::is_nfc;

use super::failures::corrupt;
use super::records::{identity_of, identity_of_bytes};

/// The one version of `ceyx.activity_group` (CON-41.1).
const GROUP_VERSION: &str = "1.0.0";

/// The name of the contract of a group (CON-41.1).
const GROUP_CONTRACT: &str = "ceyx.activity_group";

/// The most records of a group (STO-8.6).
pub(crate) const MOST_RECORDS: usize = 1_000;

/// The most canonical bytes of a group: 1 MiB (STO-8.6).
const MOST_GROUP_BYTES: usize = 1_048_576;

/// The greatest depth of a step, and so of its body (CON-37.6).
const DEEPEST_STEP: u32 = 32;

/// A record waiting for its step.
pub(crate) struct Waiting {
    /// The record, without `previous` unless it is `chain_opened`.
    pub(crate) record: ActivityRecordDocument,
    /// Whether the caller gave it, so that its act waits for it.
    pub(crate) given: bool,
}

/// The records of one step, in the order of the chain.
pub(crate) struct Group {
    /// The body of the step.
    pub(crate) body: StepBody,
    /// The number of records in it.
    pub(crate) records: usize,
    /// The number of those the caller gave.
    pub(crate) given: usize,
    /// The identity of its last record.
    pub(crate) last: Identity,
}

/// The next group of `waiting`, taken from its front, or `None` when nothing waits: as many
/// records as fit in 1 000 records and 1 MiB (STO-8.6). Each record but `chain_opened` gets
/// `previous`, the identity of the record before it, the first one `previous` (STO-8.6).
///
/// # Errors
///
/// [`Failure::internal`] when the first record does not fit in a group alone, a defect of the
/// caller (CON-15.14). The record stays waiting.
pub(crate) fn next_group(
    waiting: &mut VecDeque<Waiting>,
    mut previous: Option<Identity>,
) -> Result<Option<Group>, Failure> {
    let mut size = canonical_bytes(&write_activity_group(&group_of(Vec::new()))).len();
    let mut records = Vec::new();
    let mut given = 0;
    while records.len() < MOST_RECORDS {
        let Some(mut next) = waiting.pop_front() else {
            break;
        };
        if next.record.act != ActivityRecordAct::ChainOpened {
            next.record.previous.clone_from(&previous);
        }
        let bytes = canonical_bytes(&write_activity_record(&next.record));
        let added = bytes.len() + usize::from(!records.is_empty());
        if size + added > MOST_GROUP_BYTES {
            waiting.push_front(next);
            break;
        }
        size += added;
        previous = Some(identity_of_bytes(&bytes)?);
        given += usize::from(next.given);
        records.push(next.record);
    }
    let Some(last) = previous.filter(|_| !records.is_empty()) else {
        return if waiting.is_empty() {
            Ok(None)
        } else {
            Err(Failure::internal())
        };
    };
    let count = records.len();
    Ok(Some(Group {
        body: body_of(&group_of(records)),
        records: count,
        given,
        last,
    }))
}

/// Whether `record` fits in a group alone once it names a record before it (STO-8.6).
pub(crate) fn fits_alone(record: &ActivityRecordDocument, placeholder: &Identity) -> bool {
    let mut named = record.clone();
    named.previous = Some(placeholder.clone());
    let tree = write_activity_group(&group_of(vec![named]));
    canonical_bytes(&tree).len() <= MOST_GROUP_BYTES
}

/// The group of `records`, in this order.
fn group_of(records: Vec<ActivityRecordDocument>) -> ActivityGroupDocument {
    ActivityGroupDocument {
        contract: ActivityGroupContract::CeyxActivityGroup,
        contract_version: GROUP_VERSION.to_owned(),
        records,
    }
}

/// The body of a step holding `group`.
fn body_of(group: &ActivityGroupDocument) -> StepBody {
    StepBody {
        contract: GROUP_CONTRACT.to_owned(),
        contract_version: GROUP_VERSION.to_owned(),
        as_read: write_activity_group(group),
    }
}

/// What a step of a chain holds, read back.
pub(crate) struct ReadGroup {
    /// The identifiers of its records, in their order.
    pub(crate) record_ids: Vec<Uuid>,
    /// The act of its last record.
    pub(crate) last_act: ActivityRecordAct,
    /// The identity of its last record.
    pub(crate) last: Identity,
}

/// The group of `step`, read strictly (CON-41.1).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the step is not a `change` or its body is not a
/// `ceyx.activity_group` whose records are `ceyx.activity_record` documents.
pub(crate) fn read_group(step: &Step) -> Result<ReadGroup, Failure> {
    let records = records_of(step)?;
    let last = records.last().ok_or_else(corrupt)?;
    Ok(ReadGroup {
        last_act: last.act,
        last: identity_of(last)?,
        record_ids: records.into_iter().map(|record| record.record_id).collect(),
    })
}

/// The records of `step`, read strictly as one `ceyx.activity_group` (CON-41.1), in the order
/// of the chain.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` as [`read_group`].
pub(crate) fn records_of(step: &Step) -> Result<Vec<ActivityRecordDocument>, Failure> {
    let document = step.document();
    if document.kind != StepKind::Change {
        return Err(corrupt());
    }
    let body = document.body.as_ref().ok_or_else(corrupt)?;
    let group = group_from_bytes(&canonical_bytes(&body.as_read)).ok_or_else(corrupt)?;
    if group.records.is_empty() {
        return Err(corrupt());
    }
    Ok(group.records)
}

/// The group `bytes` hold, read strictly as a `ceyx.activity_group` of version `1.0.0` within
/// 1 MiB and the depth of a step, or `None`.
fn group_from_bytes(bytes: &[u8]) -> Option<ActivityGroupDocument> {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(u64::try_from(MOST_GROUP_BYTES).ok()?)?,
        depth: MaxDepth::new(DEEPEST_STEP)?,
    };
    let versions = [ContractVersion::parse(GROUP_VERSION)?];
    let read = read_document(
        bytes,
        ContractName::ActivityGroup,
        &versions,
        limits,
        &is_nfc,
    )
    .ok()?;
    read_activity_group(&read).ok()
}
