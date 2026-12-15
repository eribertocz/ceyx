//! Strict reading: size, parsing, depth, values, envelope and the order of findings.

use super::{
    codes_and_places, every_text_is_nfc, limits, only_finding, read, read_limited, rejection,
    version, with_envelope,
};
use crate::document::{
    AcceptedValue, ContractName, JsonPointer, LimitName, MaxDepth, MaxDocumentBytes, Node,
    read_document,
};

#[test]
fn con_1_13_a_document_over_the_size_limit_is_refused_before_it_is_read() {
    let bytes = br#"{"a":true} "#;
    assert_eq!(bytes.len(), 11);
    let findings = rejection(read_limited(bytes, limits(10, 100)));
    let finding = &findings.as_slice()[0];
    assert_eq!(findings.as_slice().len(), 1);
    assert_eq!(finding.code().as_str(), "CYX_CON_LIMIT");
    assert_eq!(finding.place().as_str(), "");
    assert_eq!(finding.accepted(), [AcceptedValue::Integer(10)]);
    let breach = finding.limit().unwrap();
    assert_eq!(breach.name(), &LimitName::DocumentBytes);
    assert_eq!(breach.name().as_str(), "document_bytes");
    assert_eq!(breach.value(), 10);
    let at_the_limit = rejection(read_limited(bytes, limits(11, 100)));
    assert!(
        at_the_limit
            .as_slice()
            .iter()
            .all(|finding| finding.code().as_str() != "CYX_CON_LIMIT")
    );
}

#[test]
fn con_1_13_size_is_checked_before_json() {
    let bytes = b"this is not json !!!";
    assert_eq!(bytes.len(), 20);
    let (code, place, _) = only_finding(read_limited(bytes, limits(10, 100)));
    assert_eq!((code, place.as_str()), ("CYX_CON_LIMIT", ""));
}

#[test]
fn con_1_13_the_limits_refuse_values_outside_their_range() {
    assert!(MaxDocumentBytes::new(0).is_none());
    assert!(MaxDocumentBytes::new(1).is_some());
    assert!(MaxDepth::new(0).is_none());
    assert!(MaxDepth::new(1).is_some());
    assert!(MaxDepth::new(100).is_some());
    assert!(MaxDepth::new(101).is_none());
}

#[test]
fn con_1_2_a_body_that_is_not_json_gives_one_finding() {
    let bodies: [&[u8]; 4] = [br#"{"a":1,"a":2}"#, br#"{"a":1} x"#, &[0xff], b""];
    for body in bodies {
        let (code, place, accepted) = only_finding(read(body));
        assert_eq!((code, place.as_str()), ("CYX_CON_NOT_JSON", ""), "{body:?}");
        assert!(accepted.is_empty());
    }
}

#[test]
fn con_1_12_a_repeated_property_name_is_not_json_at_any_depth() {
    let body = with_envelope(r#""a":{"b":1,"c":{"d":true,"d":true}}"#);
    let (code, place, _) = only_finding(read(body.as_bytes()));
    assert_eq!((code, place.as_str()), ("CYX_CON_NOT_JSON", ""));
}

#[test]
fn con_1_13_the_first_list_over_the_depth_is_refused() {
    let body = with_envelope(r#""a":[[1]]"#);
    let findings = rejection(read_limited(body.as_bytes(), limits(1_048_576, 2)));
    let finding = &findings.as_slice()[0];
    assert_eq!(findings.as_slice().len(), 1);
    assert_eq!(finding.code().as_str(), "CYX_CON_LIMIT");
    assert_eq!(finding.place().as_str(), "/a/0");
    assert_eq!(finding.accepted(), [AcceptedValue::Integer(2)]);
    let breach = finding.limit().unwrap();
    assert_eq!((breach.name(), breach.value()), (&LimitName::Depth, 2));
    assert_eq!(breach.name().as_str(), "depth");
    assert!(read_limited(body.as_bytes(), limits(1_048_576, 3)).is_ok());
}

#[test]
fn con_1_13_a_very_deep_document_stops_at_the_depth_without_overflow() {
    let body = format!(
        r#"{{"contract":"ceyx.error","contract_version":"1.0.0","a":[[{}"#,
        "[".repeat(10_000)
    );
    let (code, place, _) = only_finding(read_limited(body.as_bytes(), limits(1_048_576, 2)));
    assert_eq!((code, place.as_str()), ("CYX_CON_LIMIT", "/a/0"));
}

#[test]
fn con_1_2_a_root_that_is_not_an_object_is_refused() {
    let (code, place, _) = only_finding(read(b"[1]"));
    assert_eq!((code, place.as_str()), ("CYX_CON_VALUE_INVALID", ""));
}

#[test]
fn con_1_9_numbers_that_are_not_safe_integers_are_refused_in_order() {
    let body =
        with_envelope(r#""x":12.0,"y":1e3,"z":9007199254740992,"w":-9007199254740991,"v":-0"#);
    let findings = rejection(read(body.as_bytes()));
    let expected = ["/x", "/y", "/z", "/v"]
        .map(|place| ("CYX_CON_NUMBER_INVALID", place.to_owned()))
        .to_vec();
    assert_eq!(codes_and_places(&findings), expected);
}

#[test]
fn con_1_9_the_bounds_of_the_safe_range_are_accepted() {
    let body = with_envelope(r#""max":9007199254740991,"min":-9007199254740991,"zero":0"#);
    assert!(read(body.as_bytes()).is_ok());
}

#[test]
fn con_1_12_null_is_refused_at_its_place() {
    let body = with_envelope(r#""n":null"#);
    let (code, place, _) = only_finding(read(body.as_bytes()));
    assert_eq!((code, place.as_str()), ("CYX_CON_VALUE_INVALID", "/n"));
}

#[test]
fn con_1_12_a_text_that_is_not_nfc_is_refused_and_not_changed() {
    let body = with_envelope("\"name\":\"e\u{301}\"");
    let refuses_decomposed = |text: &str| !text.contains('\u{301}');
    let result = read_document(
        body.as_bytes(),
        ContractName::Error,
        &[version("1.0.0")],
        limits(1_048_576, 100),
        &refuses_decomposed,
    );
    let (code, place, _) = only_finding(result);
    assert_eq!(
        (code, place.as_str()),
        ("CYX_CON_TEXT_NOT_NORMALIZED", "/name")
    );
}

#[test]
fn con_1_21_a_contract_that_is_not_the_expected_one_is_unknown() {
    let bodies = [
        r#"{"contract":"ceyx.dashboard","contract_version":"1.0.0"}"#,
        r#"{"contract_version":"1.0.0"}"#,
        r#"{"contract":5,"contract_version":"1.0.0"}"#,
    ];
    for body in bodies {
        let (code, place, accepted) = only_finding(read(body.as_bytes()));
        assert_eq!(
            (code, place.as_str()),
            ("CYX_CON_UNKNOWN_CONTRACT", "/contract")
        );
        assert_eq!(accepted, [AcceptedValue::Text("ceyx.error".to_owned())]);
    }
}

#[test]
fn con_1_2_an_unsupported_version_names_the_supported_ones() {
    let bodies = [
        r#"{"contract":"ceyx.error","contract_version":"9.0.0"}"#,
        r#"{"contract":"ceyx.error"}"#,
    ];
    for body in bodies {
        let result = read_document(
            body.as_bytes(),
            ContractName::Error,
            &[version("1.0.0"), version("1.1.0")],
            limits(1_048_576, 100),
            &every_text_is_nfc,
        );
        let (code, place, accepted) = only_finding(result);
        assert_eq!(
            (code, place.as_str()),
            ("CYX_CON_VERSION_UNSUPPORTED", "/contract_version")
        );
        assert_eq!(
            accepted,
            [
                AcceptedValue::Text("1.0.0".to_owned()),
                AcceptedValue::Text("1.1.0".to_owned())
            ]
        );
    }
}

#[test]
fn con_1_2_a_null_contract_gives_no_envelope_finding() {
    let body = r#"{"contract":null,"contract_version":"1.0.0"}"#;
    let (code, place, _) = only_finding(read(body.as_bytes()));
    assert_eq!(
        (code, place.as_str()),
        ("CYX_CON_VALUE_INVALID", "/contract")
    );
}

#[test]
fn con_1_2_each_envelope_field_is_skipped_only_where_it_has_a_finding() {
    let findings = rejection(read(br#"{"contract":null}"#));
    let expected = [
        ("CYX_CON_VALUE_INVALID", "/contract"),
        ("CYX_CON_VERSION_UNSUPPORTED", "/contract_version"),
    ]
    .map(|(code, place)| (code, place.to_owned()))
    .to_vec();
    assert_eq!(codes_and_places(&findings), expected);
}

#[test]
fn con_1_19_findings_are_ordered_by_position_then_code() {
    let findings = rejection(read(br#"{"b":null,"a":1.5}"#));
    let expected = [
        ("CYX_CON_VALUE_INVALID", "/b"),
        ("CYX_CON_NUMBER_INVALID", "/a"),
        ("CYX_CON_UNKNOWN_CONTRACT", "/contract"),
        ("CYX_CON_VERSION_UNSUPPORTED", "/contract_version"),
    ]
    .map(|(code, place)| (code, place.to_owned()))
    .to_vec();
    assert_eq!(codes_and_places(&findings), expected);
}

#[test]
fn con_1_19_at_most_100_findings_are_kept_and_the_rest_counted() {
    let nulls = vec!["null"; 150].join(",");
    let body = with_envelope(&format!(r#""l":[{nulls}]"#));
    let findings = rejection(read(body.as_bytes()));
    let places: Vec<String> = (0..100).map(|index| format!("/l/{index}")).collect();
    let found: Vec<String> = codes_and_places(&findings)
        .into_iter()
        .map(|(_, place)| place)
        .collect();
    assert_eq!(found, places);
    assert_eq!(findings.omitted(), 50);
}

#[test]
fn con_1_19_an_absent_place_comes_after_its_ancestor_and_before_what_follows() {
    let body = with_envelope(r#""a":{"b":[1,2]},"c":true"#);
    let document = read(body.as_bytes()).unwrap();
    let place = |names: &[&str]| {
        names.iter().fold(JsonPointer::root(), |pointer, name| {
            match name.parse::<usize>() {
                Ok(index) => pointer.index(index),
                Err(_) => pointer.property(name),
            }
        })
    };
    let last_inside_a = document.position_of(&place(&["a", "b", "1"]));
    let absent_in_a = document.position_of(&place(&["a", "x"]));
    let past_the_end = document.position_of(&place(&["a", "b", "5"]));
    let following = document.position_of(&place(&["c"]));
    assert!(last_inside_a < absent_in_a);
    assert!(past_the_end > last_inside_a);
    assert!(absent_in_a < following);
    assert!(document.position_of(&JsonPointer::root()) < last_inside_a);
    assert!(document.position_of(&place(&["c", "deeper"])) > following);
}

#[test]
fn con_1_19_an_index_on_an_object_and_a_name_on_a_list_are_read_as_rfc_6901_reads_them() {
    let body = with_envelope(r#""o":{"1":true},"l":[false,true]"#);
    let document = read(body.as_bytes()).unwrap();
    let object = JsonPointer::root().property("o");
    let list = JsonPointer::root().property("l");
    let position = |place: JsonPointer| document.position_of(&place);
    assert_eq!(position(object.index(1)), position(object.property("1")));
    assert_eq!(position(list.property("1")), position(list.index(1)));
    assert_eq!(position(list.property("0")), position(list.index(0)));
    let past_the_list = position(list.index(5));
    for name in ["01", "", "x", "-1", "99999999999999999999999"] {
        assert_eq!(position(list.property(name)), past_the_list, "{name:?}");
    }
}

#[test]
fn con_1_12_values_of_different_kinds_are_different() {
    let text = Node::Text("true".to_owned());
    assert_ne!(text, Node::Boolean(true));
    assert_ne!(Node::List(Vec::new()), Node::Object(Vec::new()));
}

#[test]
fn con_1_12_the_tree_keeps_the_order_of_properties_and_lists() {
    let body = with_envelope(r#""z":[3,"t",false],"a":{}"#);
    let document = read(body.as_bytes()).unwrap();
    let Node::Object(properties) = document.tree() else {
        panic!("the root is not an object");
    };
    let names: Vec<&str> = properties.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["contract", "contract_version", "z", "a"]);
    assert_eq!(document.contract(), ContractName::Error);
    assert_eq!(document.version().as_str(), "1.0.0");
}
