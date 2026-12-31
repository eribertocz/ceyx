//! Planner (8.5, number 24): a dashboard definition and a panel request into Menura queries; a pure
//! function.
//!
//! [`PlanQueries`] is the port Viewing asks: from a [`PlanInput`] it gives a [`Plan`], the fewest
//! queries that answer every ask of a call, and for each ask what to do with their results.
//! [`QueryPlanner`] is the one that plans.

mod assembly;
mod body;
mod card;
mod chart;
mod clause;
mod compare;
mod context;
mod input;
mod layout;
mod members;
mod model;
mod names;
mod nodes;
mod panel;
mod periods;
mod plan;
mod planner;
mod port;
mod query;
mod scope;

pub use input::PlanInput;
pub use plan::{
    AnswerPart, AskPlan, Calculation, CalculationAsked, CalculationBase, ColumnUsed, MovedPeriods,
    Pairing, PartNotAsked, PartPosition, Plan, PlannedColumn, PlannedQuery, PlannedRequest,
    QueryPosition,
};
pub use planner::QueryPlanner;
pub use port::PlanQueries;

#[cfg(test)]
mod tests;
