//! The sign of life of the server (STO-7.5, CON-39.2): its version, the layout it writes, the
//! contracts of storage it reads and the hash of its configuration.

use ceyx_contracts::document::ContractName;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::Identity;
use ceyx_storage::feed::{ContractRead, FeedRecord, Layout, Version};

/// The layout the server writes (STO-11.2).
const LAYOUT: u16 = 1;

/// The version of every contract the server reads from storage.
const CONTRACT_VERSION: &str = "1.0.0";

/// The contracts of storage the server reads, in the order of "Contracts Ceyx owns".
const CONTRACTS_READ: [ContractName; 23] = [
    ContractName::Edit,
    ContractName::ActivityRecord,
    ContractName::Person,
    ContractName::Step,
    ContractName::FeedRecords,
    ContractName::ServerRegistration,
    ContractName::ActivityGroup,
    ContractName::Resources,
    ContractName::Layout,
    ContractName::EntryState,
    ContractName::FolderTree,
    ContractName::FolderTreePart,
    ContractName::Grants,
    ContractName::NameClaim,
    ContractName::WorkStep,
    ContractName::Snapshot,
    ContractName::SnapshotPart,
    ContractName::Condemned,
    ContractName::ActivityJoined,
    ContractName::ActivityDay,
    ContractName::Bundles,
    ContractName::BundleFiles,
    ContractName::End,
];

/// The sign of life of a server of Ceyx `version` whose configuration has the hash
/// `configuration`.
///
/// # Errors
///
/// [`Failure::internal`] for a constant out of its form.
pub(super) fn sign_of_life(
    version: Version,
    configuration: Identity,
) -> Result<FeedRecord, Failure> {
    let read = Version::parse(CONTRACT_VERSION).ok_or_else(Failure::internal)?;
    Ok(FeedRecord::Alive {
        version,
        layouts: vec![Layout::new(LAYOUT).ok_or_else(Failure::internal)?],
        contracts: CONTRACTS_READ
            .into_iter()
            .map(|contract| ContractRead {
                contract,
                version: read.clone(),
            })
            .collect(),
        configuration,
    })
}
