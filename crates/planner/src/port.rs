//! The port that plans.

use ceyx_contracts::document::JsonPointer;

use crate::input::PlanInput;
use crate::plan::{Plan, PlannedQuery};

/// Plans the asks of a call. It is a pure function: it reads nothing but its arguments.
pub trait PlanQueries: Send + Sync {
    /// The plan of every ask of `input`. What is wrong with one ask is in its own
    /// [`AskPlan::Refused`](crate::AskPlan::Refused), and never stops the others (PRI-18).
    fn plan(&self, input: &PlanInput<'_>) -> Plan;

    /// The place of the definition that `location`, a place Accipiter names in `query`, came from;
    /// `None` when it came from none (CON-13.9, `upstream`).
    fn place_of(
        &self,
        input: &PlanInput<'_>,
        query: &PlannedQuery,
        location: &str,
    ) -> Option<JsonPointer>;
}
