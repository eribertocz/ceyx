//! The check of a result against its receipt.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use ceyx_accipiter_client::{JsonResult, RequestIdentifier, SessionIdentifier};
use ceyx_arrow::ResultColumn;

use crate::ports::ReceiptByIdentifier;
use crate::refusal::ReceiptRefusal;
use crate::verified::VerifiedReceipt;

/// What of a result an answer brings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultPart {
    /// The whole result: a receipt of a page is not its own.
    Whole,
    /// A page of a set of pages, which has a fingerprint of its own (RCT-2.3).
    Page,
}

/// What the receipt of a result must say (RCT-2.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpectedReceipt {
    /// The identifier of the answer that delivered the result.
    pub request_id: RequestIdentifier,
    /// The open session.
    pub session: SessionIdentifier,
    /// What of the result the answer brings.
    pub part: ResultPart,
}

/// The future of a check.
pub type CheckFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, ReceiptRefusal>> + Send + 'a>>;

/// Checks results against their receipts. The fingerprints are computed on the bounded workers of
/// RCT-2.6, never on the threads that serve requests.
pub trait CheckReceipts: Send + Sync {
    /// Checks a whole result in `json`.
    ///
    /// # Errors
    ///
    /// [`ReceiptRefusal`]: the result is not delivered.
    fn check_json(
        &self,
        result: Arc<JsonResult>,
        expected: ExpectedReceipt,
    ) -> CheckFuture<'_, VerifiedReceipt>;

    /// Starts the check of a result in `arrow`.
    fn check_stream(&self, expected: ExpectedReceipt) -> Box<dyn StreamCheck>;
}

/// The check of one stream as it passes, in constant memory (RCT-2.3).
pub trait StreamCheck: Send {
    /// Takes `bytes`, the next ones of the stream, cut anywhere. The caller hands the same bytes
    /// over, and the verdict comes after them (CON-10.2).
    ///
    /// # Errors
    ///
    /// [`ReceiptRefusal::Invalid`] when they are not those of a result.
    fn push<'a>(&'a mut self, bytes: &'a [u8]) -> CheckFuture<'a, ()>;

    /// The columns of the stream, once the bytes that hold them were pushed: what the `head` of the
    /// answer needs before the first rows are handed over (CON-10.16).
    fn columns(&self) -> Option<&[ResultColumn]>;

    /// The rows that passed: once the stream ended well, all of them.
    fn rows(&self) -> u64;

    /// Ends the stream, reads its receipt by `receipts` and gives the verdict (RCT-2.7).
    ///
    /// # Errors
    ///
    /// [`ReceiptRefusal`]: the browser is told `failed` and drops the stream.
    fn finish(
        self: Box<Self>,
        receipts: &dyn ReceiptByIdentifier,
    ) -> CheckFuture<'_, VerifiedReceipt>;
}
