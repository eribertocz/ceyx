//! The lines of the measurement and its exit code (STO-12.19, ADM-7.6).

use ceyx_contracts::error::Failure;

/// The exit code when every row passed.
const PASSED_EXIT_CODE: u8 = 0;

/// The exit code when a row failed.
const FAILED_EXIT_CODE: u8 = 1;

/// The verdict of one row of STO-12.2.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Row {
    /// The identifier of the row, `STO-12.5`, and what of it was measured, if it has parts.
    pub(crate) name: String,
    /// What was measured.
    pub(crate) measured: String,
    /// Each "must be" that did not hold; empty when the row passes.
    pub(crate) failures: Vec<String>,
}

impl Row {
    /// The row `name` that measured `measured`, with `failures`.
    pub(crate) fn new(name: &str, measured: String, failures: Vec<String>) -> Self {
        Self {
            name: name.to_owned(),
            measured,
            failures,
        }
    }

    /// The row `name` that could not be measured, because of `failure`.
    pub(crate) fn unmeasured(name: &str, failure: &Failure) -> Self {
        Self::new(
            name,
            "not measured".to_owned(),
            vec![failure.code_text().to_owned()],
        )
    }

    /// Its line: `ok <row>` or `FAIL <row>`, then what was measured, then what failed.
    pub(crate) fn line(&self) -> String {
        if self.failures.is_empty() {
            format!("ok {}: {}", self.name, self.measured)
        } else {
            let failures = self.failures.join("; ");
            format!("FAIL {}: {}; must be: {failures}", self.name, self.measured)
        }
    }
}

/// The exit code of `rows`.
pub(crate) fn exit_code(rows: &[Row]) -> u8 {
    if rows.iter().all(|row| row.failures.is_empty()) {
        PASSED_EXIT_CODE
    } else {
        FAILED_EXIT_CODE
    }
}
