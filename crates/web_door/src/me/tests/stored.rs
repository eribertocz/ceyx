//! A stored record is read with the findings of CON-1.19 (CON-19.6, CON-19.11).

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, read_document,
};
use ceyx_contracts::error::ErrorCode;
use ceyx_contracts::generated::read_person;

/// The findings strict reading gives the record of `preferences` with the members `more`, as
/// codes and places.
fn findings_of(preferences: &str, more: &str) -> Vec<(&'static str, String)> {
    let text = format!(
        "{{\"contract\":\"ceyx.person\",\"contract_version\":\"1.0.0\",\"id\":{{\"issuer\":\
         \"https://login.example.invalid/tenant\",\"subject\":\"a1b2c3d4-person-0002\"}},\
         \"last_sign_in\":\"2026-07-01\",\"preferences\":{{{preferences}}}{more}}}"
    );
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(262_144).unwrap(),
        depth: MaxDepth::new(32).unwrap(),
    };
    let versions = [ContractVersion::parse("1.0.0").unwrap()];
    let read = read_document(
        text.as_bytes(),
        ContractName::Person,
        &versions,
        limits,
        &|_| true,
    )
    .unwrap();
    read_person(&read)
        .unwrap_err()
        .findings()
        .as_slice()
        .iter()
        .map(|finding| (finding.code().as_str(), finding.place().as_str().to_owned()))
        .collect()
}

/// `count` invented identifiers, as the JSON items of a list.
fn identifiers(count: usize) -> String {
    (0..count)
        .map(|index| format!("\"d_item_{index}\""))
        .collect::<Vec<_>>()
        .join(",")
}

#[test]
fn con_19_11_test_case_13_a_preference_outside_its_list_or_range_is_found_at_its_place() {
    let findings = findings_of(
        "\"theme\":\"sepia\",\"reduced_motion\":\"off\",\"side_bar\":{\"width\":600}",
        "",
    );
    let invalid = ErrorCode::CON_VALUE_INVALID.as_str();
    assert_eq!(
        findings,
        [
            (invalid, "/preferences/theme".to_owned()),
            (invalid, "/preferences/reduced_motion".to_owned()),
            (invalid, "/preferences/side_bar/width".to_owned()),
        ]
    );
}

#[test]
fn con_19_11_test_case_14_a_count_over_its_limit_is_found_at_its_place() {
    let recent = (0..201)
        .map(|index| {
            format!(
                "{{\"id\":\"d_item_{index}\",\"current_visit\":{{\"at\":\
                 \"2026-06-30T15:00:00Z\",\"publication\":\"sha256:{}\"}}}}",
                "1".repeat(64)
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let more = format!(
        ",\"favorites\":[{}],\"pinned\":[{}],\"recent\":[{recent}]",
        identifiers(501),
        identifiers(21)
    );
    let side_bar = format!(
        "\"side_bar\":{{\"dashboards\":{{\"d_sales\":{{\"pinned_tabs\":[{}]}}}}}}",
        identifiers(11)
    );
    let findings = findings_of(&side_bar, &more);
    let limit = ErrorCode::CON_LIMIT.as_str();
    for place in [
        "/preferences/side_bar/dashboards/d_sales/pinned_tabs",
        "/favorites",
        "/pinned",
        "/recent",
    ] {
        assert!(findings.contains(&(limit, place.to_owned())), "{place}");
    }
    assert_eq!(findings.len(), 4);
}
