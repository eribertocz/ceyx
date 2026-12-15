//! The values of Accipiter (CON-1.27), through the reader and the writer generated from the test
//! schema `values`, whose `rows` and `member` are marked by `x-ceyx-values`.

use super::{codes_and_places, limits, version};
use crate::document::read::read_marked;
use crate::document::{
    AccipiterNumber, AccipiterValue, ContractName, DocumentLimits, Findings, ReadDocument,
    Rejection, canonical_bytes,
};
use crate::generated::samples::{SAMPLE_VALUES_MARKS, read_sample_values, write_sample_values};

/// Whether `text` is in NFC, for the tests: no combining acute accent.
fn is_nfc(text: &str) -> bool {
    !text.contains('\u{301}')
}

/// Reads `{<rest>}`, with the envelope of `ceyx.error`, within `limits`, with the places the
/// test schema `values` marks.
fn read_values_within(rest: &str, limits: DocumentLimits) -> Result<ReadDocument, Rejection> {
    let body = format!(r#"{{"contract":"ceyx.error","contract_version":"1.0.0",{rest}}}"#);
    let contract = (ContractName::Error, &[version("1.0.0")][..]);
    read_marked(
        body.as_bytes(),
        contract,
        limits,
        &is_nfc,
        Some(&SAMPLE_VALUES_MARKS),
    )
}

/// The findings of `{<rest>}` read with the test schema `values`: of strict reading without a
/// schema, or else of its schema part.
fn findings_of(rest: &str) -> Findings {
    let rejection = match read_values_within(rest, limits(1_048_576, 100)) {
        Ok(document) => {
            match read_sample_values(document.tree(), &|place| document.position_of(place)) {
                Ok(_) => panic!("the document was accepted: {rest}"),
                Err(rejection) => rejection,
            }
        }
        Err(rejection) => rejection,
    };
    rejection.findings().clone()
}

/// `{<rest>}` read with the test schema `values` and written again, in canonical form.
fn written(rest: &str) -> String {
    let document = read_values_within(rest, limits(1_048_576, 100)).unwrap();
    let read = read_sample_values(document.tree(), &|place| document.position_of(place)).unwrap();
    String::from_utf8(canonical_bytes(&write_sample_values(&read))).unwrap()
}

#[test]
fn con_1_27_null_numbers_texts_and_objects_are_read_and_written_as_values() {
    let rest = r#""rows":[[null,12.5,1e-7,"NaN",{"months":1,"days":0,"nanoseconds":"0"}]]"#;
    let expected = r#"{"rows":[[null,12.5,1e-7,"NaN",{"days":0,"months":1,"nanoseconds":"0"}]]}"#;
    assert_eq!(written(rest), expected);
}

#[test]
fn con_1_27_a_number_that_is_not_finite_is_no_value() {
    assert!(AccipiterNumber::new(f64::NAN).is_none());
    assert!(AccipiterNumber::new(f64::INFINITY).is_none());
    assert!(AccipiterNumber::new(f64::NEG_INFINITY).is_none());
}

#[test]
fn con_1_5_con_1_27_true_and_false_are_written_as_values() {
    assert_eq!(
        written(r#""rows":[[true,false]]"#),
        r#"{"rows":[[true,false]]}"#
    );
}

#[test]
fn con_1_27_a_value_is_kept_with_its_form() {
    let document =
        read_values_within(r#""member":[null,true,"a",2.5]"#, limits(1_048_576, 100)).unwrap();
    let read = read_sample_values(document.tree(), &|place| document.position_of(place)).unwrap();
    let number = AccipiterNumber::new(2.5).unwrap();
    let expected = AccipiterValue::List(vec![
        AccipiterValue::Null,
        AccipiterValue::Boolean(true),
        AccipiterValue::Text("a".to_owned()),
        AccipiterValue::Number(number),
    ]);
    assert_eq!(read.member, Some(expected));
}

#[test]
fn con_1_27_numbers_are_written_in_the_form_of_rfc_8785() {
    let cases = [
        ("1e21", "1e+21"),
        ("0.000001", "0.000001"),
        ("1E-7", "1e-7"),
        ("-0", "0"),
        ("100.0", "100"),
        ("0", "0"),
        ("1.5e-10", "1.5e-10"),
        ("-1.25e20", "-125000000000000000000"),
        ("-123456789012345680000", "-123456789012345680000"),
        ("1.7976931348623157e308", "1.7976931348623157e+308"),
        ("5e-324", "5e-324"),
        ("0.1", "0.1"),
        ("9007199254740993", "9007199254740992"),
    ];
    for (read, expected) in cases {
        let text = written(&format!(r#""member":{read}"#));
        assert_eq!(text, format!(r#"{{"member":{expected}}}"#), "{read}");
    }
}

#[test]
fn con_1_5_con_1_27_an_object_value_is_written_with_its_names_in_canonical_order() {
    let text = written(r#""member":{"b":null,"a":[1.5,true]}"#);
    assert_eq!(text, r#"{"member":{"a":[1.5,true],"b":null}}"#);
}

#[test]
fn con_1_27_null_and_numbers_outside_the_values_are_refused_as_before() {
    let expected = [("CYX_CON_VALUE_INVALID", "/count".to_owned())];
    assert_eq!(codes_and_places(&findings_of(r#""count":null"#)), expected);
    let expected = [("CYX_CON_NUMBER_INVALID", "/count".to_owned())];
    assert_eq!(codes_and_places(&findings_of(r#""count":1.5"#)), expected);
    let expected = [("CYX_CON_VALUE_INVALID", "/other".to_owned())];
    let found = findings_of(r#""rows":[[1]],"other":null"#);
    assert_eq!(codes_and_places(&found), expected);
}

#[test]
fn con_1_27_a_text_of_a_value_is_in_nfc() {
    let expected = [("CYX_CON_TEXT_NOT_NORMALIZED", "/member".to_owned())];
    let found = findings_of("\"member\":\"e\u{301}\"");
    assert_eq!(codes_and_places(&found), expected);
}

#[test]
fn con_1_27_a_value_deeper_than_the_limit_gives_the_depth_finding() {
    let Err(rejection) = read_values_within(r#""member":[[[1]]]"#, limits(1_048_576, 3)) else {
        panic!("the document was accepted");
    };
    let findings = rejection.findings();
    let expected = [("CYX_CON_LIMIT", "/member/0/0".to_owned())];
    assert_eq!(codes_and_places(findings), expected);
    assert_eq!(
        findings.as_slice()[0].limit().unwrap().name().as_str(),
        "depth"
    );
}

#[test]
fn con_1_27_only_the_panel_result_marks_values() {
    let others = ContractName::ALL
        .into_iter()
        .filter(|contract| *contract != ContractName::PanelResult);
    for contract in others {
        let places = crate::generated::marked_places_of(contract);
        assert!(places.is_none(), "{contract:?} marks values");
    }
}
