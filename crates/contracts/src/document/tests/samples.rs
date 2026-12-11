//! The forms of the wider table of CON-1.26, through the readers generated from the test
//! schemas of `build/test_schemas/`: a tagged choice, `minItems`, `minProperties`,
//! `maxProperties`, a boolean `const`, a `$ref` to another contract, `x-ceyx-code` and a map.

use super::{codes_and_places, read};
use crate::document::{
    AcceptedValue, Finding, Findings, ReadDocument, Rejection, SafeInteger, canonical_bytes,
};
use crate::generated::samples::{
    SampleMapsDocument, SampleTaggedChoiceItem, read_sample_codes, read_sample_keywords,
    read_sample_maps, read_sample_minimums, read_sample_tagged_choice, write_sample_keywords,
    write_sample_maps, write_sample_tagged_choice,
};

/// The tree of `{<rest>}` with the envelope of `ceyx.error`, which the readers of the test
/// schemas leave to the envelope check, as at the root of a contract.
fn tree(rest: &str) -> ReadDocument {
    let body = format!(r#"{{"contract":"ceyx.error","contract_version":"1.0.0",{rest}}}"#);
    read(body.as_bytes()).unwrap()
}

/// The findings of `result`, which the test knows to be a rejection.
fn findings<T>(result: Result<T, Rejection>) -> Findings {
    match result {
        Ok(_) => panic!("the tree was accepted"),
        Err(rejection) => rejection.findings().clone(),
    }
}

/// The findings of `rest` read with the test schema `tagged_choice`.
fn choice_findings(rest: &str) -> Findings {
    let document = tree(rest);
    findings(read_sample_tagged_choice(document.tree(), &|place| {
        document.position_of(place)
    }))
}

#[test]
fn con_1_26_a_tagged_choice_gives_the_findings_of_the_form_chosen() {
    let link = choice_findings(r#""item":{"link":"a link of more than ten"}"#);
    let expected = [("CYX_CON_LIMIT", "/item/link".to_owned())];
    assert_eq!(codes_and_places(&link), expected);
    let breach = link.as_slice()[0].limit().unwrap();
    assert_eq!(breach.name().as_str(), "link_length");
    let body = choice_findings(r#""item":{"title":5}"#);
    let expected = [("CYX_CON_VALUE_INVALID", "/item/title".to_owned())];
    assert_eq!(codes_and_places(&body), expected);
    let unknown = choice_findings(r#""item":{"link":"a","title":"t"}"#);
    let expected = [("CYX_CON_UNKNOWN_FIELD", "/item/title".to_owned())];
    assert_eq!(codes_and_places(&unknown), expected);
}

#[test]
fn con_1_26_a_boolean_const_gives_its_value_as_accepted() {
    let disabled = choice_findings(r#""item":{"link":"a","enabled":false}"#);
    let finding: &Finding = &disabled.as_slice()[0];
    assert_eq!(disabled.as_slice().len(), 1);
    assert_eq!(finding.code().as_str(), "CYX_CON_VALUE_INVALID");
    assert_eq!(finding.place().as_str(), "/item/enabled");
    assert_eq!(finding.accepted(), [AcceptedValue::Boolean(true)]);
}

#[test]
fn con_1_26_another_contract_inside_checks_its_envelope_as_fields() {
    let error = r#"{"contract":"ceyx.step","contract_version":"2.0.0","code":"CYX_INTERNAL","class":"internal","source":"ceyx","message":"m","request_id":"01938f2a-5b6c-7d8e-9f01-23456789abcd"}"#;
    let found = choice_findings(&format!(r#""item":{{"title":"t","error":{error}}}"#));
    let expected = [
        ("CYX_CON_VALUE_INVALID", "/item/error/contract".to_owned()),
        (
            "CYX_CON_VALUE_INVALID",
            "/item/error/contract_version".to_owned(),
        ),
    ];
    assert_eq!(codes_and_places(&found), expected);
}

#[test]
fn con_1_18_con_1_26_a_tagged_choice_reads_each_form_and_writes_it_again() {
    let error = r#"{"contract":"ceyx.error","contract_version":"1.0.0","code":"CYX_INTERNAL","class":"internal","source":"ceyx","message":"m","request_id":"01938f2a-5b6c-7d8e-9f01-23456789abcd"}"#;
    let forms = [
        r#""item":{"link":"a","enabled":true}"#.to_owned(),
        format!(r#""item":{{"title":"t","error":{error}}}"#),
    ];
    for (index, rest) in forms.iter().enumerate() {
        let document = tree(rest);
        let read = read_sample_tagged_choice(document.tree(), &|place| document.position_of(place))
            .unwrap();
        let is_link = matches!(read.item, SampleTaggedChoiceItem::Link(_));
        assert_eq!(is_link, index == 0);
        let written = write_sample_tagged_choice(&read);
        let mut expected = document.tree().clone();
        if let crate::document::Node::Object(properties) = &mut expected {
            properties.retain(|(name, _)| name == "item");
        }
        assert_eq!(canonical_bytes(&written), canonical_bytes(&expected));
    }
}

#[test]
fn con_1_26_too_few_items_or_too_many_properties_are_invalid_values() {
    let read_minimums = |rest: &str| {
        let document = tree(rest);
        findings(read_sample_minimums(document.tree(), &|place| {
            document.position_of(place)
        }))
    };
    let empty = read_minimums(r#""list":[]"#);
    let expected = [("CYX_CON_VALUE_INVALID", "/list".to_owned())];
    assert_eq!(codes_and_places(&empty), expected);
    let pair = read_minimums(r#""pair":{"a":1,"b":2}"#);
    let expected = [("CYX_CON_VALUE_INVALID", "/pair".to_owned())];
    assert_eq!(codes_and_places(&pair), expected);
    let none = read_minimums(r#""pair":{}"#);
    let expected = [("CYX_CON_VALUE_INVALID", "/pair".to_owned())];
    assert_eq!(codes_and_places(&none), expected);
}

#[test]
fn con_1_26_a_code_of_the_schema_replaces_the_code_of_its_keywords() {
    let rest = r#""kind":"map","places":{"main":"m","side":"s"},"slots":["a","b","c"],"nested":{"kind":"map"}"#;
    let document = tree(rest);
    let found = findings(read_sample_codes(document.tree(), &|place| {
        document.position_of(place)
    }));
    let expected = [
        ("CYX_CON_TYPE_UNKNOWN", "/kind".to_owned()),
        ("CYX_CON_PLACE_UNKNOWN", "/places/side".to_owned()),
        ("CYX_CON_PLACE_UNKNOWN", "/slots".to_owned()),
        ("CYX_CON_TYPE_UNKNOWN", "/nested/kind".to_owned()),
    ];
    assert_eq!(codes_and_places(&found), expected);
    let kind = &found.as_slice()[0];
    let accepted = ["chart", "table"].map(|value| AcceptedValue::Text(value.to_owned()));
    assert_eq!(kind.accepted(), accepted);
    let slots = &found.as_slice()[2];
    assert!(slots.limit().is_none());
    assert_eq!(slots.accepted(), [AcceptedValue::Integer(2)]);
}

/// The result of `rest` read with the test schema `maps`.
fn read_maps(rest: &str) -> Result<SampleMapsDocument, Rejection> {
    let document = tree(rest);
    read_sample_maps(document.tree(), &|place| document.position_of(place))
}

/// The codes and places of the findings of `rest` read with the test schema `maps`.
fn map_findings(rest: &str) -> Vec<(&'static str, String)> {
    codes_and_places(&findings(read_maps(rest)))
}

#[test]
fn con_1_26_an_entry_that_breaks_the_schema_of_its_map_gives_its_finding() {
    let expected = [("CYX_CON_VALUE_INVALID", "/counts/beta".to_owned())];
    assert_eq!(map_findings(r#""counts":{"alpha":4,"beta":12}"#), expected);
}

#[test]
fn con_1_26_an_entry_missing_a_required_field_gives_its_finding() {
    let expected = [("CYX_CON_FIELD_MISSING", "/parts/alpha/shown".to_owned())];
    assert_eq!(map_findings(r#""parts":{"alpha":{}}"#), expected);
}

#[test]
fn con_1_26_an_entry_with_an_unknown_field_gives_its_finding() {
    let expected = [("CYX_CON_UNKNOWN_FIELD", "/parts/alpha/extra".to_owned())];
    let rest = r#""parts":{"alpha":{"shown":true,"extra":1}}"#;
    assert_eq!(map_findings(rest), expected);
}

#[test]
fn con_1_26_a_name_that_is_not_an_identifier_hides_its_entry() {
    let expected = [("CYX_CON_VALUE_INVALID", "/counts/Bad Name".to_owned())];
    assert_eq!(map_findings(r#""counts":{"Bad Name":"x"}"#), expected);
    let expected = [("CYX_CON_VALUE_INVALID", "/parts/Bad Name".to_owned())];
    assert_eq!(map_findings(r#""parts":{"Bad Name":{}}"#), expected);
}

#[test]
fn con_1_26_a_name_is_escaped_in_the_place_of_its_finding() {
    let expected = [("CYX_CON_VALUE_INVALID", "/counts/a~1b".to_owned())];
    assert_eq!(map_findings(r#""counts":{"a/b":1}"#), expected);
}

#[test]
fn con_1_18_a_map_is_written_with_its_names_in_canonical_order() {
    let read = read_maps(r#""counts":{"gamma":1,"alpha":2}"#).unwrap();
    let first = canonical_bytes(&write_sample_maps(&read));
    let text = String::from_utf8(first.clone()).unwrap();
    assert!(text.contains(r#""counts":{"alpha":2,"gamma":1}"#), "{text}");
    let inner = &text[1..text.len() - 1];
    let again = read_maps(inner).unwrap();
    assert_eq!(canonical_bytes(&write_sample_maps(&again)), first);
}

#[test]
fn con_1_26_too_many_entries_give_the_finding_of_max_properties() {
    let expected = [("CYX_CON_VALUE_INVALID", "/counts".to_owned())];
    let rest = r#""counts":{"a1":1,"a2":1,"a3":1,"a4":1}"#;
    assert_eq!(map_findings(rest), expected);
}

#[test]
fn con_1_26_a_valid_map_is_read_into_its_entries_in_order() {
    let rest = r#""counts":{},"parts":{"zeta":{"shown":false},"alpha":{"shown":true}}"#;
    let read = read_maps(rest).unwrap();
    assert_eq!(read.counts.map(|counts| counts.len()), Some(0));
    let parts = read.parts.unwrap();
    let entries: Vec<(&str, bool)> = parts
        .iter()
        .map(|(name, part)| (name.as_str(), part.shown))
        .collect();
    assert_eq!(entries, [("alpha", true), ("zeta", false)]);
}

#[test]
fn con_1_13_a_limit_inside_a_map_entry_is_named_after_the_map() {
    let found = findings(read_maps(r#""labels":{"alpha":"abcd"}"#));
    let expected = [("CYX_CON_LIMIT", "/labels/alpha".to_owned())];
    assert_eq!(codes_and_places(&found), expected);
    let finding = &found.as_slice()[0];
    assert_eq!(finding.limit().unwrap().name().as_str(), "labels_length");
    assert_eq!(finding.accepted(), [AcceptedValue::Integer(3)]);
}

#[test]
fn con_1_26_fields_named_with_keywords_are_read_as_raw_identifiers() {
    let document = tree(r#""do":"go","yield":3,"type":true"#);
    let read = read_sample_keywords(document.tree(), &|place| document.position_of(place)).unwrap();
    assert_eq!(read.r#do.as_deref(), Some("go"));
    assert_eq!(read.r#yield.map(SafeInteger::get), Some(3));
    assert_eq!(read.r#type, Some(true));
}

#[test]
fn con_1_5_con_1_26_fields_named_with_keywords_are_written_by_their_names() {
    let document = tree(r#""do":"go","yield":3,"type":true"#);
    let read = read_sample_keywords(document.tree(), &|place| document.position_of(place)).unwrap();
    let written = String::from_utf8(canonical_bytes(&write_sample_keywords(&read))).unwrap();
    assert_eq!(written, r#"{"do":"go","type":true,"yield":3}"#);
}

#[test]
fn con_1_26_a_field_named_with_a_keyword_gives_its_finding_at_its_name() {
    let document = tree(r#""do":1"#);
    let found = findings(read_sample_keywords(document.tree(), &|place| {
        document.position_of(place)
    }));
    let expected = [("CYX_CON_VALUE_INVALID", "/do".to_owned())];
    assert_eq!(codes_and_places(&found), expected);
}
