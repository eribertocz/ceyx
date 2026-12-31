//! The four calculations over the largest result that is held whole (PRF-3.4).

use std::error::Error;
use std::hint::black_box;

use ceyx_arrow::ResultColumn;
use ceyx_context_calculations::{
    Calculate, CalculationRefusal, ExactCalculations, HeldResult, MOST_ROWS,
};
use ceyx_contracts::document::{AccipiterValue, SafeInteger};
use ceyx_contracts::generated::{
    PanelResultCalculatedColumn, PanelResultElement, PanelResultElementPrecision,
    PanelResultElementType,
};
use ceyx_planner::{Calculation, CalculationAsked, CalculationBase, ColumnUsed, PartPosition};

/// Why nothing was calculated.
const NOT_CALCULATED: &str = "the result cannot be calculated with";

/// A column of decimals named `name`.
fn column(name: &str) -> ResultColumn {
    ResultColumn {
        name: name.to_owned(),
        form: PanelResultElement {
            bits: None,
            element: None,
            precision: SafeInteger::new(18).map(PanelResultElementPrecision::Integer),
            scale: SafeInteger::new(2),
            signed: None,
            r#type: PanelResultElementType::Decimal,
            with_time_zone: None,
        },
        nullable: true,
    }
}

/// The column `name`, as a calculation uses it.
fn used(name: &str) -> ColumnUsed {
    ColumnUsed {
        output: name.to_owned(),
        name: name.to_owned(),
    }
}

/// Calculates a difference, two percentages and a rank over 10 000 rows, once.
pub fn run() -> Result<(), Box<dyn Error>> {
    let base = || CalculationBase::Column(used("base"));
    let rank = Calculation::Rank {
        smallest_first: false,
        within: Vec::new(),
    };
    let kinds = [
        Calculation::Difference(base()),
        Calculation::PercentageDifference(base()),
        Calculation::PercentageOf(base()),
        rank,
    ];
    let asked = kinds.map(|calculation| CalculationAsked {
        name: "calculated".to_owned(),
        label: "Calculated".to_owned(),
        part: PartPosition(0),
        value: used("value"),
        calculation,
        not_after: None,
    });
    let columns = [column("value"), column("base")];
    // Invented amounts, in no order, none of them zero.
    let amount = |row: usize, factor: usize| {
        let cents = row * factor % 999_983 + 100;
        AccipiterValue::Text(format!("{}.{:02}", cents / 100, cents % 100))
    };
    let rows: Vec<Vec<AccipiterValue>> = (1..=MOST_ROWS)
        .map(|row| vec![amount(row, 7_919), amount(row, 104_729)])
        .collect();
    let result = HeldResult::new(&columns, &rows).ok_or(NOT_CALCULATED)?;
    let calculated = counted_calculations(black_box(&asked), black_box(&result));
    let calculated = black_box(calculated).map_err(|_| NOT_CALCULATED)?;
    if calculated
        .iter()
        .any(|column| column.values.len() != MOST_ROWS)
    {
        return Err(NOT_CALCULATED.into());
    }
    Ok(())
}

/// Each calculation of `asked` over `result`: what is counted, never put inside its caller.
#[inline(never)]
fn counted_calculations(
    asked: &[CalculationAsked],
    result: &HeldResult<'_>,
) -> Result<Vec<PanelResultCalculatedColumn>, CalculationRefusal> {
    let calculations = ExactCalculations::new();
    let column = |asked| calculations.column(asked, result);
    asked.iter().map(column).collect()
}
