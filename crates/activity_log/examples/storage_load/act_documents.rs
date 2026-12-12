//! The documents of the announced acts (STO-12.8, STO-12.11): the state of an item, an
//! activity record `attempted` and a sign of life, made from published examples and the ports.

use ceyx_clock_and_randomness::{new_identifier, random_bytes};
use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, ReadDocument,
    read_document,
};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    ActivityRecordDocument, Identity, StepBody, Uuid, read_activity_record, read_entry, write_entry,
};
use ceyx_storage::feed::{ContractRead, FeedRecord, Layout, Version};
use ceyx_text::normalization::is_nfc;

use crate::servers::Ports;

/// The state of every item: a published example of `ceyx.entry`.
const ENTRY: &[u8] =
    include_bytes!("../../../../contracts/examples/ceyx.entry/dashboard_with_a_draft.json");

/// The record of every act: a published example of `ceyx.activity_record`, outcome
/// `attempted`.
const ATTEMPTED: &[u8] =
    include_bytes!("../../../../contracts/examples/ceyx.activity_record/publish_attempted.json");

/// The version of the contracts read and written here.
const CONTRACT_VERSION: &str = "1.0.0";

/// The Ceyx version of a sign of life (STO-7.5).
const CEYX_VERSION: &str = "0.1.0";

/// The layout a server writes (STO-7.5).
const LAYOUT: u16 = 1;

/// The contracts the program reads: its examples and what it reads from storage.
const CONTRACTS_READ: [ContractName; 4] = [
    ContractName::ActivityRecord,
    ContractName::Entry,
    ContractName::FeedRecords,
    ContractName::Step,
];

/// The most bytes of a document read here (CON-2.24).
const MOST_BYTES: u64 = 2_000_000;

/// The greatest depth of a document read here (CON-2.24).
const DEEPEST: u32 = 24;

/// The documents every act is made from.
pub(crate) struct ActDocuments {
    /// The record `attempted`, without `previous`, which the chain writer gives (STO-8.6).
    attempted: ActivityRecordDocument,
    /// The body of the state of every item.
    entry: StepBody,
}

/// The tree of `bytes`, read strictly as `contract`.
///
/// # Errors
///
/// [`Failure::internal`] when the example does not read: a defect of the program.
fn read_example(bytes: &[u8], contract: ContractName) -> Result<ReadDocument, Failure> {
    let version = ContractVersion::parse(CONTRACT_VERSION).ok_or_else(Failure::internal)?;
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(MOST_BYTES).ok_or_else(Failure::internal)?,
        depth: MaxDepth::new(DEEPEST).ok_or_else(Failure::internal)?,
    };
    read_document(bytes, contract, &[version], limits, &is_nfc).map_err(|_| Failure::internal())
}

/// A new `Uuid` from the ports.
///
/// # Errors
///
/// The failure of the identifier; [`Failure::internal`] for one that is not a `Uuid`.
pub(crate) fn new_uuid(ports: &Ports) -> Result<Uuid, Failure> {
    let identifier = new_identifier(&*ports.clock, &*ports.randomness)?;
    Uuid::parse(&identifier.hyphenated().to_string()).ok_or_else(Failure::internal)
}

impl ActDocuments {
    /// The documents, read from the examples.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when an example does not read.
    pub(crate) fn new() -> Result<Self, Failure> {
        let entry = read_entry(&read_example(ENTRY, ContractName::Entry)?)
            .map_err(|_| Failure::internal())?;
        let attempted =
            read_activity_record(&read_example(ATTEMPTED, ContractName::ActivityRecord)?)
                .map_err(|_| Failure::internal())?;
        Ok(Self {
            attempted: ActivityRecordDocument {
                previous: None,
                ..attempted
            },
            entry: StepBody {
                contract: ContractName::Entry.as_str().to_owned(),
                contract_version: CONTRACT_VERSION.to_owned(),
                as_read: write_entry(&entry),
            },
        })
    }

    /// The record `attempted` of a new act, with a new `record_id` from `ports`.
    ///
    /// # Errors
    ///
    /// The failure of the identifier.
    pub(crate) fn attempted(&self, ports: &Ports) -> Result<ActivityRecordDocument, Failure> {
        Ok(ActivityRecordDocument {
            record_id: new_uuid(ports)?,
            ..self.attempted.clone()
        })
    }

    /// The body of the state of an item.
    pub(crate) fn entry(&self) -> StepBody {
        self.entry.clone()
    }
}

/// The sign of life of the three servers (STO-7.5): version `0.1.0`, layout 1, the contracts
/// the program reads, and a configuration hash of 32 bytes from the randomness port.
///
/// # Errors
///
/// The failure of the randomness; [`Failure::internal`] for a value out of its form.
pub(crate) fn sign_of_life(ports: &Ports) -> Result<FeedRecord, Failure> {
    let bytes = random_bytes::<32>(&*ports.randomness)?;
    let hexadecimal: String = bytes
        .iter()
        .flat_map(|byte| [byte >> 4, byte & 0x0f])
        .filter_map(|digit| char::from_digit(u32::from(digit), 16))
        .collect();
    let version = Version::parse(CONTRACT_VERSION).ok_or_else(Failure::internal)?;
    Ok(FeedRecord::Alive {
        version: Version::parse(CEYX_VERSION).ok_or_else(Failure::internal)?,
        layouts: vec![Layout::new(LAYOUT).ok_or_else(Failure::internal)?],
        contracts: CONTRACTS_READ
            .into_iter()
            .map(|contract| ContractRead {
                contract,
                version: version.clone(),
            })
            .collect(),
        configuration: Identity::parse(&format!("sha256:{hexadecimal}"))
            .ok_or_else(Failure::internal)?,
    })
}
