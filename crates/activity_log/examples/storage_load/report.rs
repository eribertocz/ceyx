//! The lines of the measurement and its exit code (STO-12.2).

/// The verdict of one row of STO-12.2.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Row {
    /// The identifier of the row, `STO-12.3`.
    pub(crate) id: &'static str,
    /// Each "must be" that did not hold, with its measured value; empty when the row passes.
    pub(crate) failures: Vec<String>,
    /// The line of what was measured.
    pub(crate) measured: String,
    /// The lines printed after it.
    pub(crate) details: Vec<String>,
}

/// The exit code when every row passed.
const PASSED_EXIT_CODE: u8 = 0;

/// The exit code when a row failed.
const FAILED_EXIT_CODE: u8 = 1;

/// The lines of `rows`, in order, and the exit code: for each row, `<id> pass` or
/// `<id> fail: <failures>`, then its line of what was measured, then its details.
pub(crate) fn report(rows: &[Row]) -> (Vec<String>, u8) {
    let mut lines = Vec::new();
    let mut code = PASSED_EXIT_CODE;
    for row in rows {
        if row.failures.is_empty() {
            lines.push(format!("{} pass", row.id));
        } else {
            code = FAILED_EXIT_CODE;
            lines.push(format!("{} fail: {}", row.id, row.failures.join("; ")));
        }
        lines.push(row.measured.clone());
        lines.extend(row.details.iter().cloned());
    }
    (lines, code)
}
