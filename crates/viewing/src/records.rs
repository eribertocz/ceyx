//! What Viewing records and counts.

use std::future::Future;
use std::pin::Pin;

use ceyx_accipiter_client::{CallReport, RequestIdentifier};
use ceyx_contracts::error::{ErrorClass, Failure};
use ceyx_contracts::generated::Uuid;
use ceyx_roles::Person;

/// How a query to Accipiter ended (ADM-6.11).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueryOutcome {
    /// It answered.
    Answered,
    /// It failed, with this class.
    Failed(ErrorClass),
}

/// The future of a record of the activity log, which borrows nothing: it may outlive who asks it.
pub type RecordFuture = Pin<Box<dyn Future<Output = Result<(), Failure>> + Send>>;

/// Records an act and counts a metric. The composition root wires it to the activity log and to
/// Telemetry. No name of a person is in a metric, and no value of a result anywhere (PRI-15).
pub trait ViewingRecords: Send + Sync {
    /// A receipt was refused: writes the activity record and the line of the log, and counts it
    /// (RCT-2.5). `request_id` is that of Ceyx and `neighbor` that of Accipiter. The query that asks it
    /// may be ended at any moment, which drops the future: the record is written all the same (STO-3.17).
    ///
    /// # Errors
    ///
    /// The failure of storage.
    fn receipt_refused(
        &self,
        person: &Person,
        request_id: &Uuid,
        neighbor: &RequestIdentifier,
    ) -> RecordFuture;

    /// A query was sent and ended so: counts it, its time and its retries.
    fn query_ended(&self, outcome: QueryOutcome, report: &CallReport);

    /// A query was refused by a defect of Ceyx: writes its line with both identifiers and counts it
    /// (ERR-3.2).
    fn query_defective(&self, request_id: &Uuid, neighbor: &RequestIdentifier);
}
