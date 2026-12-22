//! The list of what a cleaning turn condemns, `ceyx.condemned` (CON-56): the object names it
//! found removable, in byte order, each once, at most 50 000; a list out of order or with a name
//! twice is damaged.

use std::collections::BTreeSet;

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, canonical_bytes,
    read_document,
};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    CondemnedContract, CondemnedDocument, read_condemned, write_condemned,
};
use ceyx_storage::removal::{CondemnedContent, save_content};
use ceyx_storage::sequence::{ContentName, read_content};
use ceyx_storage::store::{ObjectName, ObjectStore, ReadOutcome};
use ceyx_text::normalization::is_nfc;

/// The version of `ceyx.condemned` written (CON-56.2).
const CONDEMNED_VERSION: &str = "1.0.0";

/// The most names of a list (CON-56.1).
pub const MOST_CONDEMNED: usize = 50_000;

/// The most bytes of a list: 32 MB (CON-56.3).
const MOST_BYTES: u64 = 32_000_000;

/// The greatest depth of a list (CON-56.3).
const DEEPEST: u32 = 2;

/// The first 50 000 names of `removable`, in byte order (CON-56.1): the others are condemned by
/// a later turn.
#[must_use]
pub fn first_condemned(removable: &BTreeSet<ObjectName>) -> Vec<ObjectName> {
    removable.iter().take(MOST_CONDEMNED).cloned().collect()
}

/// The canonical bytes of the list of `names`, in byte order (CON-56.2).
#[must_use]
pub fn condemned_bytes(names: &[ObjectName]) -> Vec<u8> {
    let mut sorted: Vec<String> = names.iter().map(|name| name.as_str().to_owned()).collect();
    sorted.sort();
    sorted.dedup();
    let document = CondemnedDocument {
        contract: CondemnedContract::CeyxCondemned,
        contract_version: CONDEMNED_VERSION.to_owned(),
        names: sorted,
    };
    canonical_bytes(&write_condemned(&document))
}

/// Writes the list of `names` as content, under a name `condemned` does not hold (STO-9.6).
///
/// # Errors
///
/// The failures of [`save_content`].
pub async fn write_list(
    store: &dyn ObjectStore,
    names: &[ObjectName],
    condemned: &dyn CondemnedContent,
) -> Result<ContentName, Failure> {
    save_content(store, condemned_bytes(names), condemned).await
}

/// The names of the list `name`.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when it is absent, damaged, out of order or holds a name twice (CON-56.3);
/// the failure of the store.
pub async fn read_list(
    store: &dyn ObjectStore,
    name: &ContentName,
) -> Result<Vec<ObjectName>, Failure> {
    let ReadOutcome::Found(bytes) = read_content(store, name, MOST_BYTES).await? else {
        return Err(corrupt());
    };
    names_of(&bytes)
}

/// The names of the list `bytes`.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when it is not a `ceyx.condemned`, or its names are out of byte order or
/// one is there twice, or one is not an object name (CON-56.3).
pub fn names_of(bytes: &[u8]) -> Result<Vec<ObjectName>, Failure> {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(MOST_BYTES).ok_or_else(Failure::internal)?,
        depth: MaxDepth::new(DEEPEST).ok_or_else(Failure::internal)?,
    };
    let versions = [ContractVersion::parse(CONDEMNED_VERSION).ok_or_else(Failure::internal)?];
    let read = read_document(bytes, ContractName::Condemned, &versions, limits, &is_nfc)
        .map_err(|_| corrupt())?;
    let document = read_condemned(&read).map_err(|_| corrupt())?;
    let ordered = document
        .names
        .windows(2)
        .all(|pair| pair[0].as_bytes() < pair[1].as_bytes());
    if !ordered {
        return Err(corrupt());
    }
    document
        .names
        .iter()
        .map(|name| ObjectName::new(name).map_err(|_| corrupt()))
        .collect()
}

/// `CYX_STO_CORRUPT` (CON-37.3).
fn corrupt() -> Failure {
    Failure::new(ErrorCode::STO_CORRUPT)
}
