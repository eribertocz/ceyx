//! The queries of a KPI card (KPI-1.25): one for its value, and one for each comparison, target,
//! trend, secondary value and ranking.

use ceyx_contracts::document::Node;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::PanelResultReceiptRole as Role;

use crate::assembly::{Assembly, COMPARISONS};
use crate::clause::{Clause, Days, Test};
use crate::compare::{Compared, base_in, constant_of, shows_whole};
use crate::context::Context;
use crate::model::Named;
use crate::nodes::{items, member, text};
use crate::panel::{Panel, no_such_part, order_of};
use crate::periods::ComparedPeriod;
use crate::plan::{Pairing, PartPosition};
use crate::query::{Selected, WideQuery, range_among};

/// The periods of a trend when its author sets none (KPI-1.20).
const PERIODS_OF_A_TREND: usize = 12;

/// The members of a mini ranking (KPI-2.1).
const MEMBERS_OF_A_RANKING: usize = 3;

/// The cards of a panel repeated for each member of a field, when its author sets no limit
/// (CHT-6.2).
const CARDS_SHOWN: usize = 12;

/// The most rows of a part of a card (CON-10.19).
const MOST_ROWS_OF_A_PART: usize = 1_000;

/// The place of a range of dates that no item of a place answers.
const DATE_RANGE: &str = "date_range";

/// A card being planned.
struct Card<'context, 'a> {
    /// The context.
    context: &'context Context<'a>,
    /// Its panel.
    panel: &'context Panel<'a>,
    /// The field it is repeated by, if any.
    repeated: Vec<Selected<'a>>,
    /// Its value, which every other query is like.
    value: WideQuery<'a>,
    /// Its answer.
    assembly: Assembly<'a>,
    /// What its value is compared with.
    compared: Vec<Compared<'a>>,
}

/// How a comparison of a card is asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    /// By the days of another period.
    Period(ComparedPeriod),
    /// By a metric of the model that is of another period, in the query of the value.
    Context,
    /// By another metric.
    Metric,
    /// By a target.
    Target,
}

/// The way the comparison `node` is asked.
fn way_of(node: &Node) -> Option<Way> {
    let period = |kind| {
        if member(node, "context_metric").is_some() {
            Way::Context
        } else {
            Way::Period(kind)
        }
    };
    Some(match text(node, "kind")? {
        "previous_period" => period(ComparedPeriod::Previous),
        "same_period_last_year" => period(ComparedPeriod::SameOfLastYear),
        "metric" => Way::Metric,
        "target" => Way::Target,
        _ => return None,
    })
}

/// The answer of the card `panel`.
///
/// # Errors
///
/// `CYX_VIEW_PART_INVALID` when it has no value, or the catalog lacks one of its items.
pub(crate) fn plan<'a>(context: &Context<'a>, panel: &Panel<'a>) -> Result<Assembly<'a>, Failure> {
    let metrics = context.selected(&panel.body, "value", true)?;
    if metrics.is_empty() {
        return Err(no_such_part());
    }
    let repeated = context.selected(&panel.body, "repeat_by", false)?;
    let trend = context.selected(&panel.body, "trend_by", false)?;
    let time = trend.first().map(|selected| selected.item);
    let mut value = WideQuery {
        fields: repeated.clone(),
        metrics,
        range: range_among(&panel.scope.clauses, time),
        clauses: panel.scope.clauses.clone(),
        paths: panel.body.paths(),
        ..WideQuery::default()
    };
    if !repeated.is_empty() {
        value.limit = Some(panel.body.limit().unwrap_or(CARDS_SHOWN));
        value.order = order_of(&value, &panel.body.order, panel.body.limit_order());
        value.order_totally();
    }
    let mut card = Card {
        context,
        panel,
        repeated,
        value,
        assembly: Assembly::default(),
        compared: Vec::new(),
    };
    card.add_value()?;
    card.add_comparisons()?;
    card.add_targets()?;
    card.add_trend(trend)?;
    card.add_secondary()?;
    card.add_ranking()?;
    // The answer of a card is one JSON document (CON-10.19).
    let parts = card.assembly.parts.iter_mut();
    parts.for_each(|part| part.is_small = true);
    let compared = std::mem::take(&mut card.compared);
    for compared in &compared {
        card.assembly.compare(compared);
    }
    card.assembly.add_calculations(&panel.body, &compared);
    if context.input.then.is_some()
        && let Some(then) = card.assembly.add_then(PartPosition(0))
    {
        card.assembly.compare_with_then(then);
    }
    Ok(card.assembly)
}

impl<'a> Card<'_, 'a> {
    /// The comparisons of the panel, each with its position and its way.
    fn comparisons(&self) -> impl Iterator<Item = (usize, &'a Node, Way)> + use<'a> {
        let nodes = items(self.panel.body.data, "comparisons")
            .iter()
            .enumerate();
        nodes.filter_map(|(position, node)| Some((position, node, way_of(node)?)))
    }

    /// The metric the comparison `node`, at `position`, names by `name`.
    fn metric(&self, node: &'a Node, name: &str, position: usize) -> Result<Selected<'a>, Failure> {
        let named = member(node, name).and_then(Named::read);
        let found = named.and_then(|name| self.context.model.metric(name));
        Ok(Selected {
            item: found.ok_or_else(no_such_part)?,
            grain: None,
            place: COMPARISONS,
            position,
            origin: self.panel.body.origin.property(COMPARISONS).index(position),
        })
    }

    /// The date of the value when its range is one period: a metric of the model that is of another
    /// period needs it in the query (Menura CTX-3.1), and the value stays one figure.
    fn period_of_value(&self) -> Option<Selected<'a>> {
        let clause = self.value.clauses.get(self.value.range?)?;
        let unit = self.context.today.single_unit(self.value.days()?)?;
        let mut trend = self.panel.body.of_place("trend_by");
        let own = trend.find(|item| self.context.item_of(item) == Some(clause.field));
        Some(Selected {
            item: clause.field,
            grain: clause.field.grain(Some(unit)),
            place: own.map_or(DATE_RANGE, |item| item.place),
            position: 0,
            origin: clause.origin.clone(),
        })
    }

    /// Adds the query of the value, with the metrics of the model it is compared with (KPI-1.25).
    fn add_value(&mut self) -> Result<(), Failure> {
        let mut query = self.value.clone();
        let comparisons = self.comparisons();
        let of_context: Vec<(usize, &Node)> = comparisons
            .filter(|(_, _, way)| *way == Way::Context)
            .map(|(position, node, _)| (position, node))
            .collect();
        let mut asked = Vec::new();
        let period = self.period_of_value();
        if let Some(period) = period.filter(|_| !of_context.is_empty()) {
            let fields = query.fields.len();
            for (output, _) in &mut query.order {
                *output += usize::from(*output >= fields);
            }
            query.fields.push(period);
            if query.limit.is_some() {
                query.order_totally();
            }
            for (position, node) in of_context {
                query
                    .metrics
                    .push(self.metric(node, "context_metric", position)?);
                asked.push((node, query.outputs().count() - 1));
            }
        } else {
            for (position, _) in of_context {
                self.assembly.has_no_range(position)?;
            }
        }
        let part = self.assembly.add(query, Role::Values, None)?;
        for (node, output) in asked {
            let base = base_in(&self.assembly, part, output, &Pairing::default());
            self.compared.push(Compared {
                id: text(node, "id").unwrap_or_default(),
                is_whole: shows_whole(node),
                bases: base.into_iter().collect(),
                not_after: None,
            });
        }
        Ok(())
    }

    /// The query of `metrics` that is like that of the value and brings the row of every card.
    fn like_value(&self, metrics: Vec<Selected<'a>>) -> WideQuery<'a> {
        let mut query = WideQuery {
            fields: self.repeated.clone(),
            metrics,
            order: Vec::new(),
            limit: None,
            ..self.value.clone()
        };
        if !query.fields.is_empty() {
            query.limit = Some(MOST_ROWS_OF_A_PART + 1);
            query.order_totally();
        }
        query
    }

    /// Adds `query`, which must be whole, with the role `role`.
    fn add_part(&mut self, query: WideQuery<'a>, role: Role) -> Result<PartPosition, Failure> {
        let most = query.limit.filter(|limit| *limit > MOST_ROWS_OF_A_PART);
        self.assembly
            .add(query, role, most.map(|_| MOST_ROWS_OF_A_PART))
    }

    /// Says that the comparison `node` is with the metrics of `part`.
    fn compare_with(
        &mut self,
        node: &'a Node,
        part: PartPosition,
        not_after: Option<ceyx_contracts::generated::Instant>,
        is_whole: bool,
    ) {
        let pairing = self.assembly.pairing(part, None);
        let found = self.assembly.parts.get(part.0);
        let outputs = found.map_or(0..0, |part| part.query.fields.len()..part.columns.len());
        let base_of = |output| base_in(&self.assembly, part, output, &pairing);
        let bases = outputs.filter_map(base_of).collect();
        self.compared.push(Compared {
            id: text(node, "id").unwrap_or_default(),
            is_whole,
            bases,
            not_after,
        });
    }

    /// Adds the comparisons with another period and with another metric.
    fn add_comparisons(&mut self) -> Result<(), Failure> {
        for (position, node, way) in self.comparisons() {
            let query = match way {
                Way::Period(kind) => {
                    let days = self.value.days();
                    let of = |days| self.context.today.compared(days, kind, None);
                    let Some(other) = days.and_then(of) else {
                        self.assembly.has_no_range(position)?;
                        continue;
                    };
                    let mut metrics = self.value.metrics.clone();
                    for metric in &mut metrics {
                        metric.place = COMPARISONS;
                        metric.position = position;
                    }
                    self.like_value(metrics).in_days(other.days)
                }
                Way::Metric => self.like_value(vec![self.metric(node, "metric", position)?]),
                Way::Context | Way::Target => continue,
            };
            let days = self.value.days().filter(|_| way != Way::Metric);
            let ends = days.and_then(|days| self.context.today.end_of(days));
            let part = self.add_part(query, Role::Comparison)?;
            self.compare_with(node, part, ends, shows_whole(node));
        }
        Ok(())
    }

    /// Adds the targets: a metric is asked, a constant is not (KPI-1.25).
    fn add_targets(&mut self) -> Result<(), Failure> {
        for (position, node, way) in self.comparisons() {
            if way != Way::Target {
                continue;
            }
            if let Some(constant) = member(node, "constant") {
                let base = constant_of(&self.context.model, constant);
                self.compared.push(Compared {
                    id: text(node, "id").unwrap_or_default(),
                    is_whole: true,
                    bases: base.into_iter().collect(),
                    not_after: None,
                });
            } else {
                let query = self.like_value(vec![self.metric(node, "metric", position)?]);
                let part = self.add_part(query, Role::Reference)?;
                self.compare_with(node, part, None, true);
            }
        }
        Ok(())
    }

    /// Adds the trend by the field of `trend`: its own periods, which end with the one that holds the
    /// end of the filter of dates, or today (KPI-1.20).
    fn add_trend(&mut self, trend: Vec<Selected<'a>>) -> Result<(), Failure> {
        let Some(date) = trend.into_iter().next() else {
            return Ok(());
        };
        let mut query = self.like_value(self.value.metrics.clone());
        let asked = self.panel.body.of_place("trend_by").next();
        let level = date.item.level(asked.and_then(|item| item.level));
        let level = level.ok_or_else(no_such_part)?;
        let on_date =
            |clause: &Clause<'_>| clause.field == date.item && matches!(clause.test, Test::Days(_));
        let filter = query.clauses.iter().find(|clause| on_date(clause));
        let end = filter.and_then(|clause| match &clause.test {
            Test::Days(days) => days.to.clone(),
            Test::Values(..) => None,
        });
        let today = &self.context.today;
        let count = self.panel.body.option("trend_periods");
        let count = count.unwrap_or(PERIODS_OF_A_TREND);
        let range = today.last_periods(&end.unwrap_or_else(|| today.day.clone()), level, count)?;
        let origin = filter.map_or_else(|| date.origin.clone(), |clause| clause.origin.clone());
        query.clauses.retain(|clause| !on_date(clause));
        query.range = Some(query.clauses.len());
        query.clauses.push(Clause {
            field: date.item,
            test: Test::Days(Days {
                from: Some(range.first),
                to: Some(range.last),
                length: None,
            }),
            origin,
        });
        query.fields.insert(0, date);
        query.order = vec![(0, false)];
        query.order_totally();
        self.add_part(query, Role::Trend)?;
        Ok(())
    }

    /// Adds the secondary values, a query each.
    fn add_secondary(&mut self) -> Result<(), Failure> {
        for metric in self.context.selected(&self.panel.body, "secondary", true)? {
            let query = self.like_value(vec![metric]);
            self.add_part(query, Role::Secondary)?;
        }
        Ok(())
    }

    /// Adds the ranking: the first members of its field by the value, whichever card they are of.
    fn add_ranking(&mut self) -> Result<(), Failure> {
        let fields = self
            .context
            .selected(&self.panel.body, "ranking_by", false)?;
        if fields.is_empty() {
            return Ok(());
        }
        let mut query = WideQuery {
            metrics: self.value.metrics.iter().take(1).cloned().collect(),
            fields,
            limit: Some(MEMBERS_OF_A_RANKING),
            ..self.value.clone()
        };
        query.order = vec![(query.fields.len(), true)];
        query.order_totally();
        self.add_part(query, Role::Ranking)?;
        Ok(())
    }
}
