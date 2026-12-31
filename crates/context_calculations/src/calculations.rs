//! The four calculations over the rows of a result.

use std::collections::HashMap;

use ceyx_contracts::document::AccipiterValue;
use ceyx_contracts::generated::{
    Decimal, PanelResultCalculatedColumn, PanelResultCalculatedValue,
    PanelResultCalculatedValueNotComputed as NotComputed, PanelResultElementType, PanelResultPair,
};
use ceyx_dates::GregorianCalendar;
use ceyx_planner::{Calculation, CalculationAsked, CalculationBase, Pairing};

use crate::calculate::{Calculate, CalculationRefusal};
use crate::exact::Exact;
use crate::held::HeldResult;
use crate::pairs;

/// What one calculation gives.
type Computed = Result<Decimal, NotComputed>;

/// The values of a column, `None` where a row has none.
type Values = Vec<Option<Exact>>;

/// The calculations in exact decimals (ENG-4.5).
#[derive(Clone, Debug, Default)]
pub struct ExactCalculations {
    /// The calendar the periods are moved in.
    calendar: GregorianCalendar,
}

impl ExactCalculations {
    /// The calculations.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl Calculate for ExactCalculations {
    fn column(
        &self,
        asked: &CalculationAsked,
        result: &HeldResult<'_>,
    ) -> Result<PanelResultCalculatedColumn, CalculationRefusal> {
        let values = values_of(result, &asked.value.output)?;
        let computed = match &asked.calculation {
            Calculation::Rank {
                smallest_first,
                within,
            } => ranks(&values, *smallest_first, &groups(result, within)?),
            Calculation::Difference(base)
            | Calculation::PercentageDifference(base)
            | Calculation::PercentageOf(base) => {
                let bases = match base {
                    CalculationBase::Column(column) => values_of(result, &column.output)?,
                    CalculationBase::Constant(constant) => {
                        vec![Exact::read(constant.as_str()); values.len()]
                    }
                    CalculationBase::OfPart { .. } => return Err(CalculationRefusal::OtherBase),
                };
                compared(&asked.calculation, &values, &bases)
            }
        };
        Ok(column_of(asked, computed))
    }

    fn pairs(
        &self,
        pairing: &Pairing,
        now: &HeldResult<'_>,
        then: &HeldResult<'_>,
    ) -> Result<Vec<PanelResultPair>, CalculationRefusal> {
        pairs::matched(&self.calendar, pairing, now, then)
    }

    fn paired_column(
        &self,
        asked: &CalculationAsked,
        pairs: &[PanelResultPair],
        now: &HeldResult<'_>,
        then: &HeldResult<'_>,
    ) -> Result<PanelResultCalculatedColumn, CalculationRefusal> {
        let Some(CalculationBase::OfPart { column, .. }) = asked.base() else {
            return Err(CalculationRefusal::OtherBase);
        };
        let (values, bases) = (
            values_of(now, &asked.value.output)?,
            values_of(then, &column.output)?,
        );
        let of_pairs = |values: &Values, row: fn(&PanelResultPair) -> Option<usize>| {
            let of_pair = |pair| values.get(row(pair)?).copied().flatten();
            pairs.iter().map(of_pair).collect::<Values>()
        };
        let values = of_pairs(&values, pairs::row_of_now);
        let bases = of_pairs(&bases, pairs::row_of_then);
        Ok(column_of(
            asked,
            compared(&asked.calculation, &values, &bases),
        ))
    }
}

/// The calculated column `asked` whose values are `computed`.
fn column_of(asked: &CalculationAsked, computed: Vec<Computed>) -> PanelResultCalculatedColumn {
    let value_of = |computed: Computed| match computed {
        Ok(value) => PanelResultCalculatedValue {
            not_computed: None,
            value: Some(value),
        },
        Err(reason) => PanelResultCalculatedValue {
            not_computed: Some(reason),
            value: None,
        },
    };
    PanelResultCalculatedColumn {
        kind: asked.kind(),
        label: asked.label.clone(),
        name: asked.name.clone(),
        of: asked.of(),
        values: computed.into_iter().map(value_of).collect(),
    }
}

/// The values of the column `name` of `result`.
fn values_of(result: &HeldResult<'_>, name: &str) -> Result<Values, CalculationRefusal> {
    let place = result.place_of(name)?;
    let is_exact = result.columns().get(place).is_some_and(|column| {
        matches!(
            column.form.r#type,
            PanelResultElementType::Integer | PanelResultElementType::Decimal
        )
    });
    if !is_exact {
        return Err(CalculationRefusal::NotExact);
    }
    let value_of = |row: &Vec<AccipiterValue>| match row.get(place) {
        Some(AccipiterValue::Null) => Ok(None),
        Some(value) => Exact::of(value)
            .map(Some)
            .ok_or(CalculationRefusal::NotExact),
        None => Err(CalculationRefusal::ColumnMissing),
    };
    result.rows().iter().map(value_of).collect()
}

/// `calculation` of each value and its base. Without one of them there is nothing to compare.
fn compared(calculation: &Calculation, values: &Values, bases: &Values) -> Vec<Computed> {
    let compute = |value: Exact, base: Exact| match calculation {
        Calculation::PercentageDifference(_) => value.percentage_difference(base),
        Calculation::PercentageOf(_) => value.percentage_of(base),
        Calculation::Difference(_) | Calculation::Rank { .. } => value.difference(base),
    };
    let of_row = |(value, base): (&Option<Exact>, &Option<Exact>)| {
        let (value, base) = value.zip(*base).ok_or(NotComputed::NoBasis)?;
        compute(value, base)
    };
    values.iter().zip(bases).map(of_row).collect()
}

/// The group each row of `result` is ranked in, a number for each combination of the values of the
/// columns `within`.
fn groups(result: &HeldResult<'_>, within: &[String]) -> Result<Vec<usize>, CalculationRefusal> {
    let places = result.places_of(within)?;
    let mut known = HashMap::new();
    let group_of = |row: &Vec<AccipiterValue>| {
        let next = known.len();
        *known.entry(pairs::key_of(row, &places)).or_insert(next)
    };
    Ok(result.rows().iter().map(group_of).collect())
}

/// The rank of each value among those of its group: equal values share one, and the next is skipped
/// (PVT-5.5). A row without a value has none.
fn ranks(values: &Values, smallest_first: bool, groups: &[usize]) -> Vec<Computed> {
    let mut ordered: Vec<(usize, Exact, usize)> = values
        .iter()
        .zip(groups)
        .enumerate()
        .filter_map(|(row, (value, group))| value.map(|value| (*group, value, row)))
        .collect();
    ordered.sort_by(|(group, value, _), (other_group, other_value, _)| {
        let order = value.cmp(other_value);
        let order = if smallest_first {
            order
        } else {
            order.reverse()
        };
        group.cmp(other_group).then(order)
    });
    let mut ranks = vec![Err(NotComputed::NoBasis); values.len()];
    let mut start_of_group = 0;
    let mut start_of_equals = 0;
    for (place, (group, value, row)) in ordered.iter().enumerate() {
        let before = place.checked_sub(1).and_then(|before| ordered.get(before));
        if before.is_none_or(|(other, _, _)| other != group) {
            (start_of_group, start_of_equals) = (place, place);
        } else if before.is_none_or(|(_, other, _)| other != value) {
            start_of_equals = place;
        }
        if let Some(rank) = ranks.get_mut(*row) {
            let number = (start_of_equals - start_of_group + 1).to_string();
            *rank = Decimal::parse(&number).ok_or(NotComputed::Overflow);
        }
    }
    ranks
}
