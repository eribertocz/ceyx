//! The columns of an answer (CON-10.7, CON-10.15): what the plan says of each, and the type of
//! Accipiter's result, unchanged.

use ceyx_arrow::ResultColumn;
use ceyx_contracts::generated::{
    PanelResultColumn, PanelResultColumnPrecision, PanelResultColumnPrecisionText,
    PanelResultColumnType, PanelResultElementPrecision,
};
use ceyx_planner::PlannedColumn;

/// The columns `found` in a result, in their order, each by the name `planned` gives it in the answer
/// (CON-10.19); `None` when one was not planned: the plan and the result do not fit.
pub(super) fn columns_of(
    planned: &[PlannedColumn],
    found: &[ResultColumn],
) -> Option<Vec<PanelResultColumn>> {
    found
        .iter()
        .map(|column| {
            let planned = planned
                .iter()
                .find(|planned| planned.output == column.name)?;
            column_of(planned, column)
        })
        .collect()
}

/// The column `found`, planned as `planned`.
fn column_of(planned: &PlannedColumn, found: &ResultColumn) -> Option<PanelResultColumn> {
    let form = &found.form;
    let precision = match form.precision {
        None => None,
        Some(PanelResultElementPrecision::Integer(digits)) => {
            Some(PanelResultColumnPrecision::Integer(digits))
        }
        Some(PanelResultElementPrecision::Text(unit)) => Some(PanelResultColumnPrecision::Text(
            PanelResultColumnPrecisionText::from_text(unit.as_str())?,
        )),
    };
    Some(PanelResultColumn {
        bits: form.bits,
        element: form.element.as_deref().cloned(),
        item: planned.item.clone(),
        label: planned.label.clone(),
        name: planned.name.clone(),
        nullable: found.nullable,
        precision,
        scale: form.scale,
        signed: form.signed,
        r#type: PanelResultColumnType::from_text(form.r#type.as_str())?,
        unit: planned.unit.clone(),
        with_time_zone: form.with_time_zone,
    })
}
