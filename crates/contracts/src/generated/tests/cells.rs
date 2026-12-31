//! The values of an answer against its columns (CON-1.27, test cases 35, 36 and 40 to 44).

use super::super::cell_form::CellForm;
use super::forms::findings;
use crate::document::{AccipiterValue, ContractName, Node, SafeInteger};

/// The code of every finding of this check.
const INVALID: &str = "CYX_CON_VALUE_INVALID";

/// The three fields of a verified receipt, for a query of the role `role`.
fn receipts(role: &str) -> String {
    format!(
        r#""receipts":[{{"role":"{role}","receipt":"a.b.c","id":"r1","from_cache":false}}],
        "confidence":"verifiable","notices":[]"#
    )
}

/// A column of the type `form`, its parameters included, whose values may be `null` when
/// `nullable`.
fn column(form: &str, nullable: bool) -> String {
    format!(
        r#"{{"name":"c","item":{{"place":"x","position":0}},{form},"nullable":{nullable},
        "label":"C"}}"#
    )
}

/// The places refused in the answer of `columns` whose fields end with `rest`, each refused with
/// [`INVALID`].
fn refused(columns: &[String], identity: &str, rest: &str) -> Vec<String> {
    let body = format!(
        r#"{{"contract":"ceyx.panel_result","contract_version":"1.0.0","ask":"a1","sequence":0,
        "timing":{{"ceyx_ms":1,"waited_ms":2}},"state":"ready",{identity},
        "columns":[{}],{rest}}}"#,
        columns.join(",")
    );
    let found = findings(ContractName::PanelResult, &body);
    assert!(found.iter().all(|(code, _)| code == INVALID), "{found:?}");
    found.into_iter().map(|(_, place)| place).collect()
}

/// The places refused in the answer of a panel with `columns` and `rows`.
fn of_rows(columns: &[String], rows: &str) -> Vec<String> {
    let rest = format!(r#""rows":{rows},{}"#, receipts("values"));
    refused(columns, r#""panel":"sales","part":"values""#, &rest)
}

/// Checks that a column of the type `form` accepts each of `accepted` and refuses each of
/// `others` at the value.
fn check(form: &str, accepted: &[&str], others: &[&str]) {
    let column = [column(form, false)];
    for value in accepted {
        assert!(
            of_rows(&column, &format!("[[{value}]]")).is_empty(),
            "{form} {value}"
        );
    }
    for value in others {
        let places = of_rows(&column, &format!("[[{value}]]"));
        assert_eq!(places, ["/rows/0/0"], "{form} {value}");
    }
}

/// The columns of the test cases 35 and 36.
fn four_columns() -> [String; 4] {
    [
        column(r#""type":"text""#, true),
        column(r#""type":"float","bits":64"#, false),
        column(r#""type":"float","bits":64"#, true),
        column(r#""type":"interval""#, false),
    ]
}

#[test]
fn con_1_27_test_case_35_each_value_of_its_column_is_kept_as_it_is_written() {
    let interval = r#"{"months":1,"days":0,"nanoseconds":"0"}"#;
    let rows = format!(r#"[[null,12.5,1e-7,{interval}],["a","NaN",null,{interval}]]"#);
    assert_eq!(of_rows(&four_columns(), &rows), [""; 0]);
}

#[test]
fn con_1_27_test_case_36_a_null_a_value_and_a_row_that_are_not_of_the_columns() {
    let interval = r#"{"months":1,"days":0,"nanoseconds":"0"}"#;
    let rows = format!(
        r#"[["a",null,1,{interval}],["a",1,"12.50",{interval}],["a",1,2],["a",1,2,{interval}]]"#
    );
    assert_eq!(
        of_rows(&four_columns(), &rows),
        ["/rows/0/1", "/rows/1/2", "/rows/2"]
    );
}

#[test]
fn con_1_27_test_case_40_the_values_of_an_integer_column() {
    check(
        r#""type":"integer","bits":64,"signed":true"#,
        &[
            "12",
            "-0",
            "9007199254740991",
            r#""9007199254740993""#,
            r#""-9007199254740993""#,
            r#""18446744073709551615""#,
        ],
        &[
            "12.5",
            r#""12""#,
            r#""0012345678901234567""#,
            r#""9007199254740991""#,
            "9007199254740992",
            r#""9007199254740993.0""#,
            "true",
        ],
    );
}

#[test]
fn con_1_27_test_case_41_the_values_of_a_decimal_column() {
    check(
        r#""type":"decimal","precision":5,"scale":2"#,
        &[r#""123.45""#, r#""-0.50""#, r#""0.00""#],
        &[
            r#""123.4""#,
            r#""1234.56""#,
            r#""0123.45""#,
            "12.5",
            r#""+1.00""#,
        ],
    );
    check(
        r#""type":"decimal","precision":2,"scale":0"#,
        &[r#""12""#, r#""0""#],
        &[r#""123""#, r#""1.0""#, r#""1.""#],
    );
    check(
        r#""type":"decimal","precision":2,"scale":2"#,
        &[r#""0.50""#],
        &[r#""1.50""#],
    );
}

#[test]
fn con_1_27_test_case_42_the_values_of_a_timestamp_column() {
    check(
        r#""type":"timestamp","precision":"ms","with_time_zone":true"#,
        &[
            r#""2026-06-30T16:00:00.123Z""#,
            r#""2028-02-29T00:00:00.000Z""#,
        ],
        &[
            r#""2026-06-30T16:00:00Z""#,
            r#""2026-02-30T16:00:00.123Z""#,
            r#""2026-06-30T16:00:00.123""#,
            r#""2026-06-30T24:00:00.123Z""#,
            "1",
        ],
    );
    for (precision, value) in [
        ("s", "2026-06-30T16:00:00"),
        ("us", "2026-06-30T16:00:00.123456"),
        ("ns", "2026-06-30T16:00:00.123456789"),
    ] {
        check(
            &format!(r#""type":"timestamp","precision":"{precision}","with_time_zone":false"#),
            &[&format!(r#""{value}""#)],
            &[&format!(r#""{value}Z""#), r#""2026-06-30""#, r#""é""#],
        );
    }
}

#[test]
fn con_1_27_test_case_43_the_elements_of_a_list_column() {
    let texts = [column(r#""type":"list","element":{"type":"text"}"#, false)];
    assert_eq!(of_rows(&texts, r#"[[["a",null]]]"#), [""; 0]);
    assert_eq!(of_rows(&texts, r#"[[["a",1]]]"#), ["/rows/0/0/1"]);
    assert_eq!(of_rows(&texts, r#"[["a"]]"#), ["/rows/0/0"]);
    let nested = r#""type":"list","element":{"type":"list","element":{"type":"date"}}"#;
    assert_eq!(
        of_rows(
            &[column(nested, false)],
            r#"[[[null,["2026-01-01","x",2]]]]"#
        ),
        ["/rows/0/0/1/1", "/rows/0/0/1/2"]
    );
}

#[test]
fn con_1_27_test_case_44_the_members_have_one_column_and_the_rows_of_then_those_of_the_answer() {
    let of_members = |columns: &[String], members: &str| {
        let rest = format!(
            r#""rows":[],"members":{members},"more":{{"remain":false}},{}"#,
            receipts("members")
        );
        refused(columns, r#""filter":"region","part":"members""#, &rest)
    };
    let text = column(r#""type":"text""#, true);
    let members = r#"[{"value":"North","label":"North"},{"value":null,"label":"None"}]"#;
    assert_eq!(of_members(std::slice::from_ref(&text), members), [""; 0]);
    assert_eq!(of_members(&[text.clone(), text], members), ["/members"]);
    let date = [column(r#""type":"date""#, false)];
    assert_eq!(
        of_members(&date, members),
        ["/members/0/value", "/members/1/value"]
    );
    let of_then = |rows: &str| {
        let paired = r#""status":"paired","publication":"m1","pairs":[]"#;
        let rest = format!(
            r#""rows":[],{0},"then":{{{paired},{0},"rows":{rows}}}"#,
            receipts("values")
        );
        refused(&four_columns(), r#""panel":"sales","part":"values""#, &rest)
    };
    assert_eq!(of_then("[[null,1,2]]"), ["/then/rows/0"]);
    let interval = r#"{"months":1,"days":0,"nanoseconds":"0"}"#;
    assert_eq!(
        of_then(&format!("[[1,1,2,{interval}]]")),
        ["/then/rows/0/0"]
    );
}

#[test]
fn con_10_19_con_1_27_the_rows_of_a_part_have_the_values_of_the_columns_of_that_part() {
    let of_parts = |rows: [&str; 2]| {
        let texts = column(r#""type":"text""#, false);
        let dates = column(r#""type":"date""#, false);
        let part = |columns: &str, rows: &str| {
            format!(r#"{{"role":"trend","receipt":0,"columns":[{columns}],"rows":{rows}}}"#)
        };
        let two = format!("{texts},{dates}");
        let parts = [part(&dates, rows[0]), part(&two, rows[1])].join(",");
        let rest = format!(
            r#""rows":[["North"]],"parts":[{parts}],{}"#,
            receipts("values")
        );
        refused(&[texts], r#""panel":"sales","part":"values""#, &rest)
    };
    let day = r#"[["2026-01-01"]]"#;
    assert_eq!(of_parts([day, r#"[["a","2026-01-01"]]"#]), [""; 0]);
    assert_eq!(
        of_parts([r#"[["North"]]"#, r#"[["a","2026-01-01"],["a"],["a",null]]"#]),
        ["/parts/0/rows/0/0", "/parts/1/rows/1", "/parts/1/rows/2/1"]
    );
}

#[test]
fn con_1_27_the_values_of_every_other_type() {
    check(
        r#""type":"boolean""#,
        &["true", "false"],
        &["1", "\"true\""],
    );
    check(
        r#""type":"float","bits":64"#,
        &["1e21", "12", r#""Infinity""#, r#""-Infinity""#],
        &[r#""inf""#, "true"],
    );
    check(
        r#""type":"binary""#,
        &[r#""""#, r#""AAE=""#, r#""+/8=""#, r#""AAAA""#, r#""AA==""#],
        &[r#""AAE""#, r#""A===""#, r#""A-E=""#, r#""AA=A""#],
    );
    check(
        r#""type":"uuid""#,
        &[r#""0193a1b2-7c3d-4e4f-8a5b-6c7d8e9f0a1b""#],
        &[
            r#""0193A1B2-7c3d-4e4f-8a5b-6c7d8e9f0a1b""#,
            r#""0193a1b27c3d4e4f8a5b6c7d8e9f0a1b""#,
            r#""0193a1b207c3d-4e4f-8a5b-6c7d8e9f0a1b""#,
        ],
    );
    check(
        r#""type":"date""#,
        &[r#""2000-02-29""#, r#""2026-04-30""#],
        &[r#""1900-02-29""#, r#""2026-04-31""#, r#""2026-4-1""#],
    );
    check(
        r#""type":"time""#,
        &[r#""23:59:59.000001""#],
        &[
            r#""24:00:00.000000""#,
            r#""23:59:59""#,
            r#""23:59:60.000000""#,
        ],
    );
}

#[test]
fn con_1_27_the_values_of_an_interval_column() {
    check(
        r#""type":"interval""#,
        &[
            r#"{"nanoseconds":"-15","days":-2,"months":0}"#,
            r#"{"months":0,"days":0,"nanoseconds":"9223372036854775807"}"#,
            r#"{"months":0,"days":0,"nanoseconds":"-9223372036854775808"}"#,
        ],
        &[
            r#"{"months":1,"days":0}"#,
            r#"{"months":1,"days":0.5,"nanoseconds":"0"}"#,
            r#"{"months":1,"days":0,"nanoseconds":0}"#,
            r#"{"months":1,"days":0,"nanoseconds":"-"}"#,
            r#"{"months":1,"days":0,"nanoseconds":""}"#,
            r#"{"months":1,"days":0,"nanoseconds":"-0"}"#,
            r#"{"months":1,"days":0,"nanoseconds":"+1"}"#,
            r#"{"months":1,"days":0,"nanoseconds":"01"}"#,
            r#"{"months":1,"days":0,"nanoseconds":"9223372036854775808"}"#,
            r#"{"months":1,"days":0,"nanoseconds":"-9223372036854775809"}"#,
            r#"{"months":1,"days":0,"nanoseconds":"0","years":0}"#,
            r#"{"months":1,"days":0,"hours":"0"}"#,
            r#"{"months":1,"days":0,"nanoseconds":null}"#,
            "[]",
        ],
    );
}

#[test]
fn con_1_27_a_column_whose_parameters_are_not_of_its_type_accepts_no_value() {
    for form in [
        r#""type":"decimal","precision":"ms","scale":2"#,
        r#""type":"timestamp","precision":3,"with_time_zone":true"#,
    ] {
        let places = of_rows(&[column(form, true)], r#"[["1.00"],[null]]"#);
        assert_eq!(places, ["/rows/0/0"], "{form}");
    }
}

#[test]
fn con_1_27_what_describes_no_type_of_accipiter_has_no_form() {
    let described = |members: &[(&str, Node)]| {
        let members = members
            .iter()
            .map(|(name, value)| ((*name).to_owned(), value.clone()));
        CellForm::of(&Node::Object(members.collect()))
    };
    let text = |text: &str| Node::Text(text.to_owned());
    let one = || Node::Integer(SafeInteger::new(1).unwrap());
    let zone = ("with_time_zone", Node::Boolean(true));
    for members in [
        vec![],
        vec![("type", one())],
        vec![("type", text("money"))],
        vec![("type", text("decimal"))],
        vec![("type", text("decimal")), ("precision", one())],
        vec![("type", text("timestamp")), zone.clone()],
        vec![("type", text("timestamp")), ("precision", text("s"))],
        vec![("type", text("timestamp")), ("precision", text("h")), zone],
        vec![("type", text("list"))],
        vec![("type", text("list")), ("element", one())],
    ] {
        assert_eq!(described(&members), None, "{members:?}");
    }
    assert_eq!(CellForm::of(&one()), None);
    let date = described(&[("type", text("date"))]).unwrap();
    assert!(!date.accepts(&AccipiterValue::Null));
}
