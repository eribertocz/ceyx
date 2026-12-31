//! The queries of a chart and of a table without pages (CHT-4.7).

use ceyx_contracts::document::Node;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{PanelResultReceiptRole as Role, PanelType};
use ceyx_dates::CalendarUnit;

use crate::assembly::{Assembly, COMPARISONS};
use crate::compare::{Compared, base_in, constant_of, shows_whole};
use crate::context::Context;
use crate::model::Named;
use crate::nodes::{boolean, items, member, text};
use crate::panel::{Panel, no_such_part, order_of};
use crate::periods::{self, ComparedPeriod};
use crate::plan::{MovedPeriods, Pairing, PartPosition};
use crate::query::{Selected, WideQuery, range_among};

/// The categories a bar chart shows when its author does not say (CHT-6.2).
const BARS_SHOWN: usize = 12;

/// The place of the reference values, as an answer names their items.
const REFERENCE_VALUES: &str = "reference_values";

/// The places of a type of chart: those of its fields, in order, and that of its metrics.
struct Places {
    /// The places of its fields.
    fields: &'static [&'static str],
    /// The place of its metrics.
    metrics: &'static str,
}

/// The places of the type `kind`, for those planned here.
const fn places_of(kind: PanelType) -> Option<Places> {
    match kind {
        PanelType::Bar | PanelType::Line | PanelType::Area | PanelType::Pie => Some(Places {
            fields: &["by", "split_by", "small_multiples"],
            metrics: "value",
        }),
        PanelType::Table => Some(Places {
            fields: &["columns"],
            metrics: "values",
        }),
        _ => None,
    }
}

/// A chart being planned.
struct Chart<'context, 'a> {
    /// The context.
    context: &'context Context<'a>,
    /// Its panel.
    panel: &'context Panel<'a>,
    /// Its marks.
    marks: WideQuery<'a>,
    /// Its field of dates and the level of its axis.
    axis: Option<(Selected<'a>, CalendarUnit)>,
    /// Its answer.
    assembly: Assembly<'a>,
    /// What its value is compared with.
    compared: Vec<Compared<'a>>,
    /// Its reference values, which only a calculation of the author is made with.
    references: Vec<Compared<'a>>,
}

/// The answer of the chart or of the table `panel`.
///
/// # Errors
///
/// `CYX_VIEW_PART_INVALID` when its type is not planned yet, it has no item, or the catalog lacks one
/// of them.
pub(crate) fn plan<'a>(context: &Context<'a>, panel: &Panel<'a>) -> Result<Assembly<'a>, Failure> {
    let places = places_of(panel.kind).ok_or_else(no_such_part)?;
    let mut fields = Vec::new();
    for place in places.fields {
        fields.extend(context.selected(&panel.body, place, false)?);
    }
    let metrics = context.selected(&panel.body, places.metrics, true)?;
    if fields.is_empty() && metrics.is_empty() {
        return Err(no_such_part());
    }
    let by = panel.body.of_place("by").next().and_then(|item| item.level);
    let axis = fields.iter().find(|field| field.place == "by");
    let axis = axis.and_then(|field| Some((field.clone(), field.item.level(by)?)));
    let mut marks = WideQuery {
        range: range_among(
            &panel.scope.clauses,
            axis.as_ref().map(|(field, _)| field.item),
        ),
        clauses: panel.scope.clauses.clone(),
        paths: panel.body.paths(),
        fields,
        metrics,
        ..WideQuery::default()
    };
    order(panel, &mut marks, axis.is_some());
    let mut chart = Chart {
        context,
        panel,
        marks,
        axis,
        assembly: Assembly::default(),
        compared: Vec::new(),
        references: Vec::new(),
    };
    chart.add_marks()?;
    chart.add_whole()?;
    chart.add_periods()?;
    chart.add_references()?;
    let mut compared = std::mem::take(&mut chart.compared);
    for compared in &compared {
        chart.assembly.compare(compared);
    }
    compared.append(&mut chart.references);
    chart.assembly.add_calculations(&panel.body, &compared);
    if context.input.then.is_some()
        && let Some(then) = chart.assembly.add_then(PartPosition(0))
    {
        chart.assembly.compare_with_then(then);
    }
    Ok(chart.assembly)
}

/// Orders and limits `marks` as its panel says (CHT-4.2, CHT-4.6): an axis of dates by its dates, the
/// categories of a chart by the first metric, the largest first, and a table only as its author or
/// its reader ordered it.
fn order(panel: &Panel<'_>, marks: &mut WideQuery<'_>, has_dates: bool) {
    let limit = panel.body.limit();
    let is_ordered = !panel.body.order.is_empty() || limit.is_some();
    if marks.fields.is_empty() {
        return;
    }
    if panel.kind == PanelType::Table {
        marks.limit = limit;
        if is_ordered {
            marks.order = order_of(marks, &panel.body.order, panel.body.limit_order());
            marks.order_totally();
        }
        return;
    }
    marks.order = if has_dates && !is_ordered {
        vec![(0, false)]
    } else {
        order_of(marks, &panel.body.order, panel.body.limit_order())
    };
    marks.order_totally();
    // A limit counts rows, which are the categories only of a chart with one field.
    let is_by_one = marks.fields.len() == 1;
    let shown = (panel.kind == PanelType::Bar && !has_dates)
        .then(|| panel.body.option("shown").unwrap_or(BARS_SHOWN));
    marks.limit = limit.or(shown).filter(|_| is_by_one);
}

impl<'a> Chart<'_, 'a> {
    /// The comparisons of the panel, each with its position.
    fn comparisons(&self) -> impl Iterator<Item = (usize, &'a Node)> + use<'a> {
        items(self.panel.body.data, "comparisons")
            .iter()
            .enumerate()
    }

    /// The metric `node` names by `name`, of the item at `position` of `place`.
    fn metric(
        &self,
        node: &'a Node,
        name: &str,
        (place, position): (&'static str, usize),
    ) -> Result<Selected<'a>, Failure> {
        let named = member(node, name).and_then(Named::read);
        let found = named.and_then(|name| self.context.model.metric(name));
        Ok(Selected {
            item: found.ok_or_else(no_such_part)?,
            grain: None,
            place,
            position,
            origin: self.panel.body.origin.property(place).index(position),
        })
    }

    /// Adds the marks. The metrics they are compared with go in the same query: they are of the same
    /// rows, so nothing more is asked.
    fn add_marks(&mut self) -> Result<(), Failure> {
        let mut query = self.marks.clone();
        let mut asked = Vec::new();
        for (position, node) in self.comparisons() {
            let name = ["context_metric", "metric"].into_iter();
            for name in name.filter(|name| member(node, name).is_some()) {
                query
                    .metrics
                    .push(self.metric(node, name, (COMPARISONS, position))?);
                asked.push((node, query.outputs().count() - 1));
            }
        }
        let days = query.days().cloned().unwrap_or_default();
        let is_by_dates = query.fields.len() == 1;
        let level = self
            .axis
            .as_ref()
            .filter(|_| is_by_dates)
            .map(|(_, level)| *level);
        let is_small = level.is_some_and(|level| {
            let most = query.rows_of_a_small_answer();
            self.context.today.has_at_most(&days, level, most)
        });
        let part = self.assembly.add(query, Role::Values, None)?;
        if let Some(part) = self.assembly.parts.get_mut(part.0) {
            part.is_small = is_small;
        }
        for (node, output) in asked {
            let base = base_in(&self.assembly, part, output, &Pairing::default());
            self.compared.push(Compared {
                id: text(node, "id").unwrap_or_default(),
                is_whole: text(node, "kind") == Some("target") || shows_whole(node),
                bases: base.into_iter().collect(),
                not_after: None,
            });
        }
        for (_, node) in self.comparisons() {
            if let Some(constant) = member(node, "constant") {
                let base = constant_of(&self.context.model, constant);
                self.compared.push(Compared {
                    id: text(node, "id").unwrap_or_default(),
                    is_whole: true,
                    bases: base.into_iter().collect(),
                    not_after: None,
                });
            }
        }
        Ok(())
    }

    /// Adds the whole that the marks divide, a query without the field that divides it: a pie always
    /// has one, another chart when its author says that its parts add up (CHT-1.3, CON-3.19).
    fn add_whole(&mut self) -> Result<(), Failure> {
        let is_pie = self.panel.kind == PanelType::Pie;
        let has_whole = is_pie || self.panel.body.has_parts_of_whole();
        if !has_whole || self.panel.kind == PanelType::Table {
            return Ok(());
        }
        let is_split = self
            .marks
            .fields
            .iter()
            .any(|field| field.place == "split_by");
        let divides = if is_split { "split_by" } else { "by" };
        let mut query = self.marks.clone();
        query.fields.retain(|field| field.place != divides);
        query.order = Vec::new();
        query.limit = None;
        self.assembly.add(query, Role::Totals, None)?;
        Ok(())
    }

    /// Adds the comparisons with another period: the marks with their range moved (CHT-4.8).
    fn add_periods(&mut self) -> Result<(), Failure> {
        for (position, node) in self.comparisons() {
            let kind = match text(node, "kind") {
                Some("previous_period") => ComparedPeriod::Previous,
                Some("same_period_last_year") => ComparedPeriod::SameOfLastYear,
                _ => continue,
            };
            if member(node, "context_metric").is_some() {
                continue;
            }
            let level = self.axis.as_ref().map(|(_, level)| *level);
            let days = self.marks.days();
            let other = days.and_then(|days| self.context.today.compared(days, kind, level));
            let Some(other) = other else {
                self.assembly.has_no_range(position)?;
                continue;
            };
            let not_after = days.and_then(|days| self.context.today.end_of(days));
            let mut query = self.marks.in_days(other.days.clone());
            for metric in &mut query.metrics {
                metric.place = COMPARISONS;
                metric.position = position;
            }
            let is_small = self
                .assembly
                .parts
                .first()
                .is_some_and(|marks| marks.is_small);
            let part = self.assembly.add(query, Role::Comparison, None)?;
            if let Some(part) = self.assembly.parts.get_mut(part.0) {
                part.is_small = is_small;
            }
            let pairing = self.moved_pairing(part, &other);
            self.compare_with(node, part, &pairing, not_after);
        }
        Ok(())
    }

    /// How the marks fit the part `part`, of the period `other`.
    fn moved_pairing(&self, part: PartPosition, other: &periods::Compared) -> Pairing {
        let axis = self.axis.as_ref().map(|(field, _)| field.item);
        let position = self
            .marks
            .fields
            .iter()
            .position(|field| Some(field.item) == axis);
        let column = position.and_then(|position| self.assembly.column(part, position));
        Pairing {
            periods: column.map(|(column, _)| MovedPeriods {
                output: column.output,
                level: other.level,
                shift: other.shift,
                zone: self.context.today.zone.clone(),
            }),
            ..self.assembly.pairing(part, axis)
        }
    }

    /// Says that the comparison `node` is with the metrics of `part`, matched by `pairing`.
    fn compare_with(
        &mut self,
        node: &'a Node,
        part: PartPosition,
        pairing: &Pairing,
        not_after: Option<ceyx_contracts::generated::Instant>,
    ) {
        let found = self.assembly.parts.get(part.0);
        let outputs = found.map_or(0..0, |part| part.query.fields.len()..part.columns.len());
        let base_of = |output| base_in(&self.assembly, part, output, pairing);
        self.compared.push(Compared {
            id: text(node, "id").unwrap_or_default(),
            is_whole: shows_whole(node),
            bases: outputs.filter_map(base_of).collect(),
            not_after,
        });
    }

    /// Adds the reference values that are metrics: one line without the field of the chart, or one
    /// mark for each category with it (CHT-4.9). What they are compared with is only what the author
    /// calculates.
    fn add_references(&mut self) -> Result<(), Failure> {
        for (position, node) in items(self.panel.body.data, REFERENCE_VALUES)
            .iter()
            .enumerate()
        {
            let id = text(node, "id").unwrap_or_default();
            let bases = if let Some(constant) = member(node, "constant") {
                constant_of(&self.context.model, constant)
                    .into_iter()
                    .collect()
            } else {
                let metric = self.metric(node, "metric", (REFERENCE_VALUES, position))?;
                let mut query = self.marks.clone();
                query.metrics = vec![metric];
                query.order = Vec::new();
                query.limit = None;
                if boolean(node, "per_category") == Some(true) {
                    query.order_totally();
                } else {
                    query.fields = Vec::new();
                }
                let is_by_category = !query.fields.is_empty();
                let output = query.fields.len();
                let part = self.assembly.add(query, Role::Reference, None)?;
                let pairing = self.assembly.pairing(part, None);
                let base = base_in(&self.assembly, part, output, &pairing);
                base.filter(|_| is_by_category || self.marks.fields.is_empty())
                    .into_iter()
                    .collect()
            };
            self.references.push(Compared {
                id,
                is_whole: false,
                bases,
                not_after: None,
            });
        }
        Ok(())
    }
}
