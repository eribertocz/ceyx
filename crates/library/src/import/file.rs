//! An imported dashboard file checked whole before anything is written: its members, each
//! document against its contract, its own references, its images decoded and written again,
//! and each link to a library panel replaced by a copy (EXP-7.4, EXP-7.7, EXP-7.10).

use std::collections::BTreeMap;

use ceyx_archive::{ArchiveError, Entry, ImportLimits, Refusal, read_import};
use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, JsonPointer, MaxDepth, MaxDocumentBytes,
    ReadDocument, read_document,
};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{DashboardDocument, PanelDocument, read_dashboard, read_panel};
use ceyx_text::normalization::is_nfc;

use super::refusal::{ImportFailure, invalid_at, rejected_in, too_large};

/// The one version of `ceyx.dashboard` and `ceyx.panel` this server reads.
const DOCUMENT_VERSION: &str = "1.0.0";

/// The most bytes of a dashboard or a panel document (CON-2.24).
const DOCUMENT_BYTES: u64 = 2_000_000;

/// The greatest depth of a dashboard or a panel document (CON-2.24).
const DOCUMENT_DEPTH: u32 = 24;

/// The limits an imported file is read under: 24 MB expanded and 2 000 members (EXP-7.4).
pub(super) const IMPORT_LIMITS: ImportLimits = ImportLimits {
    expanded: 24_000_000,
    members: 2_000,
};

/// The member of the dashboard (EXP-7.7).
pub(super) const DASHBOARD_MEMBER: &str = "dashboard.json";

/// The members of an imported file that its format defines, by name (EXP-7.7): the others count
/// toward the limits and are not read.
pub(super) struct Members(BTreeMap<String, Vec<u8>>);

impl Members {
    /// The bytes of the member `name`, if the file has it.
    pub(super) fn get(&self, name: &str) -> Option<&[u8]> {
        self.0.get(name).map(Vec::as_slice)
    }
}

/// The failure of the archive `error` as an import answers it (EXP-7.4).
fn archive_refusal(error: &ArchiveError) -> ImportFailure {
    match error {
        ArchiveError::Refused {
            refusal: Refusal::TooLarge,
            ..
        } => too_large(),
        ArchiveError::Refused { .. } => invalid_at(None),
        ArchiveError::InputOutput => ImportFailure::from(Failure::internal()),
    }
}

/// Reads the imported file `bytes` whole under the limits of EXP-7.4 and answers its members
/// by name.
///
/// # Errors
///
/// `CYX_EXP_IMPORT_TOO_LARGE` over a limit; `CYX_EXP_IMPORT_INVALID` for a rule of the
/// archive, or a file without `dashboard.json` (EXP-7.7).
pub(super) fn members_of(bytes: &[u8]) -> Result<Members, ImportFailure> {
    let entries = read_import(bytes, IMPORT_LIMITS).map_err(|error| archive_refusal(&error))?;
    let members: BTreeMap<String, Vec<u8>> = entries
        .into_iter()
        .map(|Entry { name, bytes }| (name, bytes))
        .collect();
    if !members.contains_key(DASHBOARD_MEMBER) {
        return Err(invalid_at(None));
    }
    Ok(Members(members))
}

/// The member `name`, `bytes`, read strictly as `contract`.
///
/// # Errors
///
/// `CYX_EXP_IMPORT_INVALID` at the first finding, inside the member (EXP-7.10).
fn read_member(
    bytes: &[u8],
    contract: ContractName,
    name: &str,
) -> Result<ReadDocument, ImportFailure> {
    let internal = || ImportFailure::from(Failure::internal());
    let versions = [ContractVersion::parse(DOCUMENT_VERSION).ok_or_else(internal)?];
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(DOCUMENT_BYTES).ok_or_else(internal)?,
        depth: MaxDepth::new(DOCUMENT_DEPTH).ok_or_else(internal)?,
    };
    read_document(bytes, contract, &versions, limits, &is_nfc)
        .map_err(|rejection| rejected_in(name, &rejection))
}

/// The dashboard of the member `dashboard.json`, checked against its contract (CON-1.19).
///
/// # Errors
///
/// `CYX_EXP_IMPORT_INVALID` at the first finding, inside the member (EXP-7.10).
pub(super) fn dashboard_of(members: &Members) -> Result<DashboardDocument, ImportFailure> {
    let bytes = members
        .get(DASHBOARD_MEMBER)
        .ok_or_else(|| invalid_at(None))?;
    let read = read_member(bytes, ContractName::Dashboard, DASHBOARD_MEMBER)?;
    read_dashboard(&read).map_err(|rejection| rejected_in(DASHBOARD_MEMBER, &rejection))
}

/// The library panel of the member `panels/<id>.json`, checked against its contract.
///
/// # Errors
///
/// `CYX_EXP_IMPORT_INVALID` when the file has no such member, at the link `at` of the
/// dashboard; or at the first finding, inside the member (EXP-7.10).
pub(super) fn panel_of(
    members: &Members,
    id: &str,
    at: &JsonPointer,
) -> Result<PanelDocument, ImportFailure> {
    let name = format!("panels/{id}.json");
    let bytes = members
        .get(&name)
        .ok_or_else(|| invalid_at(Some(at.clone())))?;
    let read = read_member(bytes, ContractName::Panel, &name)?;
    read_panel(&read).map_err(|rejection| rejected_in(&name, &rejection))
}
