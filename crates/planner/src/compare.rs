//! The calculations of a panel (PRI-2): those of its comparisons (CON-3.20) and those its author
//! asks for (`calculations`, CON-3.9).

use ceyx_contracts::document::Node;
use ceyx_contracts::generated::{Decimal, Instant};

use crate::assembly::{Assembly, COMPARISONS};
use crate::body::{Body, ItemReference};
use crate::model::{Item, Model, Named, ValueKind};
use crate::nodes::{boolean, items, member, text};
use crate::plan::{
    Calculation, CalculationAsked, CalculationBase, ColumnUsed, Pairing, PartPosition,
};

/// The base of a comparison, or of a calculation of the author.
#[derive(Clone, Debug)]
pub(crate) struct Base<'a> {
    /// What it is.
    pub(crate) base: CalculationBase,
    /// The metric it is of: that a constant was typed against (CON-3.10).
    pub(crate) item: Item<'a>,
}

/// What a panel compares its value with, by its identifier.
#[derive(Clone, Debug)]
pub(crate) struct Compared<'a> {
    /// The identifier of the comparison or of the reference value.
    pub(crate) id: &'a str,
    /// Whether the value is shown as a percentage of it: a target always is (KPI-2.1).
    pub(crate) is_whole: bool,
    /// Its base for each metric of the value; one alone is the base of every one.
    pub(crate) bases: Vec<Base<'a>>,
    /// The end of the periods compared, which must have ended (CHT-4.8).
    pub(crate) not_after: Option<Instant>,
}

/// A constant of the author, `None` when the unit of its metric is no longer the one it was typed
/// with: it is not drawn, and nothing is calculated with it (KPI-1.5, CON-3.10).
pub(crate) fn constant_of<'a>(model: &Model<'a>, constant: &'a Node) -> Option<Base<'a>> {
    let item = model.metric(Named::read(member(constant, "for")?)?)?;
    let value = Decimal::parse(text(constant, "value")?)?;
    (item.unit() == text(constant, "unit")).then_some(Base {
        base: CalculationBase::Constant(value),
        item,
    })
}

/// Whether two metrics can be calculated with: exact decimals or integers (CON-1.27), of one unit.
fn are_alike(value: Item<'_>, base: Item<'_>) -> bool {
    value.values() == ValueKind::Exact
        && base.values() == ValueKind::Exact
        && value.unit() == base.unit()
}

impl<'a> Assembly<'a> {
    /// Adds what is calculated of the value and `compared`: the difference, the percentage it is
    /// unless the metric is one itself (KPI-1.4), and the percentage of a target.
    pub(crate) fn compare(&mut self, compared: &Compared<'a>) {
        let value = PartPosition(0);
        let Some(part) = self.parts.first() else {
            return;
        };
        let outputs = part.query.fields.len()..part.columns.len();
        let of_value: Vec<(ColumnUsed, Item<'a>)> = outputs
            .filter_map(|output| self.column(value, output))
            .filter(|(_, selected)| selected.place != COMPARISONS)
            .map(|(column, selected)| (column, selected.item))
            .collect();
        let only = compared.bases.first().filter(|_| compared.bases.len() == 1);
        for (position, (column, item)) in of_value.into_iter().enumerate() {
            let base = compared.bases.get(position).or(only);
            let Some(base) = base.filter(|base| are_alike(item, base.item)) else {
                continue;
            };
            let of =
                |calculation: fn(CalculationBase) -> Calculation| calculation(base.base.clone());
            let mut kinds = vec![of(Calculation::Difference)];
            if !item.is_percentage() {
                kinds.push(of(Calculation::PercentageDifference));
            }
            if compared.is_whole {
                kinds.push(of(Calculation::PercentageOf));
            }
            for calculation in kinds {
                self.calculate(compared.id, column.clone(), calculation, base.item.label());
                if let Some(added) = self.calculations.last_mut() {
                    added.not_after.clone_from(&compared.not_after);
                }
            }
        }
    }

    /// Adds `calculation` of `value`, a column of the first part, for what `id` names.
    fn calculate(&mut self, id: &str, value: ColumnUsed, calculation: Calculation, label: &str) {
        let mut asked = CalculationAsked {
            name: String::new(),
            label: label.to_owned(),
            part: PartPosition(0),
            value,
            calculation,
            not_after: None,
        };
        asked.name = self.unique(&format!("{id}_{}", asked.kind().as_str()));
        self.calculations.push(asked);
    }

    /// Adds the differences with the moment to compare with, whose rows are those of `then`
    /// (CON-10.12).
    pub(crate) fn compare_with_then(&mut self, then: PartPosition) {
        let first = self.parts.first();
        let outputs = first.map_or(0..0, |part| part.query.fields.len()..part.columns.len());
        let pairing = self.pairing(PartPosition(0), None);
        let bases = outputs.filter_map(|output| {
            let (column, selected) = self.column(then, output)?;
            let is_of_value = selected.place != COMPARISONS;
            is_of_value.then(|| Base {
                base: CalculationBase::OfPart {
                    part: then,
                    column,
                    pairing: pairing.clone(),
                },
                item: selected.item,
            })
        });
        let compared = Compared {
            id: "then",
            is_whole: false,
            bases: bases.collect(),
            not_after: None,
        };
        self.compare(&compared);
    }

    /// Adds the calculations the author asks for in `body`, whose comparisons and reference values
    /// are `compared`. One that names what the answer does not have is left out, and so is a rank
    /// over a list that is cut (CON-10.10).
    pub(crate) fn add_calculations(&mut self, body: &Body<'a>, compared: &[Compared<'a>]) {
        for node in items(body.data, "calculations") {
            let of = member(node, "of").and_then(ItemReference::read);
            let Some((column, item)) = of.and_then(|of| operand(self, of)) else {
                continue;
            };
            let calculation = if text(node, "kind") == Some("rank") {
                self.rank(node, item)
            } else {
                let against = member(node, "against").and_then(ItemReference::read);
                let base = against.and_then(|against| base_of(self, against, compared, &column));
                let base = base.filter(|base| are_alike(item, base.item));
                base.and_then(|base| of_author(text(node, "kind")?, item, base.base))
            };
            if let Some(calculation) = calculation {
                let label = text(node, "label").unwrap_or(item.label());
                let id = text(node, "id").unwrap_or_default();
                self.calculate(id, column, calculation, label);
            }
        }
    }

    /// The rank the author asks for by `node` of the values of `item`; `None` when the list is cut,
    /// or the values are not exact.
    fn rank(&self, node: &Node, item: Item<'_>) -> Option<Calculation> {
        let is_cut = self.parts.first()?.query.limit.is_some();
        let mut within = self.pairing(PartPosition(0), None).members;
        within.pop();
        if boolean(node, "within_parent") != Some(true) {
            within.clear();
        }
        (!is_cut && item.values() == ValueKind::Exact).then(|| Calculation::Rank {
            smallest_first: boolean(node, "smallest_first") == Some(true),
            within,
        })
    }
}

/// The calculation the author names `kind`, of `item` and `base` (CON-3.9). The change of a
/// percentage is its difference, never a percentage of it (KPI-1.4).
fn of_author(kind: &str, item: Item<'_>, base: CalculationBase) -> Option<Calculation> {
    Some(match kind {
        "difference" => Calculation::Difference(base),
        "percent_difference" if item.is_percentage() => Calculation::Difference(base),
        "percent_difference" => Calculation::PercentageDifference(base),
        "percent_of" => Calculation::PercentageOf(base),
        _ => return None,
    })
}

/// The column of the first part of `assembly` that `reference` names.
fn operand<'a>(
    assembly: &Assembly<'a>,
    reference: ItemReference<'_>,
) -> Option<(ColumnUsed, Item<'a>)> {
    let ItemReference::Place(place, position) = reference else {
        return None;
    };
    let first = PartPosition(0);
    let output = assembly.output_of(first, place, position)?;
    let (column, selected) = assembly.column(first, output)?;
    Some((column, selected.item))
}

/// The base that `reference` names for the value in `column`.
fn base_of<'a>(
    assembly: &Assembly<'a>,
    reference: ItemReference<'_>,
    compared: &[Compared<'a>],
    column: &ColumnUsed,
) -> Option<Base<'a>> {
    match reference {
        ItemReference::Place(..) => {
            let (column, item) = operand(assembly, reference)?;
            Some(Base {
                base: CalculationBase::Column(column),
                item,
            })
        }
        ItemReference::Identifier(id) => {
            let found = compared.iter().find(|compared| compared.id == id)?;
            let part = assembly.parts.first()?;
            let columns = part.columns.iter().skip(part.query.fields.len());
            let position = columns
                .map(|column| &column.name)
                .position(|name| *name == column.name);
            let own = position.and_then(|position| found.bases.get(position));
            own.or_else(|| found.bases.first().filter(|_| found.bases.len() == 1))
                .cloned()
        }
    }
}

/// The base that is the output at `output` of `part`, matched by `pairing`.
pub(crate) fn base_in<'a>(
    assembly: &Assembly<'a>,
    part: PartPosition,
    output: usize,
    pairing: &Pairing,
) -> Option<Base<'a>> {
    let (column, selected) = assembly.column(part, output)?;
    let base = if part == PartPosition(0) {
        CalculationBase::Column(column)
    } else {
        CalculationBase::OfPart {
            part,
            column,
            pairing: pairing.clone(),
        }
    };
    Some(Base {
        base,
        item: selected.item,
    })
}

/// Whether the comparison `node` shows the value as a percentage of the other (CON-3.20).
pub(crate) fn shows_whole(node: &Node) -> bool {
    items(node, "show").contains(&Node::Text("percent_of".to_owned()))
}
