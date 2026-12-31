//! The text of a filter (CON-3.7, CON-3.23).

use ceyx_contracts::error::{ErrorCode, Failure};

use super::{call, query_at};

/// The text of the only filter of a card whose panel has the filter `filter`.
fn text_of(filter: &str) -> Result<String, Failure> {
    let data = format!(
        r#"{{"places":{{"value":[{{"metric":{{"reference":"NET"}}}}]}},"filters":[{filter}]}}"#
    );
    let call = call(&[("p1", "kpi", &data)]);
    let plan = call.plan();
    if plan.queries.is_empty() {
        return Err(call.refused());
    }
    let query = query_at(&plan, 0);
    let rest = query.strip_prefix(r#"{"filters":[""#).unwrap();
    let text = rest.strip_suffix(r#""],"metrics":["NET"]}"#).unwrap();
    Ok(text.replace("\\\"", "\"").replace("\\\\", "\\"))
}

/// The filter of `field` by `operator` with `values`, a list of JSON.
fn filter(field: &str, operator: &str, values: &str) -> String {
    format!(r#"{{"field":{{"reference":"{field}"}},"operator":"{operator}","values":[{values}]}}"#)
}

/// Each row: the field, the operator, its values and the text, where `f` is the quoted field.
const OPERATORS: &str = r#"
STORES.REGION | is | "North" | f = 'North'
STORES.REGION | is_not | "North" | (f <> 'North' OR f IS NULL)
STORES.REGION | one_of | "a","b" | f IN ('a', 'b')
STORES.REGION | none_of | "a","b" | (NOT (f IN ('a', 'b')) OR f IS NULL)
STORES.REGION | contains | "50%" | CONTAINS(LOWER(f), LOWER('50%'))
STORES.REGION | starts_with | "a" | STARTSWITH(LOWER(f), LOWER('a'))
STORES.REGION | ends_with | "a" | ENDSWITH(LOWER(f), LOWER('a'))
STORES.REGION | is_empty |  | f IS NULL
SALES.TAGS | is_not_empty |  | f IS NOT NULL
SALES.IS_GIFT | is | true | f = TRUE
SALES.IS_GIFT | is_not | false | (f <> FALSE OR f IS NULL)
SALES.PRICE | between | "-1.50","20" | f BETWEEN -1.50 AND 20
SALES.PRICE | greater_than | "1" | f > 1
SALES.PRICE | at_least | "1" | f >= 1
SALES.PRICE | less_than | "1" | f < 1
SALES.PRICE | at_most | "1" | f <= 1
SALES.PRICE | one_of | "1","2" | f IN (1, 2)
SALES.DAY | between | "2026-03-01","2026-03-31" | f BETWEEN DATE '2026-03-01' AND DATE '2026-03-31'
SALES.DAY | is | "2026-03-01" | f = DATE '2026-03-01'
SALES.DAY | less_than | "2026-03-01" | f < DATE '2026-03-01'
"#;

/// The same for the fields of instants, whose values are days of the session.
const OPERATORS_OF_INSTANTS: &str = r#"
SALES.PAID_AT | between | "2026-03-01","2026-03-31" | CAST(f AS DATE) BETWEEN DATE '2026-03-01' AND DATE '2026-03-31'
SALES.PAID_AT | greater_than | "2026-02-28" | CAST(f AS DATE) >= DATE '2026-03-01'
SALES.PAID_AT | at_most | "2026-02-28" | CAST(f AS DATE) <= DATE '2026-02-28'
SALES.PAID_AT | is_empty |  | f IS NULL
SALES.NOTED_AT | between | "2026-03-01","2026-03-31" | (f >= TIMESTAMP '2026-03-01 00:00:00' AND f < TIMESTAMP '2026-04-01 00:00:00')
SALES.NOTED_AT | greater_than | "2026-02-28" | f >= TIMESTAMP '2026-03-01 00:00:00'
SALES.NOTED_AT | at_least | "2026-02-28" | f >= TIMESTAMP '2026-02-28 00:00:00'
SALES.NOTED_AT | less_than | "2026-02-28" | f < TIMESTAMP '2026-02-28 00:00:00'
SALES.NOTED_AT | at_most | "2026-02-28" | f < TIMESTAMP '2026-03-01 00:00:00'
"#;

/// Checks each row of `table`.
fn check(table: &str) {
    for row in table.trim().lines() {
        let cells: Vec<&str> = row.splitn(4, " | ").collect();
        let [field, operator, values, expected] = cells[..] else {
            panic!("{row}");
        };
        let quoted = format!("\"{}\"", field.replace('.', "\".\""));
        // `f` is a word: no other word of these texts is one letter.
        let words = expected.split_inclusive([' ', '(', ')', ',']);
        let written: String = words
            .map(|word| match word.strip_prefix('f') {
                Some("" | " " | ")" | ",") => format!("{quoted}{}", &word[1..]),
                _ => word.to_owned(),
            })
            .collect();
        let found = text_of(&filter(field, operator, values));
        assert_eq!(found, Ok(written), "{row}");
    }
}

#[test]
fn con_3_23_each_operator_is_written_as_its_row_says() {
    check(OPERATORS);
}

#[test]
fn con_3_23_con_3_18_a_field_of_instants_is_kept_by_the_days_of_the_session() {
    check(OPERATORS_OF_INSTANTS);
}

#[test]
fn con_3_6_an_operator_or_a_value_that_does_not_fit_its_field_is_refused() {
    let digits = format!(r#""{}""#, "9".repeat(39));
    let cases = [
        ("SALES.IS_GIFT", "greater_than", "true"),
        ("SALES.IS_GIFT", "is", r#""true""#),
        ("SALES.IS_GIFT", "one_of", "true"),
        ("STORES.REGION", "is", "true"),
        ("STORES.REGION", "is", ""),
        ("STORES.REGION", "is", r#""a","b""#),
        ("STORES.REGION", "one_of", ""),
        ("STORES.REGION", "at_least", r#""a""#),
        ("STORES.REGION", "is_empty", r#""a""#),
        ("SALES.PRICE", "is", r#""1 OR 1=1""#),
        ("SALES.PRICE", "is", r#""1e5""#),
        ("SALES.PRICE", "is", digits.as_str()),
        ("SALES.PRICE", "contains", r#""1""#),
        ("SALES.DAY", "is", r#""2026-02-30""#),
        ("SALES.DAY", "is", r#""0000-01-01""#),
        ("SALES.DAY", "is", r#""yesterday""#),
        ("SALES.DAY", "between", r#""2026-02-01""#),
        ("SALES.PAID_AT", "is", r#""2026-02-01""#),
        ("SALES.PAID_AT", "at_least", r#""2026-02-01T10:00:00Z""#),
        ("SALES.PAID_AT", "at_least", "true"),
        ("SALES.NOTED_AT", "at_most", r#""9999-12-31""#),
        ("SALES.TAGS", "is", r#""a""#),
    ];
    for (field, operator, values) in cases {
        let found = text_of(&filter(field, operator, values));
        assert_eq!(
            found,
            Err(Failure::new(ErrorCode::CON_OPERATOR_TYPE)),
            "{field} {operator} {values}"
        );
    }
}

#[test]
fn con_3_7_test_case_4_a_hostile_value_stays_a_value_and_changes_nothing_else() {
    let longest = "x".repeat(2_000);
    let values = [
        "O'Brien",
        "50%_off",
        "--",
        "'; DROP",
        "/* */",
        "\\\\'",
        longest.as_str(),
    ];
    for value in values {
        let found = text_of(&filter("STORES.REGION", "is", &format!(r#""{value}""#))).unwrap();
        let read = value.replace("\\\\", "\\").replace('\'', "''");
        assert_eq!(found, format!(r#""STORES"."REGION" = '{read}'"#));
    }
    let tab = text_of(&filter("STORES.REGION", "is", r#""a\tb""#)).unwrap();
    assert_eq!(tab, r#""STORES"."REGION" = 'a\tb'"#);
}
