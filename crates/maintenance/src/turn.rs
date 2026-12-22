//! What every turn of one server uses: its writer, its feed and the condemned content of its
//! index, and the notice of a step of a work sequence (STO-5.11, STO-7.4).

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, ReadDocument,
    canonical_bytes, read_document,
};
use ceyx_contracts::error::Failure;
use ceyx_storage::feed::{FeedRecord, FeedWriter, Notice};
use ceyx_storage::removal::CondemnedContent;
use ceyx_storage::sequence::{Step, StepWriter};
use ceyx_text::normalization::is_nfc;
use tokio::sync::Mutex;

use crate::settings::MaintenanceSettings;

/// The one version of the bodies a turn reads.
const BODY_VERSION: &str = "1.0.0";

/// The most bytes of a step, and so of its body (CON-37.6).
const MOST_STEP_BYTES: u64 = 5_000_000;

/// The greatest depth of a step (CON-37.6).
const DEEPEST_STEP: u32 = 32;

/// What the turns of one server share.
#[derive(Clone, Copy)]
pub struct Turns<'a, 'f> {
    /// The writer of the plain steps of the server: its store, clock, randomness and identity.
    pub writer: &'a StepWriter<'a>,
    /// The feed of the server (STO-5.1).
    pub feed: &'a Mutex<FeedWriter<'f>>,
    /// The condemned content the index of the server holds (STO-9.6).
    pub condemned: &'a dyn CondemnedContent,
    /// The settings of the turns.
    pub settings: MaintenanceSettings,
}

impl Turns<'_, '_> {
    /// Writes the notice of the step `step` of a work sequence in the feed (STO-5.11).
    ///
    /// # Errors
    ///
    /// The failure of the feed.
    pub(crate) async fn notice(&self, step: &Step) -> Result<(), Failure> {
        let notice = Notice::WorkStep {
            sequence: step.sequence().clone(),
            number: step.number(),
        };
        let mut feed = self.feed.lock().await;
        feed.write(vec![FeedRecord::Notice(notice)])
            .await
            .failure
            .map_or(Ok(()), Err)
    }
}

/// The body of `step` read strictly as `contract`, or `None` when it holds none.
pub(crate) fn body_of(step: &Step, contract: ContractName) -> Option<ReadDocument> {
    let body = step.document().body.as_ref()?;
    if body.contract != contract.as_str() {
        return None;
    }
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(MOST_STEP_BYTES)?,
        depth: MaxDepth::new(DEEPEST_STEP)?,
    };
    let versions = [ContractVersion::parse(BODY_VERSION)?];
    read_document(
        &canonical_bytes(&body.as_read),
        contract,
        &versions,
        limits,
        &is_nfc,
    )
    .ok()
}
