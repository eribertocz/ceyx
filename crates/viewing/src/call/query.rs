//! One query of a call: its turn in the queue of the person, its call to Accipiter, and what the check
//! of its receipt says (CON-9.13, CON-9.15, RCT-2).

use std::sync::Arc;

use ceyx_accipiter_client::{
    CallFailure, CallReport, Caller, JsonResult, QueryAnswer, QueryRequest, RequestIdentifier,
    ResultFormat, ResultStream,
};
use ceyx_contracts::error::{ErrorClass, ErrorCode, Failure, RetryAfterSeconds};
use ceyx_contracts::generated::PanelResultNotCurrentReason;
use ceyx_limits::{SentQuery, WaitingQuery};
use ceyx_planner::{PlannedQuery, PlannedRequest, QueryPosition};
use ceyx_receipt_check::{ExpectedReceipt, ReceiptRefusal, ResultPart};
use ceyx_sign_in::session::{OpeningChange, StoredOpening};
use tokio::sync::OwnedSemaphorePermit;
use tokio::sync::mpsc::Sender;

use super::context::CallContext;
use super::outcome::{Answered, AnsweredRows, Entry, QueryEnd, QueryFailure, QueryUse, Step};
use crate::failure::ViewingFailure;
use crate::opening::{NotCurrent, Reopened, ends_a_session, reopened};
use crate::pass::as_reader;
use crate::records::QueryOutcome;
use crate::server::AccipiterPass;

/// The codes of a query Accipiter rejects for a limit: it goes back to the head of its queue, and the
/// panel shows no error (CON-9.13, PRF-6.15).
const REJECTED_FOR_A_LIMIT: [&str; 2] = ["ACC_LIM_CONCURRENCY", "ACC_LIM_RATE"];

/// The code of a result the planner asked in `json` and does not fit there: a defect of Ceyx, and the
/// query is asked once more in `arrow` (CON-10.2).
const TOO_LARGE_FOR_JSON: &str = "ACC_REC_RESULT_FORMAT_TOO_LARGE";

/// The code of a ticket Accipiter does not know any more: the session is opened again.
const TICKET_INVALID: &str = "ACC_SES_TICKET_INVALID";

/// The most streams of an opening open at once (PRF-3.15).
const MOST_STREAMS: u32 = 4;

/// One query while it lasts. Dropping it leaves the queue, and closes its call to Accipiter, which
/// cancels it there (CON-9.5).
pub(crate) struct QueryTask {
    /// The call.
    pub(crate) context: Arc<CallContext>,
    /// Its position in the plan.
    pub(crate) position: QueryPosition,
    /// What the call asks of it.
    pub(crate) r#use: QueryUse,
    /// Where it tells what it finds.
    pub(crate) steps: Sender<Step>,
}

/// What Accipiter answered, before its check.
enum Arrived {
    /// The whole result.
    Whole(JsonResult, bool),
    /// The result as it arrives.
    Stream(ResultStream),
}

/// How one sending of a query ended.
enum Sending {
    /// It is over.
    Over(Result<Answered, QueryFailure>),
    /// It is to be asked again in `arrow`.
    InArrow,
}

/// Why an opening whose session, opened again, ended at once with `failure` cannot go on.
fn gone_again(failure: &CallFailure) -> NotCurrent {
    NotCurrent {
        reason: PanelResultNotCurrentReason::PublicationGone,
        error: match failure {
            CallFailure::Neighbor(error) => Some(error.clone()),
            CallFailure::Call(_) => None,
        },
    }
}

impl QueryTask {
    /// The query.
    fn query(&self) -> Option<&PlannedQuery> {
        self.context.plan.queries.get(self.position.0)
    }

    /// Runs the query from its `entry` to its end, and tells it.
    pub(crate) async fn run(self, entry: Entry) {
        let started = self.context.ports.clock.monotonic();
        let outcome = self.ended(entry).await;
        let end = QueryEnd {
            outcome,
            waited: self.context.since(started),
        };
        // The call that ended listens no more.
        let _ended = self
            .steps
            .send(Step::Ended(self.position, Box::new(end)))
            .await;
    }

    /// The end of the query.
    async fn ended(&self, entry: Entry) -> Result<Answered, QueryFailure> {
        let mut entry = entry;
        let mut in_arrow = false;
        loop {
            let (waiting, places) = self.entered(entry).await?;
            match self.sent((waiting, places), in_arrow).await {
                Sending::Over(outcome) => return outcome,
                Sending::InArrow if in_arrow => return Err(Failure::internal().into()),
                Sending::InArrow => {
                    in_arrow = true;
                    entry = Entry::AwaitsStream;
                }
            }
        }
    }

    /// The query in its queue, with the place of its stream when it needs one.
    async fn entered(
        &self,
        entry: Entry,
    ) -> Result<(WaitingQuery, Option<OwnedSemaphorePermit>), Failure> {
        match entry {
            Entry::Joins(waiting, places) => Ok((waiting?, places)),
            // A result asked in `json` that more asks share than streams may be open cannot be asked
            // again as a stream: the plan was wrong twice.
            Entry::AwaitsStream if self.r#use.streams > MOST_STREAMS => Err(Failure::internal()),
            Entry::AwaitsStream => {
                let places = Arc::clone(&self.context.live.streams);
                let permit = places.acquire_many_owned(self.r#use.streams).await;
                let permit = permit.map_err(|_| Failure::internal())?;
                Ok((self.context.join()?, Some(permit)))
            }
        }
    }

    /// Sends the query once its turn comes, and again when Accipiter rejects it for a limit, when its
    /// session is opened again and when its token is renewed, once each.
    async fn sent(
        &self,
        (waiting, places): (WaitingQuery, Option<OwnedSemaphorePermit>),
        in_arrow: bool,
    ) -> Sending {
        let mut place = waiting.turn().await;
        let (mut is_reopened, mut is_renewed) = (false, false);
        loop {
            let (pass, opening) = match self.credentials().await {
                Ok(credentials) => credentials,
                Err(failure) => return Sending::Over(Err(failure.into())),
            };
            let (outcome, report) = self.asked(&pass, &opening, in_arrow).await;
            let failure = match outcome {
                Ok(arrived) => {
                    return Sending::Over(
                        self.checked(arrived, (place, places), (&opening, report))
                            .await,
                    );
                }
                Err(failure) => failure,
            };
            self.count(QueryOutcome::Failed(failure.class()), report);
            if let Some(wait) = rejected_for_a_limit(&failure) {
                place = place.rejected(wait).turn().await;
                continue;
            }
            let is_ended = ends_a_session(&failure) || is_code(&failure, TICKET_INVALID);
            let handled = if is_ended && is_reopened {
                Err(QueryFailure::NotCurrent(gone_again(&failure)))
            } else if is_ended {
                is_reopened = true;
                self.reopen(&opening).await
            } else if failure.class() == ErrorClass::NotSignedIn && !is_renewed {
                is_renewed = true;
                self.renew(&pass).await
            } else if is_code(&failure, TOO_LARGE_FOR_JSON) {
                self.note_defect(&failure, true);
                return Sending::InArrow;
            } else {
                self.note_defect(&failure, false);
                Err(self.failed(failure, report))
            };
            if let Err(failure) = handled {
                return Sending::Over(Err(failure));
            }
        }
    }

    /// The token of the person and the opening, as they are now.
    async fn credentials(&self) -> Result<(AccipiterPass, StoredOpening), Failure> {
        let (context, session) = (&self.context, &self.context.reader.session);
        let sessions = &context.ports.sessions;
        let pass = sessions.pass(session).await?;
        let opening = sessions.opening(session, &context.open).await?;
        let not_found = || Failure::new(ErrorCode::VIEW_OPEN_NOT_FOUND);
        Ok((pass, opening.ok_or_else(not_found)?))
    }

    /// Asks Accipiter the query, in `arrow` when the plan says so or it is asked `in_arrow`.
    async fn asked(
        &self,
        pass: &AccipiterPass,
        opening: &StoredOpening,
        in_arrow: bool,
    ) -> (Result<Arrived, CallFailure>, CallReport) {
        let (accipiter, capabilities) = (&self.context.ports.accipiter, &self.context.capabilities);
        let (caller, ticket) = (&pass.caller, &opening.ticket);
        match self.query().map(|query| &query.request) {
            None => (
                Err(CallFailure::Call(Failure::internal())),
                CallReport::default(),
            ),
            Some(PlannedRequest::Values(values)) => {
                let ended = accipiter.values(caller, ticket, capabilities, values).await;
                let outcome = ended.outcome;
                let arrived = outcome.map(|it| Arrived::Whole(it.result, it.may_have_more));
                (arrived, ended.report)
            }
            Some(PlannedRequest::Query(query)) => {
                let format = if in_arrow {
                    ResultFormat::Arrow
                } else {
                    query.format
                };
                let query = QueryRequest {
                    body: query.body.clone(),
                    format,
                };
                let ended = accipiter.query(caller, ticket, capabilities, &query).await;
                let arrived = ended.outcome.map(|answer| match answer {
                    QueryAnswer::Json(result) => Arrived::Whole(result, false),
                    QueryAnswer::Arrow(stream) => Arrived::Stream(stream),
                });
                (arrived, ended.report)
            }
        }
    }

    /// The verdict on what `arrived` in the session of `opening`; `place` is given back as soon as
    /// Accipiter sent it all.
    async fn checked(
        &self,
        arrived: Arrived,
        (place, places): (SentQuery, Option<OwnedSemaphorePermit>),
        (opening, report): (&StoredOpening, CallReport),
    ) -> Result<Answered, QueryFailure> {
        let expected = |request_id: &RequestIdentifier| ExpectedReceipt {
            request_id: request_id.clone(),
            session: opening.session.clone(),
            part: ResultPart::Whole,
        };
        match arrived {
            Arrived::Whole(result, may_have_more) => {
                drop(place);
                self.count(QueryOutcome::Answered, report);
                let result = Arc::new(result);
                let expected = expected(&result.request_id);
                let receipts = &self.context.ports.receipts;
                let checked = receipts.check_json(Arc::clone(&result), expected).await;
                let receipt = match checked {
                    Ok(receipt) => receipt,
                    Err(refusal) => return Err(self.refused(refusal, &result.request_id).await),
                };
                Ok(Answered {
                    receipt,
                    rows: AnsweredRows::Whole {
                        result,
                        may_have_more,
                    },
                })
            }
            Arrived::Stream(stream) => {
                let expected = expected(&stream.request_id);
                self.passed(stream, expected, (place, places), report).await
            }
        }
    }

    /// Counts a call to Accipiter that ended so (ADM-6.11).
    pub(super) fn count(&self, outcome: QueryOutcome, report: CallReport) {
        self.context.ports.records.query_ended(outcome, &report);
    }

    /// Writes down and counts a query refused by a defect of Ceyx (ERR-3.2).
    fn note_defect(&self, failure: &CallFailure, is_defect: bool) {
        if let CallFailure::Neighbor(error) = failure
            && (is_defect || error.defective_query)
        {
            let neighbor = RequestIdentifier(error.upstream.request_id.clone());
            let records = &self.context.ports.records;
            records.query_defective(&self.context.reader.request_id, &neighbor);
        }
    }

    /// What the ask is told of `failure`, a call that cost `report`.
    pub(super) fn failed(&self, failure: CallFailure, report: CallReport) -> QueryFailure {
        let is_retried = report.retries.made > 0;
        let mut failed = ViewingFailure::of_call(failure, is_retried);
        if let ViewingFailure::Neighbor { error, place, .. } = &mut failed {
            *place = self
                .query()
                .and_then(|query| self.context.place_of(query, error));
        }
        QueryFailure::Failed(failed)
    }

    /// The failure of a result whose receipt, that of the answer `neighbor`, was refused: recorded in
    /// the activity log when the receipt does not hold (RCT-2.5). The data is never given "without
    /// receipt", also when the record cannot be written.
    pub(super) async fn refused(
        &self,
        refusal: ReceiptRefusal,
        neighbor: &RequestIdentifier,
    ) -> QueryFailure {
        if refusal == ReceiptRefusal::Invalid {
            let (reader, records) = (&self.context.reader, &self.context.ports.records);
            let record = records.receipt_refused(&reader.person, &reader.request_id, neighbor);
            self.context.recording.write(record).await;
        }
        match refusal {
            ReceiptRefusal::NotRead(failure) => self.failed(failure, CallReport::default()),
            refusal => refusal.failure().unwrap_or_else(Failure::internal).into(),
        }
    }

    /// Opens the session of the opening again, after Accipiter said that the one of `used` is no more;
    /// one query does it, and the others of the opening use what it found (CON-9.15).
    async fn reopen(&self, used: &StoredOpening) -> Result<(), QueryFailure> {
        let context = &self.context;
        let mut found = context.live.reopening.lock().await;
        let (_, now) = self.credentials().await?;
        if now.ticket != used.ticket {
            return Ok(());
        }
        if let Some((_, not_current)) = found.as_ref().filter(|(ticket, _)| *ticket == used.ticket)
        {
            return Err(QueryFailure::NotCurrent(not_current.clone()));
        }
        let (ports, session) = (&context.ports, &context.reader.session);
        let again = |caller: Caller| async move {
            reopened(ports, (&caller, &context.capabilities), used).await
        };
        match as_reader(ports, session, again).await {
            Ok(Reopened::Again(opening)) => {
                let from = used.ticket.clone();
                let change = OpeningChange::Reopened { from, opening };
                Ok(ports
                    .sessions
                    .change_opening(session, &used.open, change)
                    .await?)
            }
            Ok(Reopened::NotCurrent(not_current)) => {
                *found = Some((used.ticket.clone(), not_current.clone()));
                Err(QueryFailure::NotCurrent(not_current))
            }
            Err(failure) => Err(QueryFailure::Failed(failure)),
        }
    }

    /// Waits for the token that takes the place of that of `pass`, which Accipiter refused.
    async fn renew(&self, pass: &AccipiterPass) -> Result<(), QueryFailure> {
        let (sessions, session) = (&self.context.ports.sessions, &self.context.reader.session);
        sessions.renewed(session, pass).await?;
        Ok(())
    }
}

/// Whether `failure` is the error `code` of Accipiter.
fn is_code(failure: &CallFailure, code: &str) -> bool {
    matches!(failure, CallFailure::Neighbor(error) if error.upstream.code == code)
}

/// The wait Accipiter asks for when `failure` rejects a query for a limit.
pub(super) fn rejected_for_a_limit(failure: &CallFailure) -> Option<RetryAfterSeconds> {
    match failure {
        CallFailure::Neighbor(error)
            if REJECTED_FOR_A_LIMIT.contains(&error.upstream.code.as_str()) =>
        {
            Some(
                error
                    .retry_after
                    .unwrap_or(RetryAfterSeconds::at_least_one(1)),
            )
        }
        _ => None,
    }
}
