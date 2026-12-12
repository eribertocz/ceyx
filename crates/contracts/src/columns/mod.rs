//! The check of the values of Accipiter against their columns (CON-1.27, CON-10.15): the part
//! of the reader of `ceyx.panel_result` that runs after its schema part, on the typed value.
//!
//! Each row of `rows` and of `then.rows` has one cell per item of `columns`, and each cell is
//! `null` only in a nullable column and otherwise in the form of the column's `type`, as
//! CON-1.27 reads Accipiter's table. The `value` of each member is of the only item of
//! `columns`. Every failure is `CYX_CON_VALUE_INVALID` at the row, the value or the element of
//! a list that fails; the findings are sorted and capped as CON-1.19.
//!
//! The check reads each value as kept and changes nothing (CON-10.7). It is a function of the
//! values and their columns only, so the same document gives the same findings on every
//! platform (ENG-4.1).

mod form;
mod text;
mod value;

use form::Form;

use crate::document::{AccipiterValue, Finding, Findings, JsonPointer, ReadDocument, Rejection};
use crate::error::ErrorCode;
use crate::generated::{PanelResultColumn, PanelResultDocument};

/// Checks the values of `read`, the typed value of `document`, against their columns.
///
/// # Errors
///
/// Every finding of the check, sorted and capped (CON-1.19).
pub fn check_panel_result(
    document: &ReadDocument,
    read: &PanelResultDocument,
) -> Result<(), Rejection> {
    let mut check = Check {
        document,
        findings: Vec::new(),
    };
    let columns = read.columns.as_deref().unwrap_or_default();
    let root = JsonPointer::root();
    if let Some(rows) = &read.rows {
        check.rows(columns, rows, &root.property("rows"));
    }
    if let Some(rows) = read.then.as_ref().and_then(|then| then.rows.as_ref()) {
        check.rows(columns, rows, &root.property("then").property("rows"));
    }
    if let Some(members) = &read.members {
        let place = root.property("members");
        match read.columns.as_deref() {
            Some([column]) => {
                for (index, member) in members.iter().enumerate() {
                    let value_place = place.index(index).property("value");
                    check.cell(column, &member.value, value_place);
                }
            }
            _ => check.invalid(place),
        }
    }
    Rejection::new(Findings::new(check.findings)).map_or(Ok(()), Err)
}

/// The findings of the check of one document.
struct Check<'document> {
    /// The document read, which gives the position of each place.
    document: &'document ReadDocument,
    /// The findings, in the order they were found.
    findings: Vec<Finding>,
}

impl Check<'_> {
    /// Adds `CYX_CON_VALUE_INVALID` at `place`.
    fn invalid(&mut self, place: JsonPointer) {
        let position = self.document.position_of(&place);
        let finding = Finding::new(ErrorCode::CON_VALUE_INVALID, place, position, Vec::new());
        self.findings.push(finding);
    }

    /// Checks `rows`, at `place`, against `columns`: a row of another length is invalid as a
    /// whole and its cells are not checked.
    fn rows(
        &mut self,
        columns: &[PanelResultColumn],
        rows: &[Vec<AccipiterValue>],
        place: &JsonPointer,
    ) {
        for (index, row) in rows.iter().enumerate() {
            let row_place = place.index(index);
            if row.len() != columns.len() {
                self.invalid(row_place);
                continue;
            }
            for (position, (column, cell)) in columns.iter().zip(row).enumerate() {
                self.cell(column, cell, row_place.index(position));
            }
        }
    }

    /// Checks the value `cell`, at `place`, against `column`.
    fn cell(&mut self, column: &PanelResultColumn, cell: &AccipiterValue, place: JsonPointer) {
        if matches!(cell, AccipiterValue::Null) {
            if !column.nullable {
                self.invalid(place);
            }
            return;
        }
        value::check(&Form::of_column(column), cell, place, &mut |failed| {
            self.invalid(failed);
        });
    }
}
