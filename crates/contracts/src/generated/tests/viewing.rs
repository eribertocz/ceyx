//! The forms of a panel request and of an opening (CON-9).

use super::forms::{findings, one, read};
use crate::document::ContractName;
use crate::generated::{read_opening, read_panel_request};

/// A view that names a stored state.
const STORED: &str = r#""view":{"stored":"s1"}"#;
/// The version of the dashboard.
const DRAFT: &str = r#""draft":true"#;
/// An ask of the values of a panel.
const VALUES: &str = r#"{"ask":"a1","part":"values","panel":"sales","sequence":4}"#;

/// The findings of the request of `asks` with `rest`.
fn request(rest: &str, asks: &str) -> Vec<(String, String)> {
    findings(ContractName::PanelRequest, &body(rest, asks))
}

/// The text of the request of `asks` with `rest`.
fn body(rest: &str, asks: &str) -> String {
    format!(
        r#"{{"contract":"ceyx.panel_request","contract_version":"1.0.0","open":"o1",
        "dashboard":"sales","screen":"computer","asks":[{asks}],{rest}}}"#
    )
}

/// The findings of an ask of `part` with `params`, the text of an object.
fn asked(part: &str, params: &str) -> Vec<(String, String)> {
    let named = if part == "members" { "filter" } else { "panel" };
    let ask = format!(
        r#"{{"ask":"a1","part":"{part}","{named}":"sales","sequence":0,"params":{params}}}"#
    );
    request(&format!("{STORED},{DRAFT}"), &ask)
}

#[test]
fn con_9_2_con_9_9_each_part_is_asked_with_its_own_parameters() {
    let path = r#"[{"field":{"reference":"region"},"member":"North"}]"#;
    for (part, params) in [
        ("values", "{}".to_owned()),
        ("totals", r#"{"of":"grand"}"#.to_owned()),
        ("headers", r#"{"axis":"rows"}"#.to_owned()),
        (
            "headers",
            format!(r#"{{"axis":"columns","under":{path},"after":"c1"}}"#),
        ),
        (
            "block",
            r#"{"rows":{"count":200},"columns":{"after":"c1","count":100}}"#.to_owned(),
        ),
        ("level", format!(r#"{{"path":{path}}}"#)),
        (
            "level",
            format!(r#"{{"path":{path},"break_down_by":{{"reference":"city"}}}}"#),
        ),
        ("count", format!(r#"{{"path":{path}}}"#)),
        ("members", r#"{"search":"nor","with_data":true}"#.to_owned()),
        ("members", "{}".to_owned()),
        ("detail_window", format!(r#"{{"mark":{path}}}"#)),
    ] {
        assert_eq!(asked(part, &params), [], "{part} {params}");
    }
}

#[test]
fn con_9_9_test_case_39_a_parameter_or_a_part_that_is_not_of_the_list_has_its_own_code() {
    let invalid = "CYX_VIEW_PART_INVALID";
    let of = one(invalid, "/asks/0/params/of");
    assert_eq!(asked("values", r#"{"of":"grand"}"#), of);
    let place = one(invalid, "/asks/0/part");
    assert_eq!(asked("series", "{}"), place);
    let other = one(invalid, "/asks/0/params/other");
    assert_eq!(asked("members", r#"{"other":1}"#), other);
}

#[test]
fn con_9_9_a_parameter_missing_or_out_of_its_range_has_its_finding_of_con_1() {
    let missing = "CYX_CON_FIELD_MISSING";
    let invalid = "CYX_CON_VALUE_INVALID";
    let limit = "CYX_CON_LIMIT";
    let long = "x".repeat(513);
    for (part, params, code, place) in [
        ("totals", "{}".to_owned(), missing, "of"),
        ("totals", r#"{"of":"all"}"#.to_owned(), invalid, "of"),
        ("headers", "{}".to_owned(), missing, "axis"),
        (
            "headers",
            format!(r#"{{"axis":"rows","after":"{long}"}}"#),
            limit,
            "after",
        ),
        (
            "block",
            r#"{"rows":{"count":0},"columns":{"count":1}}"#.to_owned(),
            invalid,
            "rows/count",
        ),
        (
            "block",
            r#"{"rows":{"count":1},"columns":{"count":101}}"#.to_owned(),
            invalid,
            "columns/count",
        ),
        ("level", "{}".to_owned(), missing, "path"),
        ("count", r#"{"path":[]}"#.to_owned(), invalid, "path"),
        (
            "members",
            format!(r#"{{"search":"{}"}}"#, "x".repeat(201)),
            limit,
            "search",
        ),
        ("detail_window", "{}".to_owned(), missing, "mark"),
    ] {
        let expected = one(code, &format!("/asks/0/params/{place}"));
        assert_eq!(asked(part, &params), expected, "{part} {params}");
    }
}

#[test]
fn con_9_8_test_case_38_exactly_one_of_a_version_and_the_draft_is_asked() {
    let identity = "0".repeat(64);
    let version = format!(r#""version":"sha256:{identity}""#);
    assert_eq!(request(&format!("{STORED},{DRAFT}"), VALUES), []);
    assert_eq!(request(&format!("{STORED},{version}"), VALUES), []);
    assert_eq!(
        request(&format!("{STORED},{version},{DRAFT}"), VALUES),
        one("CYX_CON_VALUE_INVALID", "/draft")
    );
    assert_eq!(
        request(STORED, VALUES),
        one("CYX_CON_FIELD_MISSING", "/draft")
    );
}

#[test]
fn con_9_8_what_is_compared_is_the_previous_visit_or_an_instant() {
    for (compare, expected) in [
        (r#"{"previous_visit":true}"#, Vec::new()),
        (r#"{"instant":"2026-12-01T00:00:00Z"}"#, Vec::new()),
        (
            r#"{"previous_visit":true,"instant":"2026-12-01T00:00:00Z"}"#,
            one("CYX_CON_VALUE_INVALID", "/compare_to/instant"),
        ),
        ("{}", one("CYX_CON_FIELD_MISSING", "/compare_to/instant")),
    ] {
        let rest = format!(r#"{STORED},{DRAFT},"compare_to":{compare}"#);
        assert_eq!(request(&rest, VALUES), expected, "{compare}");
    }
}

#[test]
fn con_9_4_the_sequence_of_an_ask_is_from_0_to_2_53_minus_1() {
    let with = |sequence: &str| {
        let ask = VALUES.replace(":4}", &format!(":{sequence}}}"));
        request(&format!("{STORED},{DRAFT}"), &ask)
    };
    assert_eq!(with("0"), []);
    assert_eq!(with("9007199254740991"), []);
    let place = "/asks/0/sequence";
    assert_eq!(with("-1"), one("CYX_CON_VALUE_INVALID", place));
    assert_eq!(
        with("9007199254740992"),
        one("CYX_CON_NUMBER_INVALID", place)
    );
}

#[test]
fn con_9_16_test_case_40_the_form_leaves_the_number_of_asks_and_their_repetition_to_the_server() {
    let asks = vec![VALUES; 121].join(",");
    let text = body(&format!("{STORED},{DRAFT}"), &asks);
    let document = read(ContractName::PanelRequest, &text).unwrap();
    assert_eq!(read_panel_request(&document).unwrap().asks.len(), 121);
    assert_eq!(
        request(&format!("{STORED},{DRAFT}"), ""),
        one("CYX_CON_VALUE_INVALID", "/asks")
    );
}

/// An opening whose session has the reference time `reference_time` and whose fields end with
/// `rest`.
fn opening(reference_time: &str, rest: &str) -> String {
    let identity = "0".repeat(64);
    format!(
        r#"{{"contract":"ceyx.opening","contract_version":"1.0.0","open":"AAAAAAAAAAAAAAAAAAAAAA",
        "dashboard":"sales","version":"sha256:{identity}","session":{{"kind":"current",
        "reference_time":"{reference_time}","time_zone":"Europe/Madrid",
        "published_at":"2026-06-30T05:00:00Z","publication":"m1","has_live_tables":false,
        "ends_at":"2026-06-30T20:00:00Z","expiry_shortened":false}},
        "view":{{"contract":"ceyx.view_state","contract_version":"1.0.0","form":"complete","dashboard":"sales",
        "made_on":"sha256:{identity}"}}{rest}}}"#
    )
}

#[test]
fn con_9_12_test_case_41_an_opening_holds_the_reference_time_in_utc_with_its_fraction() {
    let text = opening("2026-06-30T16:00:00.123456Z", "");
    assert_eq!(findings(ContractName::Opening, &text), []);
    let document = read(ContractName::Opening, &text).unwrap();
    let session = read_opening(&document).unwrap().session;
    assert_eq!(
        session.reference_time.as_str(),
        "2026-06-30T16:00:00.123456Z"
    );
    assert_eq!(session.time_zone, "Europe/Madrid");
    let with_offset = opening("2026-06-30T18:00:00.123456+02:00", "");
    assert_eq!(
        findings(ContractName::Opening, &with_offset),
        one("CYX_CON_VALUE_INVALID", "/session/reference_time")
    );
}

#[test]
fn con_9_12_an_opening_lists_what_the_version_no_longer_has() {
    let instant = "2026-06-30T16:00:00Z";
    let with = |dropped: &str| {
        let rest = format!(r#","dropped":[{dropped}],"previous_visit":"{instant}""#);
        findings(ContractName::Opening, &opening(instant, &rest))
    };
    for kind in ["tab", "filter", "choice", "panel"] {
        assert_eq!(with(&format!(r#"{{"kind":"{kind}","id":"region"}}"#)), []);
    }
    let invalid = one("CYX_CON_VALUE_INVALID", "/dropped/0/kind");
    assert_eq!(with(r#"{"kind":"view","id":"region"}"#), invalid);
    let missing = one("CYX_CON_FIELD_MISSING", "/dropped/0/id");
    assert_eq!(with(r#"{"kind":"tab"}"#), missing);
}
