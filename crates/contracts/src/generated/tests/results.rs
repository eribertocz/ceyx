//! The forms of the answer of a panel (CON-10).

use super::forms::{findings, one};
use crate::document::ContractName;

/// The three fields of a verified receipt.
const RECEIPTS: &str = r#""receipts":[{"role":"values","receipt":"a.b.c","id":"r1",
    "from_cache":false}],"confidence":"verifiable","notices":[]"#;
/// A column of texts.
const TEXT: &str = r#"{"name":"region","item":{"place":"x","position":0},"type":"text",
    "nullable":true,"label":"Region"}"#;
/// An error of Ceyx.
const ERROR: &str = r#"{"contract":"ceyx.error","contract_version":"1.0.0",
    "code":"CYX_ADM_CALL_TIMEOUT","class":"timeout","source":"ceyx","message":"Any.",
    "request_id":"01938f2a-5b6c-7d8e-9f01-23456789abcd"}"#;

/// The findings of the answer of the state `state` with `rest`.
fn answer(state: &str, rest: &str) -> Vec<(String, String)> {
    of_panel(&format!(
        r#""panel":"sales","part":"values","state":"{state}"{rest}"#
    ))
}

/// The findings of an answer whose fields end with `rest`.
fn of_panel(rest: &str) -> Vec<(String, String)> {
    let body = format!(
        r#"{{"contract":"ceyx.panel_result","contract_version":"1.0.0","ask":"a1","sequence":0,
        "timing":{{"ceyx_ms":1,"waited_ms":2}},{rest}}}"#
    );
    findings(ContractName::PanelResult, &body)
}

/// The findings of a `ready` answer with one column, `column`, no row, and `rest`.
fn ready(column: &str, rest: &str) -> Vec<(String, String)> {
    let rest = format!(r#","columns":[{column}],"rows":[],{RECEIPTS}{rest}"#);
    answer("ready", &rest)
}

#[test]
fn con_10_8_con_10_15_each_state_has_its_own_fields() {
    let rows = format!(r#","columns":[{TEXT}],"rows":[["North"]],{RECEIPTS}"#);
    let partial = format!(r#"{rows},"partial":[{{"role":"comparison","error":{ERROR}}}]"#);
    let error = format!(r#","error":{ERROR}"#);
    let nothing = format!(",{RECEIPTS}");
    for (state, rest) in [
        ("ready", rows.as_str()),
        ("no_results", &nothing),
        ("partial", &partial),
        ("waiting_for_filter", r#","waiting_for":["region"]"#),
        ("not_current", r#","not_current":{"reason":"past_only"}"#),
        ("error", &error),
    ] {
        assert_eq!(answer(state, rest), [], "{state}");
    }
    let missing = |place| one("CYX_CON_FIELD_MISSING", place);
    assert_eq!(answer("partial", &rows), missing("/partial"));
    assert_eq!(answer("waiting_for_filter", ""), missing("/waiting_for"));
    assert_eq!(answer("not_current", ""), missing("/not_current"));
    assert_eq!(answer("error", ""), missing("/error"));
    let invalid = |place| one("CYX_CON_VALUE_INVALID", place);
    assert_eq!(answer("ready", &partial), invalid("/partial"));
    assert_eq!(answer("no_results", &rows), invalid("/rows"));
    assert_eq!(answer("other", ""), invalid("/state"));
}

#[test]
fn con_10_7_con_10_15_test_case_25_an_answer_is_of_a_panel_or_of_a_filter() {
    let waits = r#""state":"waiting_for_filter","waiting_for":["region"]"#;
    let both = format!(r#""panel":"sales","filter":"region","part":"values",{waits}"#);
    let invalid = one("CYX_CON_VALUE_INVALID", "/filter");
    assert_eq!(of_panel(&both), invalid);
    let missing = one("CYX_CON_FIELD_MISSING", "/filter");
    let members = format!(r#""panel":"sales","part":"members",{waits}"#);
    assert_eq!(of_panel(&members), missing);
    let filter = format!(r#""filter":"region","part":"members",{waits}"#);
    assert_eq!(of_panel(&filter), []);
}

#[test]
fn con_10_15_test_case_26_a_column_has_the_parameters_of_its_type_and_no_other() {
    let column = |form: &str| {
        let column = TEXT.replace(r#""type":"text""#, form);
        ready(&column, "")
    };
    for form in [
        r#""type":"boolean""#,
        r#""type":"integer","bits":64,"signed":true"#,
        r#""type":"decimal","precision":38,"scale":2"#,
        r#""type":"float","bits":64"#,
        r#""type":"timestamp","precision":"ms","with_time_zone":true"#,
        r#""type":"list","element":{"type":"decimal","precision":5,"scale":0}"#,
        r#""type":"interval""#,
    ] {
        assert_eq!(column(form), [], "{form}");
    }
    let missing = "CYX_CON_FIELD_MISSING";
    let invalid = "CYX_CON_VALUE_INVALID";
    for (form, code, place) in [
        (r#""type":"decimal","precision":38"#, missing, "scale"),
        (r#""type":"text","scale":2"#, invalid, "scale"),
        (
            r#""type":"timestamp","precision":"minutes","with_time_zone":true"#,
            invalid,
            "precision",
        ),
        (r#""type":"list""#, missing, "element"),
        (r#""type":"money""#, invalid, "type"),
    ] {
        let expected = one(code, &format!("/columns/0/{place}"));
        assert_eq!(column(form), expected, "{form}");
    }
}

#[test]
fn con_10_11_test_case_27_a_calculated_value_is_a_decimal_or_the_reason_it_has_none() {
    let calculated = |kind: &str, value: &str| {
        let column = format!(
            r#","calculated":[{{"name":"c","kind":"{kind}","of":["region"],"label":"C",
            "values":[{value}]}}]"#
        );
        ready(TEXT, &column)
    };
    for kind in [
        "difference",
        "percentage_difference",
        "percentage_of",
        "rank",
    ] {
        assert_eq!(calculated(kind, r#"{"value":"-25.00"}"#), []);
    }
    for reason in ["no_basis", "negative_base", "overflow"] {
        let value = format!(r#"{{"not_computed":"{reason}"}}"#);
        assert_eq!(calculated("difference", &value), []);
    }
    let place = "/calculated/0/values/0";
    let invalid = |inside: &str| one("CYX_CON_VALUE_INVALID", &format!("{place}{inside}"));
    assert_eq!(
        calculated("rank", r#"{"value":"1","not_computed":"overflow"}"#),
        invalid("/not_computed")
    );
    assert_eq!(calculated("rank", r#"{"value":"1e3"}"#), invalid("/value"));
    assert_eq!(
        calculated("sum", r#"{"value":"1"}"#),
        one("CYX_CON_VALUE_INVALID", "/calculated/0/kind")
    );
}

#[test]
fn con_10_12_test_case_28_a_pair_names_the_rows_of_its_status() {
    let paired = |pair: &str| {
        let then = format!(
            r#","then":{{"status":"paired","rows":[],{RECEIPTS},"publication":"m1",
            "pairs":[{pair}]}}"#
        );
        ready(TEXT, &then)
    };
    assert_eq!(paired(r#"{"status":"both","now":0,"then":9999}"#), []);
    assert_eq!(paired(r#"{"status":"new","now":0}"#), []);
    assert_eq!(paired(r#"{"status":"gone","then":0}"#), []);
    let place = |inside: &str| format!("/then/pairs/0/{inside}");
    assert_eq!(
        paired(r#"{"status":"new","now":0,"then":0}"#),
        one("CYX_CON_VALUE_INVALID", &place("then"))
    );
    assert_eq!(
        paired(r#"{"status":"both","now":0}"#),
        one("CYX_CON_FIELD_MISSING", &place("then"))
    );
    for status in [
        "same_publication",
        "no_earlier_visit",
        "not_kept",
        "model_incompatible",
    ] {
        let then = format!(r#","then":{{"status":"{status}"}}"#);
        assert_eq!(ready(TEXT, &then), [], "{status}");
    }
}

#[test]
fn con_10_14_an_answer_in_json_has_at_most_200_columns() {
    let columns = |count: usize| {
        let columns = vec![TEXT; count].join(",");
        ready(&columns, "")
    };
    assert_eq!(columns(200), []);
    assert_eq!(columns(201), one("CYX_CON_LIMIT", "/columns"));
}

#[test]
fn con_10_15_test_case_29_null_is_a_value_only_in_a_cell() {
    let rows = format!(r#","columns":[{TEXT}],"rows":[[null]],{RECEIPTS}"#);
    assert_eq!(answer("ready", &rows), []);
    let label = TEXT.replace(r#""label":"Region""#, r#""label":null"#);
    let invalid = one("CYX_CON_VALUE_INVALID", "/columns/0/label");
    assert_eq!(ready(&label, ""), invalid);
}

#[test]
fn con_10_15_test_case_27_a_fallback_over_a_limit_says_how_many_and_the_limit() {
    let fallback = |rest: &str| {
        let fallback = format!(r#","fallback":{{"type":"table",{rest}}}"#);
        ready(TEXT, &fallback)
    };
    assert_eq!(
        fallback(r#""reason":"over_limit","count":300,"limit":12"#),
        []
    );
    assert_eq!(fallback(r#""reason":"too_many_rows_to_calculate""#), []);
    assert_eq!(
        fallback(r#""reason":"over_limit","limit":12"#),
        one("CYX_CON_FIELD_MISSING", "/fallback/count")
    );
}
