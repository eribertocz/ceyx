//! The calculations.

use ceyx_contracts::generated::{PanelResultCalculatedColumn, PanelResultPair};
use ceyx_planner::{CalculationAsked, Pairing};

use crate::held::HeldResult;

/// A calculation the result cannot give: the plan and the result do not fit. It is a defect of
/// Ceyx, and holds nothing of the values (ENG-3.10). A value that cannot be computed is not a
/// refusal: it carries its reason (CON-10.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalculationRefusal {
    /// A column the calculation names is not in the result.
    ColumnMissing,
    /// A column the calculation names does not hold exact decimals or integers.
    NotExact,
    /// A column of periods holds something else, or a period out of the calendar.
    NotPeriods,
    /// The base is in another part and no rows were matched, or the other way round.
    OtherBase,
}

/// Computes what CON-10.11 and CON-10.12 add to the values of Accipiter. Each is a pure function:
/// the same rows give the same values on every platform (CON-10.6).
pub trait Calculate: Send + Sync {
    /// The calculated column `asked` over `result`: one value for each row. Its base is a column of
    /// `result` or a constant.
    ///
    /// # Errors
    ///
    /// [`CalculationRefusal`] when `result` is not the one `asked` was planned for.
    fn column(
        &self,
        asked: &CalculationAsked,
        result: &HeldResult<'_>,
    ) -> Result<PanelResultCalculatedColumn, CalculationRefusal>;

    /// The rows of `now` and `then`, matched as `pairing` says: in the order of `now`, then those
    /// only in `then` (CON-10.12). So the first pairs, one for each row of `now`, are its rows.
    ///
    /// # Errors
    ///
    /// [`CalculationRefusal::ColumnMissing`] when one of the results lacks a column of `pairing`,
    /// and [`CalculationRefusal::NotPeriods`] when that of the periods holds none.
    fn pairs(
        &self,
        pairing: &Pairing,
        now: &HeldResult<'_>,
        then: &HeldResult<'_>,
    ) -> Result<Vec<PanelResultPair>, CalculationRefusal>;

    /// The calculated column `asked` over the pairs of `now` and `then`: one value for each of
    /// `pairs`.
    ///
    /// # Errors
    ///
    /// As [`Calculate::column`].
    fn paired_column(
        &self,
        asked: &CalculationAsked,
        pairs: &[PanelResultPair],
        now: &HeldResult<'_>,
        then: &HeldResult<'_>,
    ) -> Result<PanelResultCalculatedColumn, CalculationRefusal>;
}
