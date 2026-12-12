//! The form of each type of column (CON-1.27): one valid value and invalid ones of each type
//! the test cases of the contracts do not cover, the readings of #125, and the members.

use super::columns::{answer, assert_forms, at, column, each_in, findings_of, with_rows};

#[test]
fn con_1_27_a_boolean_column() {
    assert_forms(
        r#""type":"boolean""#,
        &["true", "false"],
        &["1", r#""true""#],
    );
}

#[test]
fn con_1_27_a_text_column() {
    assert_forms(r#""type":"text""#, &[r#""North""#, r#""""#], &["1", "true"]);
}

#[test]
fn con_1_27_a_binary_column_holds_base64_with_padding() {
    assert_forms(
        r#""type":"binary""#,
        &[r#""""#, r#""QQ==""#, r#""QUI=""#, r#""QUJD""#, r#""+/+/""#],
        &[r#""QQ""#, r#""Q===""#, r#""QQ=A""#, r#""QU-_""#, "1"],
    );
}

#[test]
fn con_1_27_a_binary_column_does_not_check_the_pad_bits() {
    assert_forms(r#""type":"binary""#, &[r#""QR==""#], &[]);
}

#[test]
fn con_1_27_a_uuid_column_holds_36_lowercase_canonical_characters() {
    assert_forms(
        r#""type":"uuid""#,
        &[
            r#""0193a1b2-7c3d-7e4f-8a5b-6c7d8e9f0a1b""#,
            r#""00000000-0000-0000-0000-000000000000""#,
        ],
        &[
            r#""0193A1B2-7C3D-7E4F-8A5B-6C7D8E9F0A1B""#,
            r#""0193a1b27c3d7e4f8a5b6c7d8e9f0a1b""#,
            r#""0193a1b2-7c3d-7e4f-8a5b-6c7d8e9f0a1""#,
            r#""0193a1b2-7c3d-7e4f-8a5b_6c7d8e9f0a1b""#,
        ],
    );
}

#[test]
fn con_1_27_a_date_column_holds_a_real_day() {
    assert_forms(
        r#""type":"date""#,
        &[r#""2026-06-30""#, r#""2024-02-29""#, r#""2000-02-29""#],
        &[
            r#""2026-02-29""#,
            r#""1900-02-29""#,
            r#""2026-04-31""#,
            r#""2026-6-30""#,
            r#""2026-06-30T00:00:00Z""#,
        ],
    );
}

#[test]
fn con_1_27_a_time_column_holds_six_digits_of_fraction() {
    assert_forms(
        r#""type":"time""#,
        &[r#""16:00:00.000000""#, r#""23:59:59.999999""#],
        &[
            r#""16:00:00""#,
            r#""16:00:00.000""#,
            r#""24:00:00.000000""#,
            r#""16:60:00.000000""#,
            r#""16:00:60.000000""#,
        ],
    );
}

#[test]
fn con_1_27_a_timestamp_column_without_time_zone_has_no_z() {
    assert_forms(
        r#""type":"timestamp","precision":"s","with_time_zone":false"#,
        &[r#""2026-06-30T16:00:00""#],
        &[r#""2026-06-30T16:00:00Z""#, r#""2026-06-30T16:00:00.000""#],
    );
    assert_forms(
        r#""type":"timestamp","precision":"ns","with_time_zone":false"#,
        &[r#""2026-06-30T16:00:00.123456789""#],
        &[r#""2026-06-30T16:00:00.123456""#],
    );
}

#[test]
fn con_1_27_a_float_column_holds_any_number_or_the_three_strings() {
    assert_forms(
        r#""type":"float","bits":64"#,
        &[
            "0",
            "-1.5e300",
            r#""NaN""#,
            r#""Infinity""#,
            r#""-Infinity""#,
        ],
        &[r#""nan""#, r#""1.5""#, "true"],
    );
}

#[test]
fn con_1_27_an_interval_column_holds_exactly_its_three_fields() {
    assert_forms(
        r#""type":"interval""#,
        &[r#"{"months":-1,"days":2,"nanoseconds":"1500"}"#],
        &[
            r#"{"months":1,"days":0}"#,
            r#"{"months":1,"days":0,"nanoseconds":"0","weeks":0}"#,
            r#"{"months":1.5,"days":0,"nanoseconds":"0"}"#,
            r#"{"months":1,"days":0,"nanoseconds":0}"#,
            r#"{"months":1,"days":0,"nanoseconds":"1.5"}"#,
            r#""P1M""#,
        ],
    );
}

#[test]
fn con_1_27_an_integer_column_bounds_numbers_and_strings_at_2_53_minus_1() {
    assert_forms(
        r#""type":"integer","bits":8,"signed":false"#,
        &["9007199254740991", "-9007199254740991", "1e2", "300"],
        &[
            "9007199254740992",
            r#""9007199254740991""#,
            r#""-0""#,
            r#""+9007199254740993""#,
        ],
    );
}

#[test]
fn con_1_27_a_decimal_column_counts_no_lone_zero_before_the_point() {
    assert_forms(
        r#""type":"decimal","precision":2,"scale":2"#,
        &[r#""0.50""#, r#""-0.99""#],
        &[r#""1.50""#, r#""-0.00""#],
    );
    assert_forms(
        r#""type":"decimal","precision":3,"scale":0"#,
        &[r#""123""#, r#""0""#, r#""-5""#],
        &[r#""123.""#, r#""1.0""#, r#""1234""#, r#""-0""#, r#""1e2""#],
    );
}

#[test]
fn con_1_27_a_list_checks_each_element_in_the_form_of_element() {
    let form = r#""type":"list","element":{"type":"list","element":{"type":"boolean"}}"#;
    let found = each_in(form, &["[[true,null],null]", "[[true,1]]", r#""a""#]);
    assert_eq!(
        found,
        vec![Vec::new(), at("/rows/0/0/0/1"), at("/rows/0/0")]
    );
}

#[test]
fn con_1_27_each_member_value_is_of_the_only_column() {
    let rest = r#""rows":[],"members":[{"value":"North","label":"North"},{"value":1,"label":"One"},{"value":null,"label":"None"}]"#;
    let nullable = answer("members", &[column(r#""type":"text""#, true)], rest);
    assert_eq!(findings_of(&nullable), at("/members/1/value"));
    let not_nullable = answer("members", &[column(r#""type":"text""#, false)], rest);
    let mut expected = at("/members/1/value");
    expected.extend(at("/members/2/value"));
    assert_eq!(findings_of(&not_nullable), expected);
}

#[test]
fn con_1_27_members_without_columns_are_invalid_at_members() {
    let text = answer(
        "members",
        &[],
        r#""members":[{"value":"North","label":"North"}]"#,
    )
    .replace(
        r#""state":"ready","columns":[],"#,
        r#""state":"no_results","#,
    );
    assert_eq!(findings_of(&text), at("/members"));
}

#[test]
fn con_10_15_rows_of_the_right_length_are_checked_cell_by_cell() {
    let columns = [
        column(r#""type":"boolean""#, false),
        column(r#""type":"text""#, false),
    ];
    let found = findings_of(&with_rows(&columns, r#"[[true,"a"],["a",true],[true]]"#));
    let mut expected = at("/rows/1/0");
    expected.extend(at("/rows/1/1"));
    expected.extend(at("/rows/2"));
    assert_eq!(found, expected);
}
