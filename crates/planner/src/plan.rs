//! What a plan holds.

use ceyx_accipiter_client::{QueryRequest, ValuesRequest};
use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    PanelResultCalculatedColumnKind, PanelResultFallback, PanelResultItem, PanelResultReceiptRole,
};

/// The position of a query in [`Plan::queries`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct QueryPosition(pub usize);

/// What a planned query asks of Accipiter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlannedRequest {
    /// A query of Menura.
    Query(QueryRequest),
    /// The values of a field (CON-9.14).
    Values(ValuesRequest),
}

/// A query of a plan. Two asks that need the same one share it (CON-9.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlannedQuery {
    /// What it asks.
    pub request: PlannedRequest,
    /// Whether it runs in the session of the moment to compare with ([`PlanInput::then`]).
    ///
    /// [`PlanInput::then`]: crate::PlanInput::then
    pub of_then: bool,
}

/// A query that feeds an ask, and its role in the answer (CON-10.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QueryRole {
    /// The query.
    pub query: QueryPosition,
    /// Its role.
    pub role: PanelResultReceiptRole,
}

/// A column of the answer: the item of the panel it answers, its label and its unit (CON-10.7). They
/// are known before the first row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlannedColumn {
    /// The name of the column in the result.
    pub name: String,
    /// The item it answers.
    pub item: PanelResultItem,
    /// The label of the item in the catalog, or its `reference` when the catalog gives none.
    pub label: String,
    /// The unit of the catalog, if any.
    pub unit: Option<String>,
}

/// A column Ceyx calculates from the values of the answer (CON-10.11).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalculationAsked {
    /// The name of the calculated column.
    pub name: String,
    /// The calculation.
    pub kind: PanelResultCalculatedColumnKind,
    /// The names of the columns used, in order: one or two.
    pub of: Vec<String>,
    /// Its label.
    pub label: String,
}

/// What to do with one ask.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AskPlan {
    /// It is refused (CON-9.6, CON-9.9).
    Refused(Failure),
    /// A required filter has no value: nothing is asked (CON-10.4).
    WaitingForFilter(Vec<Identifier>),
    /// It is answered by these queries.
    Answered {
        /// The queries that feed it, one role each.
        queries: Vec<QueryRole>,
        /// The columns of its answer.
        columns: Vec<PlannedColumn>,
        /// What Ceyx calculates from them.
        calculations: Vec<CalculationAsked>,
        /// The other form the panel must be shown in, if it is known before asking (CON-10.7).
        fallback: Option<PanelResultFallback>,
    },
}

/// The plan of one call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    /// The queries, each once, in the order they are sent: panels in view first, in reading order,
    /// those of an ask marked `prefetch` last (CON-9.3).
    pub queries: Vec<PlannedQuery>,
    /// What to do with each ask, in the order of the request.
    pub asks: Vec<AskPlan>,
}
