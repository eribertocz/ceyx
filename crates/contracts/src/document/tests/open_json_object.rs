//! The reader of a JSON object that is not a contract and whose members may hold any JSON
//! value (SGN-3.6).

use super::limits;
use crate::document::{
    AccipiterNumber, AccipiterValue, Node, SafeInteger, read_json_object, read_open_json_object,
};
use crate::error::ErrorCode;

/// The tree `read_open_json_object` gives for `bytes`, which the test knows to be accepted.
fn accepted(bytes: &[u8]) -> Node {
    read_open_json_object(bytes, limits(256, 4)).expect("accepted")
}

/// The number `value` of a value read as `null` or a number that is not a safe integer.
fn number(value: f64) -> Node {
    Node::Value(AccipiterValue::Number(
        AccipiterNumber::new(value).expect("finite"),
    ))
}

#[test]
fn sgn_3_6_null_and_a_fraction_are_accepted_and_kept_with_their_form() {
    let node = accepted(br#"{"middle_name":null,"updated_at":1700000000.5,"sub":"a"}"#);
    assert_eq!(
        node,
        Node::Object(vec![
            ("middle_name".to_owned(), Node::Value(AccipiterValue::Null)),
            ("updated_at".to_owned(), number(1_700_000_000.5)),
            ("sub".to_owned(), Node::Text("a".to_owned())),
        ])
    );
}

#[test]
fn sgn_3_6_any_json_number_is_accepted_and_a_safe_integer_stays_an_integer() {
    let node = accepted(br#"{"a":7,"b":9007199254740992,"c":-1e300,"d":2.5e-3}"#);
    let seven = Node::Integer(SafeInteger::new(7).expect("safe"));
    assert_eq!(
        node,
        Node::Object(vec![
            ("a".to_owned(), seven),
            ("b".to_owned(), number(9_007_199_254_740_992.0)),
            ("c".to_owned(), number(-1e300)),
            ("d".to_owned(), number(2.5e-3)),
        ])
    );
}

#[test]
fn sgn_3_6_an_object_or_a_list_may_hold_null_and_fractions() {
    let node = accepted(br#"{"address":{"street":null,"floor":0.5},"list":[null,1.5,"x"]}"#);
    assert_eq!(
        node,
        Node::Object(vec![
            (
                "address".to_owned(),
                Node::Object(vec![
                    ("street".to_owned(), Node::Value(AccipiterValue::Null)),
                    ("floor".to_owned(), number(0.5)),
                ])
            ),
            (
                "list".to_owned(),
                Node::List(vec![
                    Node::Value(AccipiterValue::Null),
                    number(1.5),
                    Node::Text("x".to_owned()),
                ])
            ),
        ])
    );
}

#[test]
fn sgn_3_6_a_repeated_name_is_still_refused_as_strict_reading_refuses_it() {
    for body in [
        br#"{"sub":"a","sub":"a"}"#.as_slice(),
        br#"{"a":{"b":null,"b":null}}"#.as_slice(),
    ] {
        let refused = read_open_json_object(body, limits(256, 4)).expect_err("refused");
        let strict = read_json_object(body, limits(256, 4)).expect_err("refused");
        assert_eq!(refused.findings(), strict.findings());
        let codes: Vec<ErrorCode> = refused
            .findings()
            .as_slice()
            .iter()
            .map(crate::document::Finding::code)
            .collect();
        assert_eq!(codes, [ErrorCode::CON_NOT_JSON]);
    }
}

#[test]
fn sgn_3_6_a_root_that_is_not_an_object_and_the_limits_are_refused() {
    let over_limit = format!(r#"{{"a":"{}"}}"#, "x".repeat(256));
    let bodies: [&[u8]; 5] = [
        b"[1]",
        b"null",
        b"1.5",
        br#"{"a":[[[[1]]]]}"#,
        over_limit.as_bytes(),
    ];
    for body in bodies {
        let refused = read_open_json_object(body, limits(256, 4)).expect_err("refused");
        let strict = read_json_object(body, limits(256, 4)).expect_err("refused");
        assert_eq!(
            refused.findings(),
            strict.findings(),
            "{}",
            String::from_utf8_lossy(body)
        );
    }
}

#[test]
fn sgn_3_6_the_strict_reader_still_refuses_null_and_fractions() {
    for body in [br#"{"a":null}"#.as_slice(), br#"{"a":1.5}"#.as_slice()] {
        assert!(read_json_object(body, limits(256, 4)).is_err());
    }
}
