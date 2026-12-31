//! The rows of a query as they pass: checked first, then handed over, never held (CON-10.2, PRF-3.1),
//! and the receipt read after the end marker (RCT-2.7).

use ceyx_accipiter_client::{
    CallFailure, CallReport, CompactReceipt, RequestIdentifier, ResultStream,
};
use ceyx_arrow::ResultColumn;
use ceyx_contracts::error::{ErrorClass, Failure};
use ceyx_limits::SentQuery;
use ceyx_receipt_check::{ExpectedReceipt, ReceiptByIdentifier, ReceiptFuture};

use tokio::sync::OwnedSemaphorePermit;

use super::keeping::Keeping;
use super::outcome::{Answered, AnsweredRows, QueryFailure, Step};
use super::query::{QueryTask, rejected_for_a_limit};
use crate::failure::ViewingFailure;
use crate::records::QueryOutcome;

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
        let (request_id, mut bytes) = (stream.request_id, stream.bytes);
        let mut check = self.context.ports.receipts.check_stream(expected);
        let left = &self.context.kept_bytes;
        let mut keeping = self.r#use.keeps_rows.then(|| Keeping::new(left));
        let mut early = Early(Some(Vec::new()));
        let until_now = || CallReport {
            waited: report.waited.saturating_add(self.context.since(started)),
            ..report
        };
        // Accipiter answered it, whatever its check says (ADM-6.11).
        let answered = || self.count(QueryOutcome::Answered, until_now());
        loop {
            let next = match bytes.next().await {
                Ok(Some(next)) => next,
                Ok(None) => break,
                Err(failure) => {
                    let report = until_now();
                    self.count(QueryOutcome::Failed(failure.class()), report);
                    return Err(self.failed(failure, report));
                }
            };
            if let Err(refusal) = check.push(&next).await {
                answered();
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
        drop((bytes, place));
        answered();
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

impl ReceiptOfPerson<'_> {
    /// Asks Accipiter once the receipt of `request`, and once more with a renewed token when it refuses
    /// the one of the person (ERR-3.4).
    async fn asked(
        &self,
        request: &RequestIdentifier,
    ) -> Result<Option<CompactReceipt>, CallFailure> {
        let context = &self.0.context;
        let (sessions, session) = (&context.ports.sessions, &context.reader.session);
        let accipiter = &context.ports.accipiter;
        let pass = sessions.pass(session).await.map_err(CallFailure::Call)?;
        let outcome = accipiter.receipt(&pass.caller, request).await.outcome;
        match outcome {
            Err(failure) if failure.class() == ErrorClass::NotSignedIn => {
                let renewed = sessions.renewed(session, &pass).await;
                let renewed = renewed.map_err(CallFailure::Call)?;
                accipiter.receipt(&renewed.caller, request).await.outcome
            }
            outcome => outcome,
        }
    }
}

impl ReceiptByIdentifier for ReceiptOfPerson<'_> {
    fn receipt<'a>(&'a self, request: &'a RequestIdentifier) -> ReceiptFuture<'a> {
        Box::pin(async move {
            let mut waiting = self.0.context.join().map_err(CallFailure::Call)?;
            loop {
                let place = waiting.turn().await;
                match self.asked(request).await {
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
