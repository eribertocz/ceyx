//! The check of results: the receipt, then the fingerprint, on the workers.

use std::sync::Arc;

use ceyx_accipiter_client::{CompactReceipt, JsonResult};
use ceyx_arrow::ResultBatch;

use crate::check::{CheckFuture, CheckReceipts, ExpectedReceipt, StreamCheck};
use crate::fingerprint::{RowSum, RowsForm, Signs};
use crate::keyring::ReceiptKeyring;
use crate::receipt::{FoundResult, SignedReceipt};
use crate::refusal::ReceiptRefusal;
use crate::stream::RunningCheck;
use crate::verified::VerifiedReceipt;
use crate::workers::FingerprintWorkers;

/// The rows a worker adds up before it takes others: a few milliseconds of work, so that the
/// results in course share the workers.
const ROWS_AT_ONCE: usize = 128;

/// The check of results against the receipts Accipiter signed. A clone shares the keys and the
/// workers.
#[derive(Clone)]
pub struct ReceiptChecker {
    /// The keys.
    keyring: Arc<ReceiptKeyring>,
    /// The workers.
    workers: FingerprintWorkers,
}

impl ReceiptChecker {
    /// A check with the keys of `keyring`, whose fingerprints are computed by `workers`. Interactive
    /// work and exports share the keys, and have workers of their own (PRF-3.3).
    #[must_use]
    pub const fn new(keyring: Arc<ReceiptKeyring>, workers: FingerprintWorkers) -> Self {
        Self { keyring, workers }
    }

    /// The workers.
    pub(crate) const fn workers(&self) -> &FingerprintWorkers {
        &self.workers
    }

    /// What `receipt` says, once its signature and its key are verified.
    pub(crate) async fn signed(
        &self,
        receipt: &CompactReceipt,
    ) -> Result<SignedReceipt, ReceiptRefusal> {
        self.keyring.verify(&receipt.0).await
    }

    /// The sum of the rows of `result`.
    async fn sum_of(&self, result: &Arc<JsonResult>) -> Result<RowSum, ReceiptRefusal> {
        let form = RowsForm::of(&result.columns).ok_or(ReceiptRefusal::Invalid)?;
        let form = Arc::new(form);
        let works = (0..result.rows.len()).step_by(ROWS_AT_ONCE).map(|first| {
            let (form, result) = (Arc::clone(&form), Arc::clone(result));
            move || form.sum(result.rows.iter().skip(first).take(ROWS_AT_ONCE).map(Some))
        });
        self.added(works).await
    }

    /// The sum of the rows of `batch`, which are of `form`.
    pub(crate) async fn sum_of_batch(
        &self,
        form: &Arc<RowsForm>,
        batch: &ResultBatch,
    ) -> Result<RowSum, ReceiptRefusal> {
        let works = (0..batch.rows()).step_by(ROWS_AT_ONCE).map(|first| {
            let (form, batch) = (Arc::clone(form), batch.clone());
            move || {
                let last = batch.rows().min(first + ROWS_AT_ONCE);
                form.sum((first..last).map(|place| batch.row(place).ok()))
            }
        });
        self.added(works).await
    }

    /// The sum of what every one of `works` adds up.
    async fn added<Work>(
        &self,
        works: impl Iterator<Item = Work> + Send,
    ) -> Result<RowSum, ReceiptRefusal>
    where
        Work: FnOnce() -> Option<RowSum> + Send + 'static,
    {
        let mut total = Some(RowSum::default());
        self.workers
            .run_every(works, |part| {
                total = total.take().and_then(|mut total| {
                    total.add(&part.flatten()?)?;
                    Some(total)
                });
            })
            .await;
        total.ok_or(ReceiptRefusal::Invalid)
    }
}

impl CheckReceipts for ReceiptChecker {
    fn check_json(
        &self,
        result: Arc<JsonResult>,
        expected: ExpectedReceipt,
    ) -> CheckFuture<'_, VerifiedReceipt> {
        Box::pin(async move {
            if result.request_id != expected.request_id {
                return Err(ReceiptRefusal::Invalid);
            }
            let signed = self.signed(&result.receipt).await?;
            let sum = self.sum_of(&result).await?;
            FoundResult::of(&result.columns, Signs::Known, &sum)
                .and_then(|found| signed.of_result(&result.receipt, &expected, &found))
                .ok_or(ReceiptRefusal::Invalid)
        })
    }

    fn check_stream(&self, expected: ExpectedReceipt) -> Box<dyn StreamCheck> {
        Box::new(RunningCheck::new(self.clone(), expected))
    }
}
