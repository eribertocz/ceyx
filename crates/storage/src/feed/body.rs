//! The bodies of the steps of a feed and of the registry, written and read strictly (STO-2.3,
//! CON-37.6, CON-39, CON-40).

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, Node, ReadDocument,
    canonical_bytes, read_document,
};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    FeedRecordsContract, FeedRecordsDocument, FeedRecordsRecord, ServerRegistrationContract,
    ServerRegistrationDocument, StepBody, StepKind, Uuid, read_feed_records,
    read_server_registration, write_feed_records, write_server_registration,
};
use ceyx_text::normalization::is_nfc;

use super::record::{FeedRecord, Version};
use super::record_read::record_of;
use crate::sequence::Step;
use crate::store::corrupt;

/// The one version of `ceyx.feed_records` and `ceyx.server_registration` this server writes
/// and reads.
const BODY_VERSION: &str = "1.0.0";

/// The most bytes of a step, and so of its body (CON-37.6).
const MOST_STEP_BYTES: u64 = 5_000_000;

/// The greatest depth of a step (CON-37.6).
const DEEPEST_STEP: u32 = 32;

/// The body `bytes` hold, read strictly as a document of `contract` within the limits of a
/// step, or `None`.
fn read_body(bytes: &[u8], contract: ContractName) -> Option<ReadDocument> {
    let versions = [ContractVersion::parse(BODY_VERSION)?];
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(MOST_STEP_BYTES)?,
        depth: MaxDepth::new(DEEPEST_STEP)?,
    };
    read_document(bytes, contract, &versions, limits, &is_nfc).ok()
}

/// The body of `step`, a `change`, read strictly as a document of `contract`.
fn change_body_of(step: &Step, contract: ContractName) -> Option<ReadDocument> {
    let document = step.document();
    if document.kind != StepKind::Change {
        return None;
    }
    let body = document.body.as_ref()?;
    if body.contract != contract.as_str() {
        return None;
    }
    read_body(&canonical_bytes(&body.as_read), contract)
}

/// The records of a step of a feed (STO-5.1, CON-39), in order: its body read strictly as a
/// `ceyx.feed_records` within the limits of a step (CON-37.6).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the step is not a `change`, its body is of another contract, or the
/// body fails `ceyx.feed_records` (CON-39.3).
pub fn read_feed_step(step: &Step) -> Result<Vec<FeedRecord>, Failure> {
    let read = change_body_of(step, ContractName::FeedRecords).ok_or_else(corrupt)?;
    let document = read_feed_records(&read).map_err(|_| corrupt())?;
    document
        .records
        .iter()
        .map(|record| record_of(&record.as_read))
        .collect::<Option<Vec<FeedRecord>>>()
        .ok_or_else(corrupt)
}

/// The feed identity a step of the registry registers (STO-5.9, CON-40): its body read
/// strictly as a `ceyx.server_registration`.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the step is not a `change`, its body is of another contract or fails
/// `ceyx.server_registration`, or the body names another `server` than the step's (CON-40.1).
pub fn read_registry_step(step: &Step) -> Result<Uuid, Failure> {
    let read = change_body_of(step, ContractName::ServerRegistration).ok_or_else(corrupt)?;
    let document = read_server_registration(&read).map_err(|_| corrupt())?;
    if document.server != step.document().server {
        return Err(corrupt());
    }
    Ok(document.server)
}

/// The tree of a `ceyx.feed_records` holding `records`.
pub(super) fn feed_tree(records: &[FeedRecordsRecord]) -> Node {
    write_feed_records(&FeedRecordsDocument {
        contract: FeedRecordsContract::CeyxFeedRecords,
        contract_version: BODY_VERSION.to_owned(),
        records: records.to_vec(),
    })
}

/// The body of a step of a feed holding `records` (CON-39).
///
/// # Errors
///
/// [`Failure::internal`] when the body would not read back as a `ceyx.feed_records` within the
/// limits of a step: a record outside its contract, a defect of the caller. Nothing is written
/// then.
pub(super) fn feed_body(records: &[FeedRecordsRecord]) -> Result<StepBody, Failure> {
    let tree = feed_tree(records);
    let read = read_body(&canonical_bytes(&tree), ContractName::FeedRecords)
        .ok_or_else(Failure::internal)?;
    read_feed_records(&read).map_err(|_| Failure::internal())?;
    Ok(StepBody {
        contract: ContractName::FeedRecords.as_str().to_owned(),
        contract_version: BODY_VERSION.to_owned(),
        as_read: tree,
    })
}

/// The body of the step of the registry that registers `server` of Ceyx `version` (CON-40).
///
/// # Errors
///
/// [`Failure::internal`] when the body would not read back as a `ceyx.server_registration`,
/// which the types of its fields exclude.
pub(super) fn registration_body(server: &Uuid, version: &Version) -> Result<StepBody, Failure> {
    let tree = write_server_registration(&ServerRegistrationDocument {
        contract: ServerRegistrationContract::CeyxServerRegistration,
        contract_version: BODY_VERSION.to_owned(),
        server: server.clone(),
        version: version.as_str().to_owned(),
    });
    let read = read_body(&canonical_bytes(&tree), ContractName::ServerRegistration)
        .ok_or_else(Failure::internal)?;
    read_server_registration(&read).map_err(|_| Failure::internal())?;
    Ok(StepBody {
        contract: ContractName::ServerRegistration.as_str().to_owned(),
        contract_version: BODY_VERSION.to_owned(),
        as_read: tree,
    })
}
