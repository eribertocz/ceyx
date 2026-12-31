//! The asks of a call: what each one names, what the plan says of it and how far it is.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use ceyx_accipiter_client::ResultFormat;
use ceyx_contracts::document::{Identifier, Node, SafeInteger};
use ceyx_contracts::frames::{AskPosition, MOST_OPEN_STREAMS, StreamPart};
use ceyx_contracts::generated::{
    PanelRequestAsk, PanelRequestAskPart, PanelResultFallback, PanelResultFallbackType,
    PanelResultPart, PanelResultReceiptRole,
};
use ceyx_planner::{
    AskPlan, CalculationAsked, Plan, PlannedColumn, PlannedRequest, QueryPosition, QueryRole,
};
use tokio::sync::OwnedSemaphorePermit;

use super::query::QueryEnd;
use crate::failure::ViewingFailure;
use crate::view::node::{identifier, member, text};

/// What an ask names (CON-9.8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AskNames {
    /// Its identifier in the call.
    pub(crate) ask: String,
    /// The part asked.
    pub(crate) part: PanelRequestAskPart,
    /// The panel, for every part but `members`.
    pub(crate) panel: Option<Identifier>,
    /// The filter, for `members`.
    pub(crate) filter: Option<Identifier>,
    /// Its number among the asks of its panel (CON-9.4).
    pub(crate) sequence: SafeInteger,
    /// Whether it searches the members of a filter.
    pub(crate) searches: bool,
    /// Whether it was asked ahead of the view.
    pub(crate) is_prefetch: bool,
}

impl AskNames {
    /// What `ask` names; `None` when its schema did not accept it.
    pub(crate) fn of(ask: &PanelRequestAsk) -> Option<Self> {
        let node = &ask.as_read;
        let sequence = match member(node, "sequence")? {
            Node::Integer(sequence) => *sequence,
            _ => return None,
        };
        let search = member(node, "params").and_then(|params| text(params, "search"));
        Some(Self {
            ask: text(node, "ask")?.to_owned(),
            part: ask.part,
            panel: identifier(node, "panel"),
            filter: identifier(node, "filter"),
            sequence,
            searches: search.is_some_and(|search| !search.is_empty()),
            is_prefetch: member(node, "prefetch") == Some(&Node::Boolean(true)),
        })
    }

    /// The part in the answer.
    pub(crate) fn result_part(&self) -> PanelResultPart {
        match self.stream_part() {
            Some(part) => part.into(),
            None => PanelResultPart::Members,
        }
    }

    /// The part of an answer that travels as a stream; none for the members of a filter
    /// (CON-10.16).
    pub(crate) const fn stream_part(&self) -> Option<StreamPart> {
        Some(match self.part {
            PanelRequestAskPart::Values => StreamPart::Values,
            PanelRequestAskPart::Totals => StreamPart::Totals,
            PanelRequestAskPart::Headers => StreamPart::Headers,
            PanelRequestAskPart::Block => StreamPart::Block,
            PanelRequestAskPart::Level => StreamPart::Level,
            PanelRequestAskPart::Count => StreamPart::Count,
            PanelRequestAskPart::DetailWindow => StreamPart::DetailWindow,
            PanelRequestAskPart::Members => return None,
        })
    }
}

/// An answer known before any query is sent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Known {
    /// It is refused, or it cannot be asked.
    Failed(ViewingFailure),
    /// Required filters have no value (CON-10.4).
    WaitingFor(Vec<Identifier>),
}

/// What answers an ask.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Answering {
    /// The queries, the one whose rows are the answer first.
    pub(crate) queries: Vec<QueryRole>,
    /// The columns of the answer.
    pub(crate) columns: Vec<PlannedColumn>,
    /// What Ceyx calculates.
    pub(crate) calculations: Vec<CalculationAsked>,
    /// The other form known before asking.
    pub(crate) fallback: Option<PanelResultFallback>,
}

impl Answering {
    /// The query whose rows are the answer.
    pub(crate) fn main(&self) -> Option<QueryPosition> {
        self.queries.first().map(|role| role.query)
    }
}

/// How far an ask is.
pub(crate) enum Progress {
    /// Its answer is known.
    Known(Known),
    /// Its queries run.
    Running(Answering),
}

/// One ask while the call lasts.
pub(crate) struct AskCourse {
    /// Its position in the call.
    pub(crate) position: AskPosition,
    /// What it names.
    pub(crate) names: AskNames,
    /// How far it is.
    pub(crate) progress: Progress,
    /// The type of its panel, which its answer names when it lacks its calculations (CON-10.10).
    pub(crate) panel_type: Option<PanelResultFallbackType>,
    /// The queries it waits for.
    pub(crate) pending: BTreeSet<QueryPosition>,
    /// How its queries ended.
    pub(crate) ends: BTreeMap<QueryPosition, Arc<QueryEnd>>,
    /// Whether its `head` was written.
    pub(crate) is_open: bool,
    /// Whether it has its answer, or was cancelled.
    pub(crate) is_settled: bool,
    /// The place of its stream, held until its answer is whole.
    pub(crate) place: Option<OwnedSemaphorePermit>,
}

impl AskCourse {
    /// The ask at `position` that names `names`, whose answer comes as `progress` says.
    pub(crate) fn new(
        position: AskPosition,
        names: AskNames,
        progress: Progress,
        panel_type: Option<PanelResultFallbackType>,
    ) -> Self {
        let pending = match &progress {
            Progress::Known(_) => BTreeSet::new(),
            Progress::Running(answering) => {
                answering.queries.iter().map(|role| role.query).collect()
            }
        };
        Self {
            position,
            names,
            progress,
            panel_type,
            pending,
            ends: BTreeMap::new(),
            is_open: false,
            is_settled: false,
            place: None,
        }
    }

    /// The query whose rows are its answer, while it has none.
    pub(crate) fn rows_of(&self) -> Option<QueryPosition> {
        match &self.progress {
            Progress::Running(answering) if !self.is_settled => answering.main(),
            _ => None,
        }
    }

    /// Whether it still waits for `query`.
    pub(crate) fn waits_for(&self, query: QueryPosition) -> bool {
        !self.is_settled && self.pending.contains(&query)
    }
}

/// The query whose rows are the answer that `queries` feed: the others are beside it.
fn main_of(queries: &mut [QueryRole]) -> Option<&mut QueryRole> {
    let is_main = |role: &QueryRole| {
        matches!(
            role.role,
            PanelResultReceiptRole::Values | PanelResultReceiptRole::Members
        )
    };
    let main = queries.iter().position(is_main).unwrap_or_default();
    queries.get_mut(main)
}

/// `plan`, where a result that travels as a stream to more asks than streams may be open at once is
/// asked again for the ones over: they would wait for a place that the others hold (CON-32.3).
pub(crate) fn with_streams_apart(mut plan: Plan) -> Plan {
    let mut receivers: BTreeMap<QueryPosition, (QueryPosition, usize)> = BTreeMap::new();
    for ask in &mut plan.asks {
        let AskPlan::Answered { queries, .. } = ask else {
            continue;
        };
        let Some(main) = main_of(queries) else {
            continue;
        };
        let Some(query) = plan.queries.get(main.query.0) else {
            continue;
        };
        let is_stream = matches!(&query.request, PlannedRequest::Query(query) if query.format == ResultFormat::Arrow);
        if !is_stream {
            continue;
        }
        let (asked, count) = receivers.entry(main.query).or_insert((main.query, 0));
        if *count == MOST_OPEN_STREAMS {
            let again = query.clone();
            (*asked, *count) = (QueryPosition(plan.queries.len()), 0);
            plan.queries.push(again);
        }
        *count += 1;
        main.query = *asked;
    }
    plan
}

/// What the plan `plan` makes of an ask that nothing refused before it.
pub(crate) fn progress_of(plan: AskPlan) -> Progress {
    match plan {
        AskPlan::Refused(failure) => Progress::Known(Known::Failed(failure.into())),
        AskPlan::WaitingForFilter(filters) => Progress::Known(Known::WaitingFor(filters)),
        AskPlan::Answered {
            mut queries,
            columns,
            calculations,
            fallback,
        } => {
            let main = main_of(&mut queries).map(|main| *main);
            queries.sort_by_key(|role| Some(*role) != main);
            Progress::Running(Answering {
                queries,
                columns,
                calculations,
                fallback,
            })
        }
    }
}
