//! What Viewing is made of.

use std::sync::Arc;

use ceyx_accipiter_client::Accipiter;
use ceyx_clock_and_randomness::{Clock, Randomness};
use ceyx_context_calculations::Calculate;
use ceyx_delivery::{CatalogOfPerson, Deliver};
use ceyx_planner::PlanQueries;
use ceyx_receipt_check::CheckReceipts;

use crate::records::ViewingRecords;

/// The modules below, each by its port: the composition root gives the real ones, a test its own.
#[derive(Clone)]
pub struct ViewingPorts {
    /// The calls to Accipiter.
    pub accipiter: Arc<dyn Accipiter>,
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
    /// The clock port.
    pub clock: Arc<dyn Clock>,
    /// The randomness port.
    pub randomness: Arc<dyn Randomness>,
}
