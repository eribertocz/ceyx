//! The check of one stream as it passes.

use std::sync::Arc;

use ceyx_arrow::{ResultColumn, ResultReader, StreamMessage, StreamMessages};

use crate::check::{CheckFuture, ExpectedReceipt, StreamCheck};
use crate::checker::ReceiptChecker;
use crate::fingerprint::{RowSum, RowsForm, Signs};
use crate::ports::ReceiptByIdentifier;
use crate::receipt::FoundResult;
use crate::refusal::ReceiptRefusal;
use crate::verified::VerifiedReceipt;

/// The columns of a stream, and the form of its rows.
struct Head {
    /// The columns.
    columns: Vec<ResultColumn>,
    /// The form of the rows.
    form: Arc<RowsForm>,
}

/// The check of one stream: it holds one message at a time and the sum of the rows that passed,
/// whatever the size of the result (PRF-3.1).
pub(crate) struct RunningCheck {
    /// What checks.
    checker: ReceiptChecker,
    /// What the receipt must say.
    expected: ExpectedReceipt,
    /// The messages of the stream.
    messages: StreamMessages,
    /// The reader of the messages; away while a worker reads one.
    reader: Option<ResultReader>,
    /// The columns, once they were read.
    head: Option<Head>,
    /// The sum of the rows that passed.
    sum: RowSum,
    /// Why the stream was refused, once it was.
    refused: Option<ReceiptRefusal>,
}

impl RunningCheck {
    /// The check by `checker` of a stream whose receipt is the one `expected`.
    pub(crate) fn new(checker: ReceiptChecker, expected: ExpectedReceipt) -> Self {
        Self {
            checker,
            expected,
            messages: StreamMessages::default(),
            reader: Some(ResultReader::default()),
            head: None,
            sum: RowSum::default(),
            refused: None,
        }
    }

    /// Takes the next bytes of the stream.
    async fn take(&mut self, mut bytes: &[u8]) -> Result<(), ReceiptRefusal> {
        while let Some(message) = self.messages.next(&mut bytes)? {
            self.read(message).await?;
        }
        Ok(())
    }

    /// Reads `message` and adds up its rows, on the workers.
    async fn read(&mut self, message: StreamMessage) -> Result<(), ReceiptRefusal> {
        let mut reader = self.reader.take().ok_or(ReceiptRefusal::Invalid)?;
        let reading = self.checker.workers().run(move || {
            let read = reader.read(message);
            (reader, read)
        });
        let (reader, read) = reading.await.ok_or(ReceiptRefusal::Invalid)?;
        let batch = read?;
        if self.head.is_none() {
            let columns = reader.columns().ok_or(ReceiptRefusal::Invalid)?.to_vec();
            let form = RowsForm::of(&columns).ok_or(ReceiptRefusal::Invalid)?;
            self.head = Some(Head {
                columns,
                form: Arc::new(form),
            });
        }
        self.reader = Some(reader);
        if let (Some(batch), Some(head)) = (batch, &self.head) {
            let sum = self.checker.sum_of_batch(&head.form, &batch).await?;
            self.sum.add(&sum).ok_or(ReceiptRefusal::Invalid)?;
        }
        Ok(())
    }

    /// The verdict, once the stream ended.
    async fn verdict(
        self,
        receipts: &dyn ReceiptByIdentifier,
    ) -> Result<VerifiedReceipt, ReceiptRefusal> {
        if let Some(refusal) = self.refused {
            return Err(refusal);
        }
        let head = self
            .head
            .filter(|_| self.messages.is_ended())
            .ok_or(ReceiptRefusal::Invalid)?;
        let receipt = receipts
            .receipt(&self.expected.request_id)
            .await
            .map_err(ReceiptRefusal::NotRead)?
            .ok_or(ReceiptRefusal::Invalid)?;
        let signed = self.checker.signed(&receipt).await?;
        FoundResult::of(&head.columns, Signs::Unknown, &self.sum)
            .and_then(|found| signed.of_result(&receipt, &self.expected, &found))
            .ok_or(ReceiptRefusal::Invalid)
    }
}

impl StreamCheck for RunningCheck {
    fn push<'a>(&'a mut self, bytes: &'a [u8]) -> CheckFuture<'a, ()> {
        Box::pin(async move {
            if self.refused.is_none() {
                // A push that is left in the middle leaves the stream refused.
                self.refused = Some(ReceiptRefusal::Invalid);
                self.refused = self.take(bytes).await.err();
            }
            self.refused.clone().map_or(Ok(()), Err)
        })
    }

    fn columns(&self) -> Option<&[ResultColumn]> {
        self.head.as_ref().map(|head| head.columns.as_slice())
    }

    fn rows(&self) -> u64 {
        self.sum.rows()
    }

    fn finish(
        self: Box<Self>,
        receipts: &dyn ReceiptByIdentifier,
    ) -> CheckFuture<'_, VerifiedReceipt> {
        Box::pin(self.verdict(receipts))
    }
}
