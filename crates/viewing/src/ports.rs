//! What Viewing is made of.

use std::sync::Arc;
use std::time::Duration;

use ceyx_accipiter_client::Accipiter;
use ceyx_clock_and_randomness::{Clock, Randomness};
use ceyx_context_calculations::Calculate;
use ceyx_delivery::{CatalogOfPerson, Deliver};
use ceyx_limits::{PersonQueues, ServerLoad};
use ceyx_planner::PlanQueries;
use ceyx_receipt_check::CheckReceipts;

use crate::capabilities::HeldCapabilities;
use crate::records::ViewingRecords;
use crate::server::{Dashboards, SessionsOfReaders, Visits};

/// The step the "today" of a session is cut down to, so that people who open the same dashboard share
/// the cache of Accipiter [Default] (PRF-6.18).
pub const REFERENCE_TIME_STEP: Duration = Duration::from_mins(1);

/// The modules below, each by its port: the composition root gives the real ones, a test its own.
#[derive(Clone)]
pub struct ViewingPorts {
    /// The calls to Accipiter.
    pub accipiter: Arc<dyn Accipiter>,
    /// What Accipiter allows each person.
    pub capabilities: Arc<HeldCapabilities>,
    /// The catalog of each person.
    pub catalogs: Arc<dyn CatalogOfPerson>,
    /// Delivery.
    pub delivery: Arc<dyn Deliver>,
    /// The planner.
    pub planner: Arc<dyn PlanQueries>,
    /// The check of receipts.
    pub receipts: Arc<dyn CheckReceipts>,
    /// The calculations of Ceyx.
    pub calculations: Arc<dyn Calculate>,
    /// The activity log and the metrics.
    pub records: Arc<dyn ViewingRecords>,
    /// The published versions.
    pub dashboards: Arc<dyn Dashboards>,
    /// The sessions of the readers, with their tokens and their openings.
    pub sessions: Arc<dyn SessionsOfReaders>,
    /// The visits of the readers.
    pub visits: Arc<dyn Visits>,
    /// The queue of the queries of each person (PRF-6.15).
    pub queues: Arc<PersonQueues>,
    /// The work the server holds at once (PRF-6.5).
    pub load: Arc<ServerLoad>,
    /// The most calls of a person in course at once on this server (ADM-5.1).
    pub panel_calls: usize,
    /// The clock port.
    pub clock: Arc<dyn Clock>,
    /// The randomness port.
    pub randomness: Arc<dyn Randomness>,
}
