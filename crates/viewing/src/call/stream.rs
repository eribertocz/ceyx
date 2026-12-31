//! The rows of a query as they pass: checked first, then handed over, never held (CON-10.2, PRF-3.1),
//! and the receipt read after the end marker (RCT-2.7).

use std::time::Duration;

use ceyx_accipiter_client::{CallReport, RequestIdentifier, ResultStream};
use ceyx_arrow::{ResultColumn, ResultReader, StreamMessages};
use ceyx_context_calculations::MOST_ROWS;
use ceyx_contracts::document::AccipiterValue;
use ceyx_contracts::error::Failure;
use ceyx_limits::SentQuery;
use ceyx_receipt_check::{ExpectedReceipt, ReceiptByIdentifier, ReceiptFuture};

use tokio::sync::OwnedSemaphorePermit;

use super::outcome::{Answered, AnsweredRows, KeptRows, QueryFailure, Step};
use super::query::{QueryTask, rejected_for_a_limit};
use crate::failure::ViewingFailure;
use crate::records::QueryOutcome;

/// The most bytes of a result kept to calculate from (PRF-3.4).
const MOST_KEPT_BYTES: usize = 8 << 20;

/// The rows of a stream, kept until they are over the bound of PRF-3.4.
struct Keeping {
    /// The messages of the stream.
    messages: StreamMessages,
    /// Their reader.
    reader: ResultReader,
    /// The bytes that passed.
    bytes: usize,
    /// The rows; `None` once they are over the bound.
    rows: Option<Vec<Vec<AccipiterValue>>>,
}

impl Keeping {
    /// Nothing kept yet.
    fn new() -> Self {
        Self {
            messages: StreamMessages::default(),
            reader: ResultReader::default(),
            bytes: 0,
            rows: Some(Vec::new()),
        }
    }

    /// Takes the next `bytes` of the stream.
    fn take(&mut self, bytes: &[u8]) {
        self.bytes = self.bytes.saturating_add(bytes.len());
        let Some(rows) = self.rows.take() else {
            return;
        };
        if self.bytes <= MOST_KEPT_BYTES {
            self.rows = self.read(rows, bytes);
        }
    }

    /// `rows` with those of `bytes`, or `None` over the bound: what is not a result is refused by the
    /// check of the stream, not here.
    fn read(
        &mut self,
        mut rows: Vec<Vec<AccipiterValue>>,
        mut bytes: &[u8],
    ) -> Option<Vec<Vec<AccipiterValue>>> {
        while let Some(message) = self.messages.next(&mut bytes).ok()? {
            let Some(batch) = self.reader.read(message).ok()? else {
                continue;
            };
            if rows.len() + batch.rows() > MOST_ROWS {
                return None;
            }
            for place in 0..batch.rows() {
                rows.push(batch.row(place).ok()?);
            }
        }
        Some(rows)
    }

    /// What was kept.
    fn kept(self) -> Option<KeptRows> {
        Some(KeptRows {
            columns: self.reader.columns()?.to_vec(),
            rows: self.rows?,
        })
    }
}

/// The bytes that came before the columns were known, which follow the `head` (CON-10.16); `None` once
/// they left.
struct Early(Option<Vec<u8>>);

impl QueryTask {
    /// Hands over `next`, the next checked bytes of a stream whose columns are `columns` once known, to the
    /// asks that receive its rows: first the columns, with the `places` of the stream.
    async fn hand_over(
        &self,
        next: Vec<u8>,
        columns: Option<&[ResultColumn]>,
        (early, places): (&mut Early, &mut Option<OwnedSemaphorePermit>),
    ) -> Result<(), QueryFailure> {
        let rows = if let Some(mut before) = early.0.take() {
            before.extend_from_slice(&next);
            let Some(columns) = columns else {
                early.0 = Some(before);
                return Ok(());
            };
            let columns = Step::Columns(self.position, columns.to_vec(), places.take());
            self.tell(columns).await?;
            before
        } else {
            next
        };
        self.tell(Step::Rows(self.position, rows)).await
    }

    /// Hands over the rows of `stream` as they pass its check, and gives the verdict: that of the
    /// receipt `expected`, read once the stream ended. `place`, that of the query in Accipiter, is
    /// given back then, since the receipt is one more request of the person (RCT-2.7); `places`, those
    /// of the stream, go to the asks with its columns.
    pub(super) async fn passed(
        &self,
        stream: ResultStream,
        expected: ExpectedReceipt,
        (place, mut places): (SentQuery, Option<OwnedSemaphorePermit>),
        report: CallReport,
    ) -> Result<Answered, QueryFailure> {
        let started = self.context.ports.clock.monotonic();
        let ResultStream {
            request_id,
            mut bytes,
        } = stream;
        let mut check = self.context.ports.receipts.check_stream(expected);
        let mut keeping = self.r#use.keeps_rows.then(Keeping::new);
        let mut early = Early(Some(Vec::new()));
        let with_rows = |passed: Duration| CallReport {
            waited: report.waited.saturating_add(passed),
            ..report
        };
        loop {
            let next = match bytes.next().await {
                Ok(Some(next)) => next,
                Ok(None) => break,
                Err(failure) => {
                    let report = with_rows(self.context.since(started));
                    self.count(QueryOutcome::Failed(failure.class()), report);
                    return Err(self.failed(failure, report));
                }
            };
            if let Err(refusal) = check.push(&next).await {
                return Err(self.refused(refusal, &request_id).await);
            }
            if let Some(keeping) = &mut keeping {
                keeping.take(&next);
            }
            if self.r#use.streams > 0 {
                let left = (&mut early, &mut places);
                self.hand_over(next, check.columns(), left).await?;
            }
        }
        drop(bytes);
        drop(place);
        let report = with_rows(self.context.since(started));
        self.count(QueryOutcome::Answered, report);
        let count = check.rows();
        match check.finish(&ReceiptOfPerson(self)).await {
            Ok(receipt) => Ok(Answered {
                receipt,
                rows: AnsweredRows::Passed {
                    count,
                    kept: keeping.and_then(Keeping::kept),
                },
            }),
            Err(refusal) => Err(self.refused(refusal, &request_id).await),
        }
    }

    /// Tells the call `step`, waiting while the browser takes no more.
    async fn tell(&self, step: Step) -> Result<(), QueryFailure> {
        // Nobody listens once the call ended: this task is about to be dropped.
        let told = self.steps.send(step).await;
        told.map_err(|_| QueryFailure::Failed(ViewingFailure::Ceyx(Failure::internal())))
    }
}

/// Reads the receipt of a stream as the person of the call, in the queue of their requests
/// (CON-9.13).
struct ReceiptOfPerson<'a>(&'a QueryTask);

impl ReceiptByIdentifier for ReceiptOfPerson<'_> {
    fn receipt<'a>(&'a self, request: &'a RequestIdentifier) -> ReceiptFuture<'a> {
        Box::pin(async move {
            let context = &self.0.context;
            let of_ceyx = ceyx_accipiter_client::CallFailure::Call;
            let mut waiting = context.join().map_err(of_ceyx)?;
            loop {
                let place = waiting.turn().await;
                let pass = context.ports.sessions.pass(&context.reader.session);
                let pass = pass.await.map_err(of_ceyx)?;
                let called = context.ports.accipiter.receipt(&pass.caller, request).await;
                match called.outcome {
                    Err(failure) => match rejected_for_a_limit(&failure) {
                        Some(wait) => waiting = place.rejected(wait),
                        None => return Err(failure),
                    },
                    found => return found,
                }
            }
        })
    }
}
