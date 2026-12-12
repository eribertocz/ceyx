//! The check of the values of Accipiter against their columns, by the reader of
//! `ceyx.panel_result` (CON-1.19, CON-1.27, CON-10.15): test cases 35, 36 and 40 to 44 of the
//! contracts and the order and cap of its findings. The documents are written from the example
//! `ready_with_a_calculated_column.json`.

use super::{codes_and_places, every_text_is_nfc, limits, version};
use crate::document::{ContractName, ReadDocument, Rejection, canonical_bytes, read_document};
use crate::generated::read_and_write;

/// The receipt of the example, as written in it.
const RECEIPT: &str = r#"{"role":"values","receipt":"eyJhbGciOiJFZERTQSIsImtpZCI6ImFjYy0yMDI2LTExIn0.eyJjb250cmFjdCI6ImFjY2lwaXRlci5yZWNlaXB0In0.c2lnbmF0dXJlLW9mLXRoZS1leGFtcGxl","id":"0193a1b2-7c3d-7e4f-8a5b-6c7d8e9f0a1b","from_cache":false}"#;

/// The code of every finding of the check.
pub(super) const INVALID: &str = "CYX_CON_VALUE_INVALID";

/// A column of type and parameters `form` (`"type":"float","bits":64`), nullable or not.
pub(super) fn column(form: &str, nullable: bool) -> String {
    format!(
        r#"{{"name":"c","item":{{"place":"values","position":0}},{form},"nullable":{nullable},"label":"C"}}"#
    )
}

/// A `ready` answer of the part `part` with `columns` and the fields `rest` (`"rows":[…]`).
pub(super) fn answer(part: &str, columns: &[String], rest: &str) -> String {
    let target = if part == "members" {
        r#""filter":"f_region""#
    } else {
        r#""panel":"p_sales_trend""#
    };
    format!(
        r#"{{"contract":"ceyx.panel_result","contract_version":"1.0.0","ask":"a1",{target},"part":"{part}","sequence":3,"state":"ready","columns":[{}],{rest},"receipts":[{RECEIPT}],"confidence":"verifiable","notices":[],"timing":{{"ceyx_ms":12,"waited_ms":240}}}}"#,
        columns.join(",")
    )
}

/// A `values` answer with `columns` and `rows`.
pub(super) fn with_rows(columns: &[String], rows: &str) -> String {
    answer("values", columns, &format!(r#""rows":{rows}"#))
}

/// Reads `text` as `ceyx.panel_result` without its schema.
fn read_envelope(text: &str) -> Result<ReadDocument, Rejection> {
    read_document(
        text.as_bytes(),
        ContractName::PanelResult,
        &[version("1.0.0")],
        limits(5_000_000, 32),
        &every_text_is_nfc,
    )
}

/// `text` read with the reader of `ceyx.panel_result` and written again in canonical form, or
/// its findings as (code, place).
pub(super) fn outcome(text: &str) -> Result<String, Vec<(&'static str, String)>> {
    let document =
        read_envelope(text).map_err(|rejection| codes_and_places(rejection.findings()))?;
    let written = read_and_write(&document)
        .unwrap_or_else(|| panic!("no reader for ceyx.panel_result"))
        .map_err(|rejection| codes_and_places(rejection.findings()))?;
    Ok(String::from_utf8(canonical_bytes(&written)).unwrap())
}

/// The findings of `text`, empty when it is accepted.
pub(super) fn findings_of(text: &str) -> Vec<(&'static str, String)> {
    outcome(text).err().unwrap_or_default()
}

/// The finding of the check at `place`.
pub(super) fn at(place: &str) -> Vec<(&'static str, String)> {
    vec![(INVALID, place.to_owned())]
}

/// The columns of test cases 35 and 36: nullable text, `float`, `float`, `float`, `interval`.
fn columns_of_case_35(first_nullable: bool) -> Vec<String> {
    let float = column(r#""type":"float","bits":64"#, true);
    vec![
        column(r#""type":"text""#, first_nullable),
        float.clone(),
        float.clone(),
        float,
        column(r#""type":"interval""#, true),
    ]
}

#[test]
fn con_1_27_case_35_values_of_their_columns_are_accepted_and_written_with_the_same_bytes() {
    let rows = r#"[[null,12.5,1e-7,"NaN",{"days":0,"months":1,"nanoseconds":"0"}]]"#;
    let written = outcome(&with_rows(&columns_of_case_35(true), rows)).unwrap();
    assert!(written.contains(&format!(r#""rows":{rows}"#)), "{written}");
}

#[test]
fn con_1_27_case_36_null_in_a_column_that_is_not_nullable_is_invalid_at_the_value() {
    let rows = r#"[[null,12.5,1e-7,"NaN",{"months":1,"days":0,"nanoseconds":"0"}]]"#;
    let text = with_rows(&columns_of_case_35(false), rows);
    assert_eq!(findings_of(&text), at("/rows/0/0"));
}

#[test]
fn con_1_27_case_36_a_decimal_string_in_a_float_column_is_invalid_at_the_value() {
    let rows = r#"[["a","12.50",1e-7,"NaN",{"months":1,"days":0,"nanoseconds":"0"}]]"#;
    let text = with_rows(&columns_of_case_35(true), rows);
    assert_eq!(findings_of(&text), at("/rows/0/1"));
}

#[test]
fn con_1_27_con_10_15_case_36_a_row_of_3_values_for_4_columns_is_invalid_at_the_row() {
    let columns = &columns_of_case_35(true)[..4];
    let text = with_rows(columns, r#"[["a",1,2,3],["a",1,"12.50"]]"#);
    assert_eq!(findings_of(&text), at("/rows/1"));
}

/// The findings of each of `values` alone in a column of `form`, in their order.
pub(super) fn each_in(form: &str, values: &[&str]) -> Vec<Vec<(&'static str, String)>> {
    let columns = [column(form, true)];
    values
        .iter()
        .map(|value| findings_of(&with_rows(&columns, &format!("[[{value}]]"))))
        .collect()
}

/// Asserts that each of `valid` is accepted and each of `invalid` is invalid at its cell, in a
/// column of `form`.
pub(super) fn assert_forms(form: &str, valid: &[&str], invalid: &[&str]) {
    for (value, findings) in valid.iter().zip(each_in(form, valid)) {
        assert_eq!(findings, Vec::new(), "{form}: {value} is valid");
    }
    for (value, findings) in invalid.iter().zip(each_in(form, invalid)) {
        assert_eq!(findings, at("/rows/0/0"), "{form}: {value} is invalid");
    }
}

#[test]
fn con_1_27_case_40_an_integer_column() {
    assert_forms(
        r#""type":"integer","bits":64,"signed":true"#,
        &["12", r#""9007199254740993""#, r#""-9007199254740993""#],
        &["12.5", r#""12""#, r#""0012345678901234567""#],
    );
}

#[test]
fn con_1_27_case_41_a_decimal_column_of_precision_5_and_scale_2() {
    assert_forms(
        r#""type":"decimal","precision":5,"scale":2"#,
        &[r#""123.45""#, r#""-0.50""#],
        &[r#""123.4""#, r#""1234.56""#, r#""0123.45""#, "12.5"],
    );
}

#[test]
fn con_1_27_case_42_a_timestamp_column_of_milliseconds_with_time_zone() {
    assert_forms(
        r#""type":"timestamp","precision":"ms","with_time_zone":true"#,
        &[r#""2026-06-30T16:00:00.123Z""#],
        &[
            r#""2026-06-30T16:00:00Z""#,
            r#""2026-02-30T16:00:00.123Z""#,
            r#""2026-06-30T16:00:00.123""#,
        ],
    );
}

#[test]
fn con_1_27_case_43_a_list_of_text_is_invalid_at_the_element_that_fails() {
    let form = r#""type":"list","element":{"type":"text"}"#;
    let found = each_in(form, &[r#"["a",null]"#, r#"["a",1]"#]);
    assert_eq!(found, vec![Vec::new(), at("/rows/0/0/1")]);
}

#[test]
fn con_1_27_case_44_a_members_answer_with_two_columns_is_invalid_at_members() {
    let text = column(r#""type":"text""#, true);
    let rest =
        r#""rows":[],"members":[{"value":"North","label":"North"},{"value":1,"label":"One"}]"#;
    let found = findings_of(&answer("members", &[text.clone(), text], rest));
    assert_eq!(found, at("/members"));
}

#[test]
fn con_1_27_case_44_a_then_row_of_3_values_for_4_columns_is_invalid_at_that_row() {
    let columns = vec![column(r#""type":"text""#, true); 4];
    let then = format!(
        r#""rows":[],"then":{{"status":"paired","rows":[["a","b","c","d"],["a","b","c"]],"receipts":[{RECEIPT}],"confidence":"verifiable","notices":[],"publication":"p1","pairs":[]}}"#
    );
    assert_eq!(
        findings_of(&answer("values", &columns, &then)),
        at("/then/rows/1")
    );
}

#[test]
fn con_1_19_101_invalid_cells_give_100_findings_in_the_order_of_their_places() {
    let columns = [column(r#""type":"boolean""#, false)];
    let rows = vec!["[1]"; 101].join(",");
    let document = read_envelope(&with_rows(&columns, &format!("[{rows}]"))).unwrap();
    let rejection = read_and_write(&document).unwrap().unwrap_err();
    let findings = rejection.findings();
    let expected: Vec<(&str, String)> = (0..100)
        .map(|row| (INVALID, format!("/rows/{row}/0")))
        .collect();
    assert_eq!(codes_and_places(findings), expected);
    assert_eq!(findings.omitted(), 1);
}

#[test]
fn con_1_27_a_document_the_schema_refuses_gives_only_the_findings_of_the_schema() {
    let columns = [column(r#""type":"boolean""#, false)];
    let text = with_rows(&columns, "[[1]]").replace(r#""ask":"a1""#, r#""ask":"""#);
    assert_eq!(findings_of(&text), vec![(INVALID, "/ask".to_owned())]);
}

#[test]
fn con_1_27_the_examples_of_panel_result_hold_values_of_their_columns() {
    let members = column(r#""type":"text""#, true);
    let rest = r#""rows":[],"members":[{"value":"North","label":"North"},{"value":null,"label":"No region"}]"#;
    assert!(outcome(&answer("members", &[members], rest)).is_ok());
    let rows = r#"[["2026-10-01","1250000.50","1000000.40"],["2026-11-01","987654.00",null]]"#;
    let decimal = column(r#""type":"decimal","precision":18,"scale":2"#, true);
    let columns = [column(r#""type":"date""#, false), decimal.clone(), decimal];
    assert!(outcome(&with_rows(&columns, rows)).is_ok());
}
