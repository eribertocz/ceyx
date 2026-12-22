//! The sign of life of the server (STO-7.5, CON-39.2): its version, the layout it writes, the
//! contracts of storage it names and the hash of its configuration.

use ceyx_contracts::document::ContractName;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::Identity;
use ceyx_storage::feed::{ContractRead, FeedRecord, Layout, Version};

/// The layout the server writes (STO-11.2).
const LAYOUT: u16 = 1;

/// The version of every contract the server reads from storage.
const CONTRACT_VERSION: &str = "1.0.0";

/// The contracts of storage the sign of life names: those the `ceyx.feed_records` of 0.2.0
/// knows, for a server of 0.2.0 refuses a step that names another and reads nothing after it
/// (STO-11.7). One the server reads and does not name is read at 1.0.0 (STO-7.5).
const CONTRACTS_NAMED: [ContractName; 9] = [
    ContractName::Edit,
    ContractName::ActivityRecord,
    ContractName::Person,
    ContractName::Step,
    ContractName::FeedRecords,
    ContractName::ServerRegistration,
    ContractName::ActivityGroup,
    ContractName::Resources,
    ContractName::Layout,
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
        contracts: CONTRACTS_NAMED
            .into_iter()
            .map(|contract| ContractRead {
                contract,
                version: read.clone(),
            })
            .collect(),
        configuration,
    })
}

#[cfg(test)]
mod tests {
    use ceyx_contracts::generated::Identity;
    use ceyx_storage::feed::{FeedRecord, Version};

    use super::sign_of_life;

    /// The contracts the `ceyx.feed_records` published with 0.2.0 knows.
    const KNOWN_TO_0_2_0: [&str; 9] = [
        "ceyx.edit",
        "ceyx.activity_record",
        "ceyx.person",
        "ceyx.step",
        "ceyx.feed_records",
        "ceyx.server_registration",
        "ceyx.activity_group",
        "ceyx.resources",
        "ceyx.layout",
    ];

    #[test]
    fn sto_11_7_sto_7_5_the_sign_of_life_names_only_the_contracts_a_server_of_0_2_0_knows() {
        let hash = Identity::parse(&format!("sha256:{}", "7".repeat(64))).unwrap();
        let sign = sign_of_life(Version::parse("0.3.0").unwrap(), hash).unwrap();
        let FeedRecord::Alive { contracts, .. } = sign else {
            panic!("a sign of life");
        };
        let named: Vec<&str> = contracts
            .iter()
            .map(|read| read.contract.as_str())
            .collect();
        assert_eq!(named, KNOWN_TO_0_2_0);
        assert!(
            contracts
                .iter()
                .all(|read| read.version.as_str() == "1.0.0")
        );
    }
}
