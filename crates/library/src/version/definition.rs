//! What a version holds, read from its content (CON-16.1, STO-3.1): the `ceyx.dashboard` of a
//! dashboard or a pattern, or the `ceyx.panel` of a library panel.

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, Node,
    canonical_bytes, read_document,
};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    DashboardDocument, EntryStateContentName, EntryStateKind, PanelDocument, read_dashboard,
    read_panel, write_dashboard, write_panel,
};
use ceyx_delivery::{Catalog, Deliver, Delivery};
use ceyx_storage::sequence::{ContentName, read_content};
use ceyx_storage::store::{ObjectStore, ReadOutcome};
use ceyx_text::normalization::is_nfc;

/// The one version of `ceyx.dashboard` and `ceyx.panel` this server reads.
const DOCUMENT_VERSION: &str = "1.0.0";

/// The most bytes of a dashboard or a panel document (CON-2.24).
const DOCUMENT_BYTES: u64 = 2_000_000;

/// The greatest depth of a dashboard or a panel document (CON-2.24).
const DOCUMENT_DEPTH: u32 = 24;

/// The content of a version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Definition {
    /// Of a dashboard or a pattern.
    Dashboard(Box<DashboardDocument>),
    /// Of a library panel.
    Panel(Box<PanelDocument>),
}

impl Definition {
    /// The canonical bytes of the document (CON-1.5).
    #[must_use]
    pub fn bytes(&self) -> Vec<u8> {
        canonical_bytes(&self.node())
    }

    /// The document as a tree.
    pub(crate) fn node(&self) -> Node {
        match self {
            Self::Dashboard(dashboard) => write_dashboard(dashboard),
            Self::Panel(panel) => write_panel(panel),
        }
    }

    /// The definition as the person of `catalog` receives it (ROL-4.1, CON-1.25).
    #[must_use]
    pub fn delivered(self, catalog: Option<&Catalog>) -> Self {
        match self {
            Self::Dashboard(dashboard) => {
                Self::Dashboard(Box::new(Delivery.dashboard(catalog, *dashboard)))
            }
            Self::Panel(panel) => Self::Panel(Box::new(Delivery.panel(catalog, *panel))),
        }
    }
}

/// `CYX_STO_CORRUPT`: a stored object is damaged.
pub(super) fn corrupt() -> Failure {
    Failure::new(ErrorCode::STO_CORRUPT)
}

/// The content name `written` holds, as storage takes it.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when it is not one, which its contract excludes.
pub(super) fn content_name(written: &EntryStateContentName) -> Result<ContentName, Failure> {
    let digits = written.sha256.as_bytes();
    let mut digest = [0_u8; 32];
    if digits.len() != digest.len() * 2 {
        return Err(corrupt());
    }
    for (byte, pair) in digest.iter_mut().zip(digits.chunks_exact(2)) {
        let pair = std::str::from_utf8(pair).map_err(|_| corrupt())?;
        *byte = u8::from_str_radix(pair, 16).map_err(|_| corrupt())?;
    }
    let generation = u32::try_from(written.generation.get()).map_err(|_| corrupt())?;
    ContentName::new(digest, generation).map_err(|_| corrupt())
}

/// `bytes` read strictly as the content of an entry of `kind`, or `None`.
fn read_strict(bytes: &[u8], kind: EntryStateKind) -> Option<Definition> {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(DOCUMENT_BYTES)?,
        depth: MaxDepth::new(DOCUMENT_DEPTH)?,
    };
    let versions = [ContractVersion::parse(DOCUMENT_VERSION)?];
    let read = |contract| read_document(bytes, contract, &versions, limits, &is_nfc).ok();
    if kind == EntryStateKind::LibraryPanel {
        let panel = read_panel(&read(ContractName::Panel)?).ok()?;
        return Some(Definition::Panel(Box::new(panel)));
    }
    let dashboard = read_dashboard(&read(ContractName::Dashboard)?).ok()?;
    Some(Definition::Dashboard(Box::new(dashboard)))
}

/// The definition the content `written` of an entry of `kind` holds.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the content is missing, does not match its name or is not such a
/// document (STO-3.1, STO-3.4, STO-3.7); otherwise the failure of the store.
pub(super) async fn read_definition(
    store: &dyn ObjectStore,
    kind: EntryStateKind,
    written: &EntryStateContentName,
) -> Result<Definition, Failure> {
    let name = content_name(written)?;
    let ReadOutcome::Found(bytes) = read_content(store, &name, DOCUMENT_BYTES).await? else {
        return Err(corrupt());
    };
    read_strict(&bytes, kind).ok_or_else(corrupt)
}
