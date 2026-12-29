//! The check report a person receives (CON-6.10, CON-6.2).

use ceyx_contracts::document::{ContractName, Identifier, canonical_bytes};
use ceyx_contracts::generated::{CheckReportDocument, read_check_report, write_check_report};

use super::{card, catalog, document, of_panels};
use crate::{Deliver, Delivery};

/// The finding at `place` with the reason `reason` and the operations `operations` of its fix.
fn finding(place: &str, reason: &str, operations: Option<&str>) -> String {
    let fix = operations.map(|operations| {
        format!(
            "{{\"kind\":\"choice\",\"edit\":{{\"contract\":\"ceyx.edit\",\"contract_version\":\"1.0.0\",\
             \"dashboard\":\"d_1\",\"base\":\"sha256:{}\",\"mode\":\"propose\",\"operations\":[{operations}]}}}}",
            "ab".repeat(32)
        )
    });
    format!(
        "{{\"level\":\"warning\",\"stage\":\"quality\",\"code\":\"CYX_CHECK_BUTTON_TEXT\",\"place\":{{{place}}},\
         \"reason\":{{{reason}}},\"rule\":\"CON-3.1\",\"fixes\":[{}]}}",
        fix.unwrap_or_default()
    )
}

/// The report with `findings`, a need at `needs` and the counts of three panels.
fn report(findings: &[String], needs: &[&str]) -> CheckReportDocument {
    let needs: Vec<String> = needs
        .iter()
        .map(|place| format!("{{\"kind\":\"catalog_item\",\"place\":{{{place}}}}}"))
        .collect();
    let counted = |of: &str| format!("{{{of},\"count\":1,\"cost_class\":\"unknown\"}}");
    let text = format!(
        "{{\"contract\":\"ceyx.check_report\",\"contract_version\":\"1.0.0\",\"dashboard\":\"d_1\",\
         \"version\":\"sha256:{}\",\"catalog_version\":\"v\",\"rules_version\":1,\"publishable\":false,\
         \"findings\":[{}],\"needs\":[{}],\"queries\":[{},{},{}]}}",
        "ab".repeat(32),
        findings.join(","),
        needs.join(","),
        counted("\"tab\":\"t_1\""),
        counted("\"panel\":\"p_1\""),
        counted("\"panel\":\"p_2\"")
    );
    read_check_report(&document(ContractName::CheckReport, text.as_bytes())).unwrap()
}

/// What a person whose catalog holds `references` receives of `report`, of a version with a card of
/// `PAY`, one of `SALES` with a drill by a hidden field, and a hidden filter before a seen one.
fn received(references: &[&str], report: CheckReportDocument) -> CheckReportDocument {
    let drill = card("Sales", "SALES")
        + ",\"behavior\":{\"drill\":{\"path\":[{\"field\":{\"reference\":\"staff.PAY\"}}]}}";
    let filter = |id: &str, reference: &str| {
        format!(
            "{{\"id\":\"{id}\",\"fields\":[{{\"reference\":\"{reference}\"}}],\"control\":\"list\",\
             \"scope\":{{\"level\":\"dashboard\"}}}}"
        )
    };
    let version = of_panels(
        &[("p_1", &card("Wages", "PAY")), ("p_2", &drill)],
        &format!(
            ",\"filters\":[{},{}]",
            filter("f_1", "staff.PAY"),
            filter("f_2", "stores.city")
        ),
    );
    let received = Delivery.check_report(Some(&catalog(references)), &version, report);
    let bytes = canonical_bytes(&write_check_report(&received));
    let text = String::from_utf8(bytes.clone()).unwrap();
    assert!(
        references.contains(&"PAY") || !text.contains("PAY"),
        "{text}"
    );
    read_check_report(&document(ContractName::CheckReport, &bytes)).unwrap()
}

/// Of each finding of `report`: its panel, its pointer and its code.
fn told(report: &CheckReportDocument) -> Vec<(&str, &str, &str)> {
    let findings = report.findings.iter();
    findings
        .map(|finding| {
            let panel = finding.place.panel.as_ref();
            (
                panel.map_or("", |panel| panel.as_str()),
                finding.place.pointer.as_str(),
                finding.code.as_str(),
            )
        })
        .collect()
}

/// The place `pointer` of the panel `panel` of the tab.
fn of_panel(panel: &str, pointer: &str) -> String {
    format!("\"tab\":\"t_1\",\"panel\":\"{panel}\",\"pointer\":\"{pointer}\"")
}

/// The code of what is not available.
const SILENT: &str = "CYX_CHECK_REFERENCE_BROKEN";

#[test]
fn con_6_10_a_hidden_panel_and_what_goes_have_one_finding_each_that_names_nothing() {
    let findings = [
        finding("\"pointer\":\"/filters/1/label\"", "", None),
        finding(
            &of_panel("p_1", "/panels/0/data/places/value/0"),
            "\"item\":\"PAY\"",
            None,
        ),
        finding(&of_panel("p_1", "/panels/0/title"), "", None),
        finding(&of_panel("p_2", "/panels/1/title"), "", None),
        finding(
            "\"tab\":\"t_1\",\"pointer\":\"/filters/0\"",
            "\"item\":\"staff.PAY\"",
            None,
        ),
    ];
    let needs = [
        &*of_panel("p_1", "/panels/0/data"),
        "\"pointer\":\"/filters/0/fields/0\"",
    ];
    let seen = received(&["SALES", "stores.city"], report(&findings, &needs));

    assert_eq!(
        told(&seen),
        [
            ("", "/filters/0/label", "CYX_CHECK_BUTTON_TEXT"),
            ("", "", SILENT),
            ("p_1", "", SILENT),
            ("p_2", "/panels/1/title", "CYX_CHECK_BUTTON_TEXT"),
        ]
    );
    let silent = &seen.findings[2];
    assert_eq!(
        (silent.level.as_str(), silent.stage.as_str()),
        ("blocks", "catalog")
    );
    assert!(silent.reason.is_empty() && silent.fixes.is_empty() && silent.accepted.is_none());
    assert_eq!(silent.rule, "CON-6.10");
    assert!(seen.findings[1].place.tab.is_none());
    assert!(seen.needs.is_empty());
    assert!(!seen.publishable);
    let counted = seen.queries.iter().filter_map(|query| query.panel.as_ref());
    assert_eq!(counted.map(Identifier::as_str).collect::<Vec<_>>(), ["p_2"]);
}

#[test]
fn con_6_10_what_a_panel_only_offered_is_a_finding_of_that_panel() {
    let findings = [finding(
        &of_panel("p_2", "/panels/1/behavior/drill/path/0"),
        "",
        None,
    )];
    let seen = received(&["SALES", "stores.city"], report(&findings, &[]));
    assert_eq!(told(&seen), [("p_2", "", SILENT)]);
    let named = [finding(
        &of_panel("p_2", "/panels/1/title"),
        "\"other\":\"staff.PAY\"",
        None,
    )];
    let seen = received(&["SALES", "stores.city"], report(&named, &[]));
    assert_eq!(told(&seen), [("p_2", "", SILENT)], "a reason that names it");
}

#[test]
fn con_6_10_a_fix_that_names_what_goes_is_not_offered() {
    let remove = |filter: &str| format!("{{\"do\":\"remove_filter\",\"filter\":\"{filter}\"}}");
    for (filter, fixes) in [("f_1", 0), ("f_2", 1)] {
        let place = of_panel("p_2", "/panels/1/title");
        let findings = [finding(&place, "", Some(&remove(filter)))];
        let seen = received(&["SALES", "stores.city"], report(&findings, &[]));
        assert_eq!(seen.findings[0].fixes.len(), fixes, "{filter}");
    }
}

#[test]
fn con_6_10_who_may_see_everything_receives_the_report_as_it_is() {
    let findings = [finding(
        &of_panel("p_1", "/panels/0/data"),
        "\"item\":\"PAY\"",
        None,
    )];
    let whole = report(&findings, &[&of_panel("p_1", "/panels/0/data")]);
    let all = ["SALES", "PAY", "stores.city", "staff.PAY"];
    assert_eq!(received(&all, whole.clone()), whole);
}

#[test]
fn con_6_10_con_6_8_a_report_with_a_silent_finding_is_not_publishable() {
    let told_as = |panel: &str, pointer: &str| {
        let mut whole = report(&[finding(&of_panel(panel, pointer), "", None)], &[]);
        whole.publishable = true;
        received(&["SALES", "stores.city"], whole).publishable
    };
    assert!(
        !told_as("p_1", "/panels/0/title"),
        "a warning of a hidden panel"
    );
    assert!(told_as("p_2", "/panels/1/title"));
}
