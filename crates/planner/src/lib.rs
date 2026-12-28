//! Planner (8.5, number 24): a dashboard definition and a panel request into Menura queries; a pure
//! function.
//!
//! [`PlanQueries`] is the port Viewing asks: from a [`PlanInput`] it gives a [`Plan`], the fewest
//! queries that answer every ask of a call, and for each ask what to do with their results.

mod input;
mod plan;
mod port;

pub use input::PlanInput;
pub use plan::{
    AskPlan, CalculationAsked, Plan, PlannedColumn, PlannedQuery, PlannedRequest, QueryPosition,
    QueryRole,
};
pub use port::PlanQueries;
