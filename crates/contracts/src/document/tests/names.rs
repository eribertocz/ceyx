//! Contract names, versions, pointers, identifiers and the building of findings.

use super::{codes_and_places, read, with_envelope};
use crate::document::{
    ContractName, ContractVersion, Finding, Findings, Identifier, JsonPointer, Rejection,
    SafeInteger, check_identifiers,
};
use crate::error::ErrorCode;

#[test]
fn con_1_21_con_67_10_the_closed_list_has_the_55_contracts_of_the_table() {
    let expected = [
        (0, "ceyx.dashboard"),
        (13, "ceyx.event"),
        (14, "ceyx.installation"),
        (15, "ceyx.sign_out"),
        (18, "ceyx.folder"),
        (19, "ceyx.library_request"),
        (20, "ceyx.access_preview"),
        (21, "ceyx.page"),
        (22, "ceyx.public_link"),
        (23, "ceyx.person"),
        (24, "ceyx.sessions"),
        (25, "ceyx.person_change"),
        (26, "ceyx.admin_person"),
        (27, "ceyx.admin_personal_folder"),
        (28, "ceyx.health"),
        (29, "ceyx.activity_verification"),
        (30, "ceyx.step"),
        (31, "ceyx.feed_records"),
        (32, "ceyx.server_registration"),
        (33, "ceyx.activity_group"),
        (34, "ceyx.resources"),
        (35, "ceyx.layout"),
        (36, "ceyx.entry_state"),
        (37, "ceyx.folder_tree"),
        (38, "ceyx.folder_tree_part"),
        (39, "ceyx.grants"),
        (40, "ceyx.name_claim"),
        (41, "ceyx.work_step"),
        (42, "ceyx.snapshot"),
        (43, "ceyx.snapshot_part"),
        (44, "ceyx.condemned"),
        (45, "ceyx.activity_joined"),
        (46, "ceyx.activity_day"),
        (47, "ceyx.bundles"),
        (48, "ceyx.bundle_files"),
        (49, "ceyx.end"),
        (50, "ceyx.ui_manifest"),
        (54, "ceyx.reference"),
    ];
    assert_eq!(ContractName::ALL.len(), 55);
    for (position, name) in expected {
        assert_eq!(ContractName::ALL[position].as_str(), name, "{position}");
    }
    for name in ContractName::ALL {
        assert_eq!(ContractName::from_name(name.as_str()), Some(name));
    }
    assert_eq!(ContractName::from_name("Ceyx.error"), None);
    assert_eq!(ContractName::from_name(" ceyx.error"), None);
    assert_eq!(ContractName::Error.as_str(), "ceyx.error");
}

#[test]
fn con_1_2_a_version_is_three_parts_without_leading_zeros() {
    let parsed: Vec<bool> = ["1.0.0", "01.0.0", "1.0", "1.0.0-rc1", "4294967296.0.0"]
        .iter()
        .map(|text| ContractVersion::parse(text).is_some())
        .collect();
    assert_eq!(parsed, [true, false, false, false, false]);
    assert_eq!(
        ContractVersion::parse("10.20.4294967295").map(|version| version.as_str().to_owned()),
        Some("10.20.4294967295".to_owned())
    );
    assert!(ContractVersion::parse("1.+2.3").is_none());
    assert!(ContractVersion::parse("1..3").is_none());
}

#[test]
fn con_1_19_a_pointer_escapes_its_property_names() {
    let root = JsonPointer::root();
    assert_eq!(root.as_str(), "");
    assert_eq!(root.property("a/b").as_str(), "/a~1b");
    assert_eq!(root.property("m~n").as_str(), "/m~0n");
    assert_eq!(root.property("~1").as_str(), "/~01");
    assert_eq!(root.property("").as_str(), "/");
    assert_eq!(root.index(0).as_str(), "/0");
    assert_eq!(
        root.property("tabs").index(0).property("foo").as_str(),
        "/tabs/0/foo"
    );
}

#[test]
fn con_1_6_an_identifier_has_the_form_of_the_rule() {
    let longest = format!("a{}", "b".repeat(63));
    let too_long = format!("a{}", "b".repeat(64));
    for valid in ["p1", "ab", "a_9", longest.as_str()] {
        assert_eq!(
            Identifier::parse(valid).map(|id| id.as_str().to_owned()),
            Some(valid.to_owned())
        );
    }
    for invalid in ["a", "P1", "1a", "_a", "p 1", "pé", "", too_long.as_str()] {
        assert!(Identifier::parse(invalid).is_none(), "{invalid}");
    }
}

#[test]
fn con_1_6_invalid_and_repeated_identifiers_are_found_in_order() {
    let body = with_envelope(r#""i":["p1","P 1","p1","a","p1"]"#);
    let document = read(body.as_bytes()).unwrap();
    let texts = ["p1", "P 1", "p1", "a", "p1"];
    let items: Vec<(JsonPointer, &str)> = texts
        .iter()
        .enumerate()
        .map(|(index, text)| (JsonPointer::root().property("i").index(index), *text))
        .collect();
    let findings = check_identifiers(&document, &items);
    let found: Vec<(&str, &str)> = findings
        .iter()
        .map(|finding| (finding.code().as_str(), finding.place().as_str()))
        .collect();
    assert_eq!(
        found,
        [
            ("CYX_CON_ID_INVALID", "/i/1"),
            ("CYX_CON_ID_REPEATED", "/i/2"),
            ("CYX_CON_ID_INVALID", "/i/3"),
            ("CYX_CON_ID_REPEATED", "/i/4"),
        ]
    );
    assert!(findings.iter().all(|finding| finding.accepted().is_empty()));
    assert_eq!(findings[1].position(), document.position_of(&items[2].0));
}

#[test]
fn con_1_19_findings_drop_repeats_and_are_never_empty_in_a_rejection() {
    let body = with_envelope(r#""a":1,"b":2"#);
    let document = read(body.as_bytes()).unwrap();
    let at = |name: &str, code: ErrorCode| {
        let place = JsonPointer::root().property(name);
        Finding::new(
            code,
            place.clone(),
            document.position_of(&place),
            Vec::new(),
        )
    };
    let findings = Findings::new(vec![
        at("b", ErrorCode::CON_VALUE_INVALID),
        at("a", ErrorCode::CON_VALUE_INVALID),
        at("b", ErrorCode::CON_VALUE_INVALID),
        at("a", ErrorCode::CON_FIELD_MISSING),
    ]);
    let expected = [
        ("CYX_CON_FIELD_MISSING", "/a"),
        ("CYX_CON_VALUE_INVALID", "/a"),
        ("CYX_CON_VALUE_INVALID", "/b"),
    ]
    .map(|(code, place)| (code, place.to_owned()))
    .to_vec();
    assert_eq!(codes_and_places(&findings), expected);
    assert_eq!(findings.omitted(), 0);
    assert!(Rejection::new(Findings::new(Vec::new())).is_none());
    assert!(Rejection::new(findings).is_some());
}

#[test]
fn con_1_9_a_safe_integer_is_within_the_range() {
    let max = 9_007_199_254_740_991;
    assert_eq!(SafeInteger::new(max).map(SafeInteger::get), Some(max));
    assert_eq!(SafeInteger::new(-max).map(SafeInteger::get), Some(-max));
    assert!(SafeInteger::new(max + 1).is_none());
    assert!(SafeInteger::new(-max - 1).is_none());
}
