//! What a plan holds.

use ceyx_accipiter_client::{QueryRequest, ValuesRequest};
use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    Decimal, Instant, PanelResultCalculatedColumnKind, PanelResultFallback, PanelResultItem,
    PanelResultReceiptRole,
};
use ceyx_dates::{CalendarUnit, PeriodShift, TimeZoneName};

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

/// The position of a part in [`AskPlan::Answered`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PartPosition(pub usize);

/// A part of an answer: the query that feeds it, its role and the columns of its rows (CON-10.7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnswerPart {
    /// The query.
    pub query: QueryPosition,
    /// Its role.
    pub role: PanelResultReceiptRole,
    /// The columns of its result, in order.
    pub columns: Vec<PlannedColumn>,
    /// The most rows the part may have: with one more, its query was cut by its limit, and the part
    /// has failed (PRI-1). `None` when no limit cuts it, or when the limit is of the question.
    pub most_rows: Option<usize>,
}

/// What stops a part of an answer before it is asked: the other parts are answered (CHT-4.8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartNotAsked {
    /// The role it would have.
    pub role: PanelResultReceiptRole,
    /// The item it would answer.
    pub item: PanelResultItem,
    /// Why.
    pub failure: Failure,
}

/// A column of the answer: the item of the panel it answers, its label and its unit (CON-10.7). They
/// are known before the first row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlannedColumn {
    /// The name of the column in the result of its query.
    pub output: String,
    /// Its name in the answer, where every column has another (CON-10.19).
    pub name: String,
    /// The item it answers.
    pub item: PanelResultItem,
    /// The label of the item in the catalog, or its `reference` when the catalog gives none.
    pub label: String,
    /// The unit of the catalog, if any.
    pub unit: Option<String>,
}

/// How the periods of two results fit: a row of the first is compared with that of its own period
/// moved by `shift` (CHT-4.8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MovedPeriods {
    /// The column of the periods, by its name in both results.
    pub output: String,
    /// The level of a period.
    pub level: CalendarUnit,
    /// How far from the period of the first result that of the second is.
    pub shift: PeriodShift,
    /// The time zone a period starts in, when the column holds instants.
    pub zone: TimeZoneName,
}

/// How the rows of two results are matched.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pairing {
    /// The columns whose values are the same in both, by their names in both results. Without one, and without periods, each result
    /// is one row, and the two are matched.
    pub members: Vec<String>,
    /// The column whose periods are moved, if any.
    pub periods: Option<MovedPeriods>,
}

/// A column a calculation uses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColumnUsed {
    /// Its name in the result of its query, where its values are.
    pub output: String,
    /// Its name in the answer, which says what was used.
    pub name: String,
}

/// What a value is compared with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CalculationBase {
    /// Another column of its own rows.
    Column(ColumnUsed),
    /// A column of another part, whose rows are matched with its own.
    OfPart {
        /// The part.
        part: PartPosition,
        /// The column.
        column: ColumnUsed,
        /// How the rows are matched.
        pairing: Pairing,
    },
    /// A constant of the author (CON-3.10).
    Constant(Decimal),
}

/// One of the four calculations (PRI-2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Calculation {
    /// The value minus its base.
    Difference(CalculationBase),
    /// The difference as a percentage of the base.
    PercentageDifference(CalculationBase),
    /// The value as a percentage of another.
    PercentageOf(CalculationBase),
    /// The place of the value among those of the rows.
    Rank {
        /// Whether the smallest is the first.
        smallest_first: bool,
        /// The columns, by their names in the result, whose rows with the same values are ranked
        /// apart from the others.
        within: Vec<String>,
    },
}

/// A column Ceyx calculates from the values of the answer (CON-10.11).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalculationAsked {
    /// The name of the calculated column.
    pub name: String,
    /// Its label.
    pub label: String,
    /// The part whose rows it is a column of.
    pub part: PartPosition,
    /// The column of the value.
    pub value: ColumnUsed,
    /// The calculation.
    pub calculation: Calculation,
    /// The end of the periods compared, when they must have ended: with data that is older, or none
    /// after it, the period is in progress and nothing is calculated (CHT-4.4, CHT-4.8, KPI-1.2).
    pub not_after: Option<Instant>,
}

impl CalculationAsked {
    /// The kind of the calculation, as the answer names it.
    #[must_use]
    pub const fn kind(&self) -> PanelResultCalculatedColumnKind {
        match self.calculation {
            Calculation::Difference(_) => PanelResultCalculatedColumnKind::Difference,
            Calculation::PercentageDifference(_) => {
                PanelResultCalculatedColumnKind::PercentageDifference
            }
            Calculation::PercentageOf(_) => PanelResultCalculatedColumnKind::PercentageOf,
            Calculation::Rank { .. } => PanelResultCalculatedColumnKind::Rank,
        }
    }

    /// What the value is compared with; `None` for a rank.
    #[must_use]
    pub const fn base(&self) -> Option<&CalculationBase> {
        match &self.calculation {
            Calculation::Difference(base)
            | Calculation::PercentageDifference(base)
            | Calculation::PercentageOf(base) => Some(base),
            Calculation::Rank { .. } => None,
        }
    }

    /// The names of the columns used, in order: one, or two when the base is a column.
    #[must_use]
    pub fn of(&self) -> Vec<String> {
        let base = self.base().and_then(|base| match base {
            CalculationBase::Column(column) | CalculationBase::OfPart { column, .. } => {
                Some(column.name.clone())
            }
            CalculationBase::Constant(_) => None,
        });
        std::iter::once(self.value.name.clone())
            .chain(base)
            .collect()
    }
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
        /// The parts of its answer, one for each query that feeds it.
        parts: Vec<AnswerPart>,
        /// The parts that cannot be asked, which make the answer `partial` (CON-10.8).
        not_asked: Vec<PartNotAsked>,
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
