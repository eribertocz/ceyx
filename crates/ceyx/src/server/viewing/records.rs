//! What Viewing records and counts (RCT-2.5, ERR-3.2, ADM-6.11): the activity record of a refused
//! receipt, the lines of the technical log, each with the identifiers of both sides, and the metrics.
//! No name of a person is in a line or a metric, and no value of a result anywhere (PRI-15).

use ceyx_accipiter_client::{CallReport, RequestIdentifier};
use ceyx_contracts::error::ErrorCode;
use ceyx_contracts::generated::{ActivityRecordPersonIdentity, Uuid};
use ceyx_roles::Person;
use ceyx_telemetry::{Outcome, RetryDecision};
use ceyx_viewing::{QueryOutcome, RecordFuture, ViewingRecords};

use crate::server::handlers::ServerPorts;

impl ViewingRecords for ServerPorts {
    fn receipt_refused<'a>(
        &'a self,
        person: &'a Person,
        request_id: &'a Uuid,
        neighbor: &'a RequestIdentifier,
    ) -> RecordFuture<'a> {
        let shared = self.0;
        shared.metrics.receipt_refused();
        tracing::warn!(
            event = "receipt_refused",
            code = ErrorCode::RCT_INVALID.as_str(),
            request_id = request_id.as_str(),
            neighbor_request_id = neighbor.0.as_str()
        );
        let person = ActivityRecordPersonIdentity {
            issuer: person.issuer.clone(),
            subject: person.subject.clone(),
        };
        let receipts = Uuid::parse(&neighbor.0).into_iter().collect();
        Box::pin(shared.recorder.receipt_failed(person, request_id, receipts))
    }

    fn query_ended(&self, outcome: QueryOutcome, report: &CallReport) {
        let metrics = &self.0.metrics;
        let outcome = match outcome {
            QueryOutcome::Answered => Outcome::Ok,
            QueryOutcome::Failed(class) => Outcome::Error(class),
        };
        metrics.accipiter_query_done(outcome, report.waited.as_secs_f64());
        metrics.accipiter_retries(RetryDecision::Made, report.retries.made);
        metrics.accipiter_retries(RetryDecision::Refused, report.retries.refused);
    }

    fn query_defective(&self, request_id: &Uuid, neighbor: &RequestIdentifier) {
        self.0.metrics.accipiter_query_defective();
        tracing::warn!(
            event = "accipiter_query_defective",
            request_id = request_id.as_str(),
            neighbor_request_id = neighbor.0.as_str()
        );
    }
}
