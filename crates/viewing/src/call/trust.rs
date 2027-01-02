//! What the receipts of an answer say together (CON-10.7).

use ceyx_contracts::generated::{
    Instant, PanelResultConfidence, PanelResultNoticesItem, PanelResultReceipt,
    PanelResultReceiptRole,
};
use ceyx_receipt_check::VerifiedReceipt;

/// What the receipts of an answer say together (CON-10.7).
pub(super) struct Trust {
    /// Each receipt with its role.
    pub(super) receipts: Vec<PanelResultReceipt>,
    /// The oldest moment of the data, none when one has none.
    pub(super) data_as_of: Option<Instant>,
    /// The weakest confidence.
    pub(super) confidence: PanelResultConfidence,
    /// Every notice, once.
    pub(super) notices: Vec<PanelResultNoticesItem>,
}

/// An instant as the contracts write it, as something that is ordered: its seconds, then its
/// fraction.
pub(super) fn ordered(instant: &Instant) -> (&str, &str) {
    let text = instant.as_str().trim_end_matches('Z');
    let (seconds, fraction) = text.split_once('.').unwrap_or((text, ""));
    (seconds, fraction.trim_end_matches('0'))
}

/// How weak `confidence` is.
const fn weakness(confidence: PanelResultConfidence) -> u8 {
    match confidence {
        PanelResultConfidence::Verifiable => 0,
        PanelResultConfidence::VerifiableWithWarnings => 1,
        PanelResultConfidence::NotReproducible => 2,
    }
}

impl Trust {
    /// What `receipts` say; `None` without one.
    pub(super) fn of(receipts: &[(PanelResultReceiptRole, &VerifiedReceipt)]) -> Option<Self> {
        let verified = || receipts.iter().map(|(_, receipt)| *receipt);
        let moments: Option<Vec<&Instant>> = verified().map(VerifiedReceipt::data_as_of).collect();
        let oldest = moments.and_then(|moments| {
            let oldest = moments.into_iter().min_by_key(|instant| ordered(instant));
            oldest.cloned()
        });
        let weakest = verified()
            .map(VerifiedReceipt::confidence)
            .max_by_key(|confidence| weakness(*confidence))?;
        let is_said = |notice: &PanelResultNoticesItem| {
            verified().any(|receipt| receipt.notices().contains(notice))
        };
        Some(Self {
            receipts: receipts
                .iter()
                .map(|(role, receipt)| PanelResultReceipt {
                    from_cache: receipt.from_cache(),
                    id: receipt.request_id().0.clone(),
                    receipt: receipt.receipt().0.clone(),
                    role: *role,
                })
                .collect(),
            data_as_of: oldest,
            confidence: weakest,
            notices: PanelResultNoticesItem::ALL
                .into_iter()
                .filter(is_said)
                .collect(),
        })
    }
}
