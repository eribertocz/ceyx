//! The documents of a draft in storage: the edit a step stores and the versions content holds
//! (STO-3.1, STO-3.7, STO-6.1, CON-2.24, CON-5.22).

use std::fmt::Write as _;

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, SafeInteger,
    canonical_bytes, read_document,
};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    DashboardDocument, EditDocument, EditSnapshot, Identity, StepBody, StepKind, read_dashboard,
    read_edit, write_dashboard, write_edit,
};
use ceyx_text::normalization::is_nfc;

use crate::sequence::{ContentName, Step, read_content};
use crate::store::{ObjectStore, ReadOutcome, corrupt};

/// The one version of `ceyx.edit` and `ceyx.dashboard` this server reads.
const DOCUMENT_VERSION: &str = "1.0.0";

/// The most bytes of a step, and so of the edit it holds (CON-37.6).
const MOST_STEP_BYTES: u64 = 5_000_000;

/// The greatest depth of a step (CON-37.6).
const DEEPEST_STEP: u32 = 32;

/// The most bytes of a dashboard document in canonical form (CON-2.24).
const MOST_DASHBOARD_BYTES: u64 = 2_000_000;

/// The greatest depth of a dashboard document (CON-2.24).
const DEEPEST_DASHBOARD: u32 = 24;

/// The prefix of an identity before its hexadecimal digits (CON-1.5).
const IDENTITY_PREFIX: &str = "sha256:";

/// The limits of `bytes` and `depth`, which are never zero here.
fn limits(bytes: u64, depth: u32) -> Option<DocumentLimits> {
    Some(DocumentLimits {
        bytes: MaxDocumentBytes::new(bytes)?,
        depth: MaxDepth::new(depth)?,
    })
}

/// The edit `bytes` hold, read strictly as a `ceyx.edit` with the limits of a step, or `None`.
fn edit_from_bytes(bytes: &[u8]) -> Option<EditDocument> {
    let versions = [ContractVersion::parse(DOCUMENT_VERSION)?];
    let limits = limits(MOST_STEP_BYTES, DEEPEST_STEP)?;
    let read = read_document(bytes, ContractName::Edit, &versions, limits, &is_nfc).ok()?;
    read_edit(&read).ok()
}

/// The stored edit of `step` (STO-6.1, CON-5.22): the body of a `change` step read strictly as
/// a `ceyx.edit` that has `stored`.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the step is not a `change`, its body is not such an edit, or it has no
/// `stored` (STO-3.7).
pub(super) fn stored_edit_of(step: &Step) -> Result<EditDocument, Failure> {
    if step.document().kind != StepKind::Change {
        return Err(corrupt());
    }
    let body = step.document().body.as_ref().ok_or_else(corrupt)?;
    edit_from_bytes(&canonical_bytes(&body.as_read))
        .filter(|edit| edit.stored.is_some())
        .ok_or_else(corrupt)
}

/// The body of the step that stores `edit`, the edit as stored (CON-5.22).
///
/// # Errors
///
/// [`Failure::internal`] when `edit` would not read back as a `ceyx.edit` within the limits of a
/// step: a defect of the caller. Nothing is written then.
pub(super) fn step_body_of(edit: &EditDocument) -> Result<StepBody, Failure> {
    let tree = write_edit(edit);
    edit_from_bytes(&canonical_bytes(&tree)).ok_or_else(Failure::internal)?;
    Ok(StepBody {
        contract: ContractName::Edit.as_str().to_owned(),
        contract_version: edit.contract_version.clone(),
        as_read: tree,
    })
}

/// The canonical bytes of `version` (CON-1.5), the bytes of its content (STO-3.1).
pub(super) fn version_bytes(version: &DashboardDocument) -> Vec<u8> {
    canonical_bytes(&write_dashboard(version))
}

/// The `snapshot` that names the content `name` (CON-5.22).
///
/// # Errors
///
/// [`Failure::internal`] when the identity or the generation is not of its form, which
/// [`ContentName`] excludes.
pub(super) fn snapshot_of(name: &ContentName) -> Result<EditSnapshot, Failure> {
    let mut identity = String::from(IDENTITY_PREFIX);
    for byte in name.digest() {
        // Writing to a `String` cannot fail.
        let _ = write!(identity, "{byte:02x}");
    }
    Ok(EditSnapshot {
        generation: SafeInteger::new(i64::from(name.generation())).ok_or_else(Failure::internal)?,
        identity: Identity::parse(&identity).ok_or_else(Failure::internal)?,
    })
}

/// The content `snapshot` names.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the identity is not a SHA-256 or the generation is outside 0 to
/// 999 999.
fn content_of(snapshot: &EditSnapshot) -> Result<ContentName, Failure> {
    let digits = snapshot
        .identity
        .as_str()
        .strip_prefix(IDENTITY_PREFIX)
        .ok_or_else(corrupt)?;
    let mut digest = [0_u8; 32];
    if digits.len() != digest.len() * 2 {
        return Err(corrupt());
    }
    for (index, byte) in digest.iter_mut().enumerate() {
        let pair = digits.get(index * 2..index * 2 + 2).ok_or_else(corrupt)?;
        *byte = u8::from_str_radix(pair, 16).map_err(|_| corrupt())?;
    }
    let generation = u32::try_from(snapshot.generation.get()).map_err(|_| corrupt())?;
    ContentName::new(digest, generation).map_err(|_| corrupt())
}

/// The version the content `name` holds, read strictly as a `ceyx.dashboard` within the limits
/// of CON-2.24.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the content is missing, does not match its name, or is not such a
/// dashboard (STO-3.1, STO-3.4, STO-3.7); otherwise the failure of the store.
pub(super) async fn read_version(
    store: &dyn ObjectStore,
    name: &ContentName,
) -> Result<DashboardDocument, Failure> {
    let ReadOutcome::Found(bytes) = read_content(store, name, MOST_DASHBOARD_BYTES).await? else {
        return Err(corrupt());
    };
    dashboard_from_bytes(&bytes).ok_or_else(corrupt)
}

/// The version the content named by `snapshot` holds, as [`read_version`] reads it.
///
/// # Errors
///
/// As [`read_version`], and `CYX_STO_CORRUPT` when `snapshot` names no content.
pub(super) async fn read_snapshot(
    store: &dyn ObjectStore,
    snapshot: &EditSnapshot,
) -> Result<DashboardDocument, Failure> {
    read_version(store, &content_of(snapshot)?).await
}

/// The dashboard `bytes` hold, read strictly within the limits of CON-2.24, or `None`.
fn dashboard_from_bytes(bytes: &[u8]) -> Option<DashboardDocument> {
    let versions = [ContractVersion::parse(DOCUMENT_VERSION)?];
    let limits = limits(MOST_DASHBOARD_BYTES, DEEPEST_DASHBOARD)?;
    let read = read_document(bytes, ContractName::Dashboard, &versions, limits, &is_nfc).ok()?;
    read_dashboard(&read).ok()
}
