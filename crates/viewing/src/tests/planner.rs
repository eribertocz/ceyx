//! A planner that a test tells what each panel and each filter asks, from the questions of the
//! fixtures of Dashboard A.

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use ceyx_accipiter_client::{QueryRequest, ResultFormat, ValuesRequest};
use ceyx_contracts::document::{Identifier, JsonPointer, Node};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{Instant, PanelResultItem, PanelResultReceiptRole};
use ceyx_planner::{
    AnswerPart, AskPlan, Calculation, CalculationAsked, CalculationBase, ColumnUsed, Pairing,
    PartNotAsked, PartPosition, Plan, PlanInput, PlanQueries, PlannedColumn, PlannedQuery,
    PlannedRequest, QueryPosition,
};

use super::laboratory::read;
use crate::view::node::text;

/// The dates of the questions, and those of their comparison with the year before.
const NOW: (&str, &str) = ("2026-01-01", "2026-06-30");
/// The year before.
const BEFORE: (&str, &str) = ("2025-01-01", "2025-06-30");

/// What an ask asks.
#[derive(Clone)]
pub(super) enum Asks {
    /// These queries: the first is the one of the values.
    Queries(Vec<(PanelResultReceiptRole, PlannedRequest)>),
    /// The same, with a rank Ceyx calculates.
    Calculated(PlannedRequest),
    /// The difference of the first card with a year before, whose periods must have ended when an
    /// instant is given.
    Compared(Option<Instant>),
    /// The same as `Queries`, where each part may have at most this many rows.
    AtMost(usize, Vec<(PanelResultReceiptRole, PlannedRequest)>),
    /// The value of the first card, and a comparison that could not be asked.
    NotAsked,
    /// These filters have no value.
    Waits(Vec<Identifier>),
}

/// The query of the extension `menura` with `more` members, of the metric `amount_<metric>`.
fn query(metric: u32, (from, to): (&str, &str), by_month: bool) -> Node {
    let dimension = r#""sales.order_date""#;
    let (dimensions, more) = if by_month {
        (
            format!(r#""dimensions":[{dimension}],"#),
            format!(
                r#""order_by":[{{"direction":"asc","nulls":"last","output":"order_date"}}],"time_grains":[{{"dimension":{dimension},"grain":"month"}}],"#
            ),
        )
    } else {
        (String::new(), String::new())
    };
    read(&format!(
        r#"{{"contract":"accipiter.request","contract_version":"1.0.0","query":{{{dimensions}"metrics":["amount_{metric:02}"],"nonportable_extensions":[{{"data":{{"date_range":{{"dimension":{dimension},"from":"{from}","to":"{to}"}},"namespace":"menura",{more}"version":1}},"vendor_name":"MENURA"}}]}}}}"#
    ))
}

/// The value of the card `card`, from 1 to 4: one row, in `json`.
pub(super) fn value(card: u32) -> PlannedRequest {
    PlannedRequest::Query(QueryRequest {
        body: query(card, NOW, false),
        format: ResultFormat::Json,
    })
}

/// The value of the card `card` a year before.
pub(super) fn comparison(card: u32) -> PlannedRequest {
    PlannedRequest::Query(QueryRequest {
        body: query(card, BEFORE, false),
        format: ResultFormat::Json,
    })
}

/// The six months of the line `line`, from 5 to 8, in `format`.
pub(super) fn months(line: u32, format: ResultFormat) -> PlannedRequest {
    PlannedRequest::Query(QueryRequest {
        body: query(line, NOW, true),
        format,
    })
}

/// A question the fixtures do not have.
pub(super) fn unknown(format: ResultFormat) -> PlannedRequest {
    PlannedRequest::Query(QueryRequest {
        body: query(99, NOW, false),
        format,
    })
}

/// The values of the field `field` that contain `contains`.
pub(super) fn values(field: &str, contains: &str) -> PlannedRequest {
    PlannedRequest::Values(ValuesRequest {
        body: read(&format!(r#"{{"contains":"{contains}","field":"{field}"}}"#)),
    })
}

/// One query of the values.
pub(super) fn one(request: PlannedRequest) -> Asks {
    Asks::Queries(vec![(PanelResultReceiptRole::Values, request)])
}

/// What each panel and filter asks; one that nobody told asks the value of the first card.
#[derive(Default)]
pub(super) struct ToldPlanner {
    /// By panel or filter.
    asks: Mutex<BTreeMap<String, Asks>>,
    /// Whether each ask has queries of its own, also when another asks the same.
    pub(super) apart: AtomicBool,
}

impl ToldPlanner {
    /// The panel or filter `of` asks `asks`.
    pub(super) fn tell(&self, of: &str, asks: Asks) {
        self.asks.lock().unwrap().insert(of.to_owned(), asks);
    }

    /// What `of` asks.
    fn of(&self, of: &str) -> Asks {
        let asks = self.asks.lock().unwrap();
        asks.get(of).cloned().unwrap_or_else(|| one(value(1)))
    }
}

/// A column of the place `value` of its panel, whatever the query calls it.
fn column(part: usize, name: &str) -> PlannedColumn {
    PlannedColumn {
        output: name.to_owned(),
        name: format!("{name}_of_{part}"),
        item: PanelResultItem {
            place: "value".to_owned(),
            position: ceyx_contracts::document::SafeInteger::from(0),
        },
        label: format!("Label of {name}"),
        unit: None,
    }
}

/// The columns of any question of these, in the part `part`.
fn columns(part: usize) -> Vec<PlannedColumn> {
    let amounts = (1..=12).map(|metric| format!("amount_{metric:02}"));
    let fields = [
        "order_date",
        "stores.region",
        "region",
        "stores.city",
        "city",
    ];
    let fields = fields.into_iter().map(str::to_owned);
    amounts
        .chain(fields)
        .map(|name| column(part, &name))
        .collect()
}

/// The rank of the metric of the first line.
fn rank() -> CalculationAsked {
    CalculationAsked {
        name: "rank".to_owned(),
        label: "Rank".to_owned(),
        part: PartPosition(0),
        value: used(0, "amount_05"),
        calculation: Calculation::Rank {
            smallest_first: false,
            within: Vec::new(),
        },
        not_after: None,
    }
}

/// The column `output` of the part `part`.
fn used(part: usize, output: &str) -> ColumnUsed {
    ColumnUsed {
        output: output.to_owned(),
        name: format!("{output}_of_{part}"),
    }
}

/// The difference of the first card with the part after it, once `not_after` passed.
fn difference(not_after: Option<Instant>) -> CalculationAsked {
    CalculationAsked {
        name: "c_year_difference".to_owned(),
        label: "Difference".to_owned(),
        part: PartPosition(0),
        value: used(0, "amount_01"),
        calculation: Calculation::Difference(CalculationBase::OfPart {
            part: PartPosition(1),
            column: used(1, "amount_01"),
            pairing: Pairing::default(),
        }),
        not_after,
    }
}

/// A comparison that no range of dates lets ask.
fn not_asked() -> PartNotAsked {
    PartNotAsked {
        role: PanelResultReceiptRole::Comparison,
        item: PanelResultItem {
            place: "comparisons".to_owned(),
            position: 0.into(),
        },
        failure: Failure::new(ErrorCode::CHT_COMPARISON_NO_RANGE),
    }
}

/// What an ask asks: its parts, the most rows of each, what is calculated and what is not asked.
type Asked = (
    Vec<(PanelResultReceiptRole, PlannedRequest)>,
    Option<usize>,
    Vec<CalculationAsked>,
    Vec<PartNotAsked>,
);

/// What `asks` asks; an answer known before when there is one.
fn asked(asks: Asks) -> Result<Asked, AskPlan> {
    let only = |request| vec![(PanelResultReceiptRole::Values, request)];
    Ok(match asks {
        Asks::Waits(filters) => return Err(AskPlan::WaitingForFilter(filters)),
        Asks::Queries(parts) if parts.is_empty() => {
            let refused = Failure::new(ErrorCode::VIEW_PART_INVALID);
            return Err(AskPlan::Refused(refused));
        }
        Asks::Queries(parts) => (parts, None, Vec::new(), Vec::new()),
        Asks::AtMost(most, parts) => (parts, Some(most), Vec::new(), Vec::new()),
        Asks::Calculated(request) => (only(request), None, vec![rank()], Vec::new()),
        Asks::Compared(not_after) => {
            let mut parts = only(value(1));
            parts.push((PanelResultReceiptRole::Comparison, comparison(1)));
            (parts, None, vec![difference(not_after)], Vec::new())
        }
        Asks::NotAsked => (only(value(1)), None, Vec::new(), vec![not_asked()]),
    })
}

impl PlanQueries for ToldPlanner {
    fn plan(&self, input: &PlanInput<'_>) -> Plan {
        let mut queries: Vec<PlannedQuery> = Vec::new();
        let asks = input.request.asks.iter().map(|ask| {
            let named = text(&ask.as_read, "panel").or_else(|| text(&ask.as_read, "filter"));
            let asked = asked(self.of(named.unwrap_or_default()));
            let (parts, most_rows, calculations, not_asked) = match asked {
                Ok(asked) => asked,
                Err(known) => return known,
            };
            let parts = parts
                .into_iter()
                .enumerate()
                .map(|(part, (role, request))| {
                    let query = PlannedQuery {
                        request,
                        of_then: false,
                    };
                    let known = queries.iter().position(|known| *known == query);
                    let known = known.filter(|_| !self.apart.load(Ordering::SeqCst));
                    let place = known.unwrap_or_else(|| {
                        queries.push(query);
                        queries.len() - 1
                    });
                    AnswerPart {
                        query: QueryPosition(place),
                        role,
                        columns: columns(part),
                        most_rows,
                    }
                });
            AskPlan::Answered {
                parts: parts.collect(),
                not_asked,
                calculations,
                fallback: None,
            }
        });
        let asks = asks.collect();
        Plan { queries, asks }
    }

    fn place_of(&self, input: &PlanInput<'_>, _: &PlannedQuery, _: &str) -> Option<JsonPointer> {
        input.request.asks.first()?;
        Some(JsonPointer::root().property("panels").index(0))
    }
}
