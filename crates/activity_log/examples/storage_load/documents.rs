//! The documents of the measurement (STO-12.3): the first version of every draft and the edits
//! of the authors, made from published examples, and the key of an edit read back from its step.

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentIdentity, DocumentLimits, MaxDepth, MaxDocumentBytes,
    Node, canonical_bytes, read_document,
};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    DashboardDocument, EditDocument, Identity, read_dashboard, read_edit, write_dashboard,
};
use ceyx_crypto::sha256;
use ceyx_storage::draft::ApplyEdit;
use ceyx_storage::sequence::Step;
use ceyx_text::normalization::is_nfc;

/// The first version of every draft: a published example of `ceyx.dashboard`.
const FIRST_VERSION: &[u8] =
    include_bytes!("../../../../contracts/examples/ceyx.dashboard/sales_overview.json");

/// The edit every edit is made from: a published example of `ceyx.edit`.
const EDIT: &[u8] =
    include_bytes!("../../../../contracts/examples/ceyx.edit/new_tab_and_layout_changes.json");

/// The version of both contracts.
const VERSION: &str = "1.0.0";

/// The most bytes of a document read here (CON-2.24).
const MOST_BYTES: u64 = 2_000_000;

/// The greatest depth of a document read here (CON-2.24).
const DEEPEST: u32 = 24;

/// The property of an edit that holds its key (CON-5).
const KEY: &str = "key";

/// The tree of `bytes`, read strictly as `contract`.
///
/// # Errors
///
/// [`Failure::internal`] when the example does not read: a defect of the program.
fn read_example(
    bytes: &[u8],
    contract: ContractName,
) -> Result<ceyx_contracts::document::ReadDocument, Failure> {
    let version = ContractVersion::parse(VERSION).ok_or_else(Failure::internal)?;
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(MOST_BYTES).ok_or_else(Failure::internal)?,
        depth: MaxDepth::new(DEEPEST).ok_or_else(Failure::internal)?,
    };
    read_document(bytes, contract, &[version], limits, &is_nfc).map_err(|_| Failure::internal())
}

/// The canonical bytes of the first version of every draft, the bytes of its content.
///
/// # Errors
///
/// [`Failure::internal`] when the example does not read.
pub(crate) fn first_version() -> Result<Vec<u8>, Failure> {
    let read = read_example(FIRST_VERSION, ContractName::Dashboard)?;
    let version = read_dashboard(&read).map_err(|_| Failure::internal())?;
    Ok(canonical_bytes(&write_dashboard(&version)))
}

/// The edit every edit is made from: the example without its `restore_point`, so that only
/// the snapshots of every 50 edits are written (STO-6.1).
///
/// # Errors
///
/// [`Failure::internal`] when the example does not read.
pub(crate) fn edit_template() -> Result<EditDocument, Failure> {
    let read = read_example(EDIT, ContractName::Edit)?;
    let edit = read_edit(&read).map_err(|_| Failure::internal())?;
    Ok(EditDocument {
        restore_point: None,
        ..edit
    })
}

/// The edit `template` with `key`, made on `version`: its `base` is the identity of `version`.
///
/// # Errors
///
/// [`Failure::internal`] when the identity is not of its form.
pub(crate) fn edit_on(
    template: &EditDocument,
    version: &DashboardDocument,
    key: String,
) -> Result<EditDocument, Failure> {
    let bytes = canonical_bytes(&write_dashboard(version));
    let identity = DocumentIdentity::of(&bytes, &sha256);
    Ok(EditDocument {
        base: Identity::parse(identity.as_str()).ok_or_else(Failure::internal)?,
        key: Some(key),
        ..template.clone()
    })
}

/// The key of the edit `step` holds, or `None` for a step without one.
pub(crate) fn key_of(step: &Step) -> Option<String> {
    let body = step.document().body.as_ref()?;
    let Node::Object(properties) = &body.as_read else {
        return None;
    };
    properties.iter().find_map(|(name, value)| match value {
        Node::Text(key) if name == KEY => Some(key.clone()),
        _ => None,
    })
}

/// Applying an edit as the measurement does: the version unchanged, since storage never
/// interprets operations (STO-6.2) and only the bytes of the edits matter.
pub(crate) struct Unchanged;

impl ApplyEdit for Unchanged {
    fn apply(
        &self,
        version: &DashboardDocument,
        _edit: &EditDocument,
    ) -> Result<DashboardDocument, Failure> {
        Ok(version.clone())
    }
}
