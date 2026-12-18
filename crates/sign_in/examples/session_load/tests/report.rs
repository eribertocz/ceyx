//! The lines of the measurement and its exit code (STO-12.2).

use crate::report::{Row, report};

/// A row of `id`, with `failures`.
fn row(id: &'static str, failures: &[&str]) -> Row {
    Row {
        id,
        failures: failures
            .iter()
            .map(|failure| (*failure).to_owned())
            .collect(),
        measured: format!("{id} measured: invented"),
        details: vec![format!("{id} detail")],
    }
}

#[test]
fn sto_12_2_two_rows_one_failed_print_their_lines_and_exit_1() {
    let rows = [
        row("STO-12.3", &[]),
        row("STO-12.4", &["at most 1.2 requests per saved edit: 1.21"]),
    ];
    let (lines, code) = report(&rows);
    assert_eq!(
        lines,
        [
            "STO-12.3 pass",
            "STO-12.3 measured: invented",
            "STO-12.3 detail",
            "STO-12.4 fail: at most 1.2 requests per saved edit: 1.21",
            "STO-12.4 measured: invented",
            "STO-12.4 detail",
        ]
    );
    assert_eq!(code, 1);
}

#[test]
fn sto_12_2_rows_that_all_pass_exit_0() {
    let (lines, code) = report(&[row("STO-12.3", &[]), row("STO-12.4", &[])]);
    assert_eq!(lines[3], "STO-12.4 pass");
    assert_eq!(code, 0);
}

#[test]
fn sto_12_2_the_failures_of_a_row_are_on_its_one_line() {
    let (lines, _) = report(&[row(
        "STO-12.3",
        &[
            "no edit lost: 1 lost",
            "none applied twice: 2 applied twice",
        ],
    )]);
    assert_eq!(
        lines[0],
        "STO-12.3 fail: no edit lost: 1 lost; none applied twice: 2 applied twice"
    );
}
