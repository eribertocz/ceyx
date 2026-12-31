//! The planner: what the asks of a call need, in the fewest queries (CON-9.3).

use std::collections::HashMap;

use ceyx_accipiter_client::ResultFormat;
use ceyx_contracts::document::{JsonPointer, canonical_bytes};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    PanelRequestAsk, PanelRequestAskPart, PanelResultReceiptRole, PanelType,
};
use ceyx_dates::GregorianCalendar;

use crate::assembly::Assembly;
use crate::context::Context;
use crate::input::PlanInput;
use crate::layout::ReadingPlace;
use crate::members::{self, params_of};
use crate::nodes::{boolean, text};
use crate::panel::no_such_part;
use crate::periods::Today;
use crate::plan::{AnswerPart, AskPlan, Plan, PlannedQuery, PlannedRequest, QueryPosition};
use crate::port::PlanQueries;
use crate::query::Traced;
use crate::{card, chart};

/// Plans with the calendar built into the program.
#[derive(Clone, Debug, Default)]
pub struct QueryPlanner {
    /// The calendar.
    calendar: GregorianCalendar,
}

/// The queries of a plan, each once, with the places of the definition they came from.
#[derive(Debug, Default)]
struct Queries {
    /// The queries, in the order they are sent.
    queries: Vec<Traced<PlannedQuery>>,
    /// The position of each, by what it asks and by its session.
    positions: HashMap<(Vec<u8>, bool), QueryPosition>,
}

impl Queries {
    /// The position of the query that asks `request`: the one that is already there, or a new one.
    fn add(&mut self, request: Traced<PlannedRequest>, of_then: bool) -> QueryPosition {
        let body = match &request.request {
            PlannedRequest::Query(query) => &query.body,
            PlannedRequest::Values(values) => &values.body,
        };
        let key = (canonical_bytes(body), of_then);
        if let Some(position) = self.positions.get(&key) {
            // One that is small for one of its asks is small for all.
            if let (Some(PlannedRequest::Query(there)), PlannedRequest::Query(query)) = (
                self.queries
                    .get_mut(position.0)
                    .map(|query| &mut query.request.request),
                &request.request,
            ) && query.format == ResultFormat::Json
            {
                there.format = ResultFormat::Json;
            }
            return *position;
        }
        let position = QueryPosition(self.queries.len());
        self.positions.insert(key, position);
        self.queries.push(Traced {
            request: PlannedQuery {
                request: request.request,
                of_then,
            },
            origins: request.origins,
        });
        position
    }
}

/// What an ask is: the panel or the filter it is of.
fn asked_of(ask: &PanelRequestAsk) -> (&str, bool) {
    let node = &ask.as_read;
    let filter = text(node, "filter").filter(|_| ask.part == PanelRequestAskPart::Members);
    filter.map_or_else(
        || (text(node, "panel").unwrap_or_default(), false),
        |filter| (filter, true),
    )
}

impl QueryPlanner {
    /// The planner.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The plan of every ask of `input`, and its queries with their origins.
    fn traced(&self, input: &PlanInput<'_>) -> (Vec<AskPlan>, Vec<Traced<PlannedQuery>>) {
        let asks = &input.request.asks;
        let Some(today) = Today::new(&self.calendar, input.session) else {
            // Accipiter opened the session in this zone: that no zone has its name is a defect.
            let refused = asks.iter().map(|_| AskPlan::Refused(Failure::internal()));
            return (refused.collect(), Vec::new());
        };
        let context = Context::new(*input, today);
        let mut queries = Queries::default();
        let mut plans: Vec<(usize, AskPlan)> = in_order(&context)
            .into_iter()
            .filter_map(|position| {
                let plan = plan_ask(&context, asks.get(position)?, &mut queries);
                Some((position, plan.unwrap_or_else(AskPlan::Refused)))
            })
            .collect();
        plans.sort_by_key(|(position, _)| *position);
        let plans = plans.into_iter().map(|(_, plan)| plan).collect();
        (plans, queries.queries)
    }
}

/// The positions of the asks in the order they are planned: those of what is in view in reading
/// order, a list of values before any panel, and those marked `prefetch` last (CON-9.3).
fn in_order(context: &Context<'_>) -> Vec<usize> {
    let asks = context.input.request.asks.iter().enumerate();
    let mut order: Vec<(bool, ReadingPlace, usize)> = asks
        .map(|(position, ask)| {
            let is_prefetch = boolean(&ask.as_read, "prefetch") == Some(true);
            let place = match asked_of(ask) {
                (_, true) => Vec::new(),
                (panel, false) => context.place_of(panel).place,
            };
            (is_prefetch, place, position)
        })
        .collect();
    order.sort_unstable();
    order.into_iter().map(|(_, _, position)| position).collect()
}

/// The plan of `ask`, whose queries are added to `queries`.
fn plan_ask<'a>(
    context: &Context<'a>,
    ask: &'a PanelRequestAsk,
    queries: &mut Queries,
) -> Result<AskPlan, Failure> {
    match (asked_of(ask), ask.part) {
        ((filter, true), PanelRequestAskPart::Members) => {
            let found = members::plan(context, filter, params_of(&ask.as_read))?;
            let values = found.values.map(|values| Traced {
                request: PlannedRequest::Values(values.request),
                origins: values.origins,
            });
            answered(context, found.assembly, values, queries)
        }
        ((panel, false), part) => {
            let is_there = context.panels.contains_key(panel);
            if !is_there || context.place_of(panel).is_hidden {
                return Err(Failure::new(ErrorCode::VIEW_PANEL_NOT_FOUND));
            }
            if part != PanelRequestAskPart::Values {
                return Err(no_such_part());
            }
            let panel = context.panel(panel)?;
            if !panel.scope.waiting.is_empty() {
                return Ok(AskPlan::WaitingForFilter(panel.scope.waiting));
            }
            let assembly = if panel.kind == PanelType::Kpi {
                card::plan(context, &panel)?
            } else {
                chart::plan(context, &panel)?
            };
            answered(context, assembly, None, queries)
        }
        _ => Err(no_such_part()),
    }
}

/// The plan of an ask that the parts of `assembly` answer, the first of them by `first` when it is
/// not a query of Menura. Nothing is added to `queries` when one of them cannot be written.
fn answered(
    context: &Context<'_>,
    assembly: Assembly<'_>,
    first: Option<Traced<PlannedRequest>>,
    queries: &mut Queries,
) -> Result<AskPlan, Failure> {
    let mut first = first;
    let mut written = Vec::with_capacity(assembly.parts.len());
    for part in &assembly.parts {
        let request = if let Some(request) = first.take() {
            request
        } else {
            let format = part.query.format(part.is_small);
            let query = part.query.request(format, context.today.calendar)?;
            Traced {
                request: PlannedRequest::Query(query.request),
                origins: query.origins,
            }
        };
        written.push(request);
    }
    let parts = assembly.parts.into_iter().zip(written);
    let parts = parts.map(|(part, request)| {
        let of_then = part.role == PanelResultReceiptRole::Then;
        AnswerPart {
            query: queries.add(request, of_then),
            role: part.role,
            columns: part.columns,
            most_rows: part.most_rows,
        }
    });
    Ok(AskPlan::Answered {
        parts: parts.collect(),
        not_asked: assembly.not_asked,
        calculations: assembly.calculations,
        fallback: None,
    })
}

impl PlanQueries for QueryPlanner {
    fn plan(&self, input: &PlanInput<'_>) -> Plan {
        let (asks, queries) = self.traced(input);
        Plan {
            queries: queries.into_iter().map(|query| query.request).collect(),
            asks,
        }
    }

    fn place_of(
        &self,
        input: &PlanInput<'_>,
        query: &PlannedQuery,
        location: &str,
    ) -> Option<JsonPointer> {
        let (_, queries) = self.traced(input);
        let found = queries.into_iter().find(|found| found.request == *query)?;
        let is_at = |place: &str| {
            let rest = location.strip_prefix(place);
            rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
        };
        let places = found.origins.into_iter().filter(|(place, _)| is_at(place));
        let longest = places.max_by_key(|(place, _)| place.len());
        let is_somewhere = |origin: &JsonPointer| *origin != JsonPointer::root();
        longest.map(|(_, origin)| origin).filter(is_somewhere)
    }
}
