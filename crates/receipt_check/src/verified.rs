//! A verified receipt.

use ceyx_accipiter_client::{CompactReceipt, RequestIdentifier};
use ceyx_contracts::generated::{Instant, PanelResultConfidence, PanelResultNoticesItem};

/// A receipt whose signature was verified and whose result was found to be the one it signs
/// (RCT-2.1 to RCT-2.4), with what the answer of a panel takes from it (CON-10.7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifiedReceipt {
    /// The receipt, as Accipiter signed it (RCT-1.2).
    pub(crate) receipt: CompactReceipt,
    /// The identifier of the answer it is of.
    pub(crate) request_id: RequestIdentifier,
    /// The label of each column, in the order of the result.
    pub(crate) labels: Vec<Option<String>>,
    /// The moment of its data, none for live data.
    pub(crate) data_as_of: Option<Instant>,
    /// Its confidence.
    pub(crate) confidence: PanelResultConfidence,
    /// Its notices.
    pub(crate) notices: Vec<PanelResultNoticesItem>,
    /// Whether the result came from the cache of Accipiter.
    pub(crate) from_cache: bool,
}

impl VerifiedReceipt {
    /// The receipt, byte for byte as Accipiter signed it.
    #[must_use]
    pub const fn receipt(&self) -> &CompactReceipt {
        &self.receipt
    }

    /// The identifier of the answer it is of.
    #[must_use]
    pub const fn request_id(&self) -> &RequestIdentifier {
        &self.request_id
    }

    /// The label of each column, in the order of the result.
    #[must_use]
    pub fn labels(&self) -> &[Option<String>] {
        &self.labels
    }

    /// The moment of its data, `None` for live data.
    #[must_use]
    pub const fn data_as_of(&self) -> Option<&Instant> {
        self.data_as_of.as_ref()
    }

    /// Its confidence.
    #[must_use]
    pub const fn confidence(&self) -> PanelResultConfidence {
        self.confidence
    }

    /// Its notices.
    #[must_use]
    pub fn notices(&self) -> &[PanelResultNoticesItem] {
        &self.notices
    }

    /// Whether the result came from the cache of Accipiter.
    #[must_use]
    pub const fn from_cache(&self) -> bool {
        self.from_cache
    }
}
