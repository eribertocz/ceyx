//! What Ceyx calculates beside the values of an answer (CON-10.10, CON-10.11, CON-10.19).

use ceyx_context_calculations::{Calculate, HeldResult};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{Instant, PanelResultCalculatedColumn};
use ceyx_planner::{CalculationAsked, CalculationBase};

use super::gathered::Gathered;
use super::trust::ordered;

/// What came of the calculations of an answer.
pub(super) enum Calculated {
    /// These columns, one value for each row of the value. A calculation of a period in progress, or
    /// with a part that failed, is not among them.
    Columns(Vec<PanelResultCalculatedColumn>),
    /// One of the results is over the bound of PRF-3.4: the values go without any.
    TooManyRows,
}

/// Whether the periods `asked` compares have ended (CHT-4.4, KPI-1.2): by the moment of the data of the
/// value, or by `today`, that of the session, when its receipt has none.
fn has_ended(asked: &CalculationAsked, gathered: &Gathered<'_>, today: &Instant) -> bool {
    let data = gathered.value.answered.receipt.data_as_of();
    let end = asked.not_after.as_ref();
    end.is_none_or(|end| ordered(data.unwrap_or(today)) >= ordered(end))
}

/// The columns that `calculations` give for `asked` over the parts `gathered`, in a session whose
/// "today" is `today`.
///
/// # Errors
///
/// `CYX_INTERNAL` when the plan and a result do not fit.
pub(super) fn calculated(
    calculations: &dyn Calculate,
    asked: &[CalculationAsked],
    gathered: &Gathered<'_>,
    today: &Instant,
) -> Result<Calculated, Failure> {
    let asked = asked
        .iter()
        .filter(|asked| has_ended(asked, gathered, today));
    let mut columns = Vec::new();
    for asked in asked {
        let Some(value) = gathered.value.held() else {
            return Ok(Calculated::TooManyRows);
        };
        let Some(CalculationBase::OfPart { part, .. }) = asked.base() else {
            let column = calculations.column(asked, &value);
            columns.push(column.map_err(|_| Failure::internal())?);
            continue;
        };
        let mut beside = gathered.beside.iter();
        // Nothing is compared with a part that failed: the answer is `partial`.
        let Some(base) = beside.find(|found| found.position == *part) else {
            continue;
        };
        let Some(base) = base.held() else {
            return Ok(Calculated::TooManyRows);
        };
        columns.push(paired(calculations, asked, &value, &base)?);
    }
    Ok(Calculated::Columns(columns))
}

/// The column `asked` over the rows of `value`, each with the one of `base` that is of the same member.
fn paired(
    calculations: &dyn Calculate,
    asked: &CalculationAsked,
    value: &HeldResult<'_>,
    base: &HeldResult<'_>,
) -> Result<PanelResultCalculatedColumn, Failure> {
    let Some(CalculationBase::OfPart { pairing, .. }) = asked.base() else {
        return Err(Failure::internal());
    };
    let pairs = calculations.pairs(pairing, value, base);
    let mut pairs = pairs.map_err(|_| Failure::internal())?;
    // The first pairs are the rows of the value; those only in the base have none.
    pairs.truncate(value.rows().len());
    let column = calculations.paired_column(asked, &pairs, value, base);
    column.map_err(|_| Failure::internal())
}
