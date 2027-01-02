//! A check that refuses each stream in the middle, as one whose bytes stop being those of a result.

use std::sync::Arc;

use ceyx_accipiter_client::JsonResult;
use ceyx_arrow::ResultColumn;
use ceyx_receipt_check::{
    CheckFuture, CheckReceipts, ExpectedReceipt, ReceiptByIdentifier, ReceiptRefusal, StreamCheck,
    VerifiedReceipt,
};

/// The check of a server, but of a stream only its first half passes.
pub(super) struct RefusingStreams(pub(super) Arc<dyn CheckReceipts>);

impl CheckReceipts for RefusingStreams {
    fn check_json(
        &self,
        result: Arc<JsonResult>,
        expected: ExpectedReceipt,
    ) -> CheckFuture<'_, VerifiedReceipt> {
        self.0.check_json(result, expected)
    }

    fn check_stream(&self, expected: ExpectedReceipt) -> Box<dyn StreamCheck> {
        Box::new(HalfOf(self.0.check_stream(expected)))
    }
}

/// The check of one stream.
struct HalfOf(Box<dyn StreamCheck>);

impl StreamCheck for HalfOf {
    fn push<'a>(&'a mut self, bytes: &'a [u8]) -> CheckFuture<'a, ()> {
        Box::pin(async move {
            self.0.push(&bytes[..bytes.len() / 2]).await?;
            Err(ReceiptRefusal::Invalid)
        })
    }

    fn columns(&self) -> Option<&[ResultColumn]> {
        self.0.columns()
    }

    fn rows(&self) -> u64 {
        self.0.rows()
    }

    fn finish(
        self: Box<Self>,
        receipts: &dyn ReceiptByIdentifier,
    ) -> CheckFuture<'_, VerifiedReceipt> {
        self.0.finish(receipts)
    }
}
