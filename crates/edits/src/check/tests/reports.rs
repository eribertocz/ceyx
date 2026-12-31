//! The report of a check: its order, its scope, what was accepted, what it needs and what a person
//! receives of it (CON-6.2, CON-6.5, CON-6.6, CON-6.8, CON-6.10, CON-36.8).

use ceyx_contracts::document::canonical_bytes;
use ceyx_contracts::generated::{
    CheckReportDocument, CheckReportNeedKind, DashboardDocument, PanelType, write_check_report,
};
use ceyx_delivery::{Catalog, Deliver, Delivery};

use super::super::{CheckScope, as_dashboard, of_library_panel};
use super::{
    DefinitionCheck, LATER, card, catalog, dashboard, id, identity, of_panels, panel, report,
    report_with, told,
};
use crate::{CheckDefinition, CheckInput, Version};

/// `told` of `report`, as text.
fn lines(report: &CheckReportDocument) -> Vec<String> {
    let told = told(report).into_iter();
    told.map(|(code, of, pointer)| format!("{code} {of} {pointer}"))
        .collect()
}

/// The bytes of `report`.
fn bytes(report: &CheckReportDocument) -> Vec<u8> {
    canonical_bytes(&write_check_report(report))
}

#[test]
fn con_36_8_con_6_2_case_17_a_card_is_publishable_and_the_same_input_gives_the_same_bytes() {
    // Two metrics that cannot be asked together are for the check of 0.10.0.
    let two = ",\"calculations\":[{\"id\":\"q_1\",\"kind\":\"rank\",\"of\":{\"place\":\"value\"}}]";
    let definition = of_panels(
        &[(
            "p_1",
            &card(two).replace(
                "\"value\":[",
                "\"secondary\":[{\"metric\":{\"reference\":\"UNITS\"}}],\"value\":[",
            ),
        )],
        "",
    );
    let first = report(&definition);
    assert!(first.publishable);
    assert_eq!((first.findings.len(), first.queries.len()), (0, 0));
    assert_eq!(first.rules_version.get(), 1);
    assert_eq!(first.catalog_version, "acc-cat1:4f2a");
    assert_eq!((&first.version, &first.scope), (&identity(), &None));
    assert_eq!(bytes(&first), bytes(&report(&definition)));
}

#[test]
fn con_36_2_case_3_a_panel_that_a_finding_of_form_blocks_goes_no_further() {
    let body = "\"type\":\"kpi\",\"data\":{\"places\":{\"secondary\":[{\"metric\":\
                {\"reference\":\"PAY\"}}]}}";
    let blocked = report(&of_panels(&[("p_1", body)], ""));
    let expected = ["PANEL_INCOMPLETE p_1 /panels/0/data/places/value"];
    assert_eq!(lines(&blocked), expected);
    assert!(!blocked.publishable && blocked.needs.is_empty());
}

#[test]
fn con_36_8_every_type_but_the_card_blocks_and_is_needed() {
    let every = PanelType::ALL.into_iter();
    for kind in every.filter(|kind| *kind != PanelType::Kpi) {
        let more = match kind {
            PanelType::Text => ",\"blocks\":[]",
            PanelType::Image => ",\"image\":\"i_1\",\"decorative\":true",
            PanelType::Button => ",\"text\":\"Go\",\"action\":\"export\"",
            PanelType::ContainerTabs | PanelType::ContainerAccordion => ",\"parts\":[]",
            _ => "",
        };
        let body = format!("\"type\":\"{}\"{more}", kind.as_str());
        let checked = report(&of_panels(&[("p_1", &body)], ""));
        assert!(!checked.publishable);
        let place = "TYPE_NOT_AVAILABLE p_1 /panels/0/type".to_owned();
        assert!(lines(&checked).contains(&place), "{kind:?}");
        assert_eq!(checked.needs[0].kind, CheckReportNeedKind::PanelType);
    }
}

#[test]
fn con_36_8_a_type_named_by_a_choice_a_view_or_a_detail_window_blocks_too() {
    let window = format!(
        "{},\"behavior\":{{\"detail_window\":{{\"panel\":{{\"id\":\"p_9\",\"type\":\"line\"}}}}}}",
        card("")
    );
    let more = ",\"choices\":[{\"id\":\"c_1\",\"label\":\"Form\",\"kind\":\"panel_type\",\
                \"default\":0,\"options\":[{\"panel_type\":\"kpi\"},{\"panel_type\":\"table\"}],\
                \"targets\":[{\"panel\":\"p_1\"}]}],\
                \"default_view\":{\"panels\":{\"p_1\":{\"type\":\"bar\"}}},\
                \"views\":[{\"id\":\"v_1\",\"name\":\"Mine\",\"state\":{\"panels\":{\"p_1\":\
                {\"type\":\"kpi\"}}}}]";
    let checked = report(&of_panels(&[("p_1", &window)], more));
    assert_eq!(
        lines(&checked),
        [
            "TYPE_NOT_AVAILABLE  /choices/0/options/1/panel_type",
            "TYPE_NOT_AVAILABLE  /default_view/panels/p_1/type",
            "TYPE_NOT_AVAILABLE p_1 /panels/0/behavior/detail_window/panel/type",
        ]
    );
}

/// A dashboard of two tabs whose panels are placed and stored in other orders, one of them in a
/// container and one nowhere, with a choice of no target.
fn out_of_order() -> DashboardDocument {
    let without_words = "\"type\":\"kpi\",\"data\":{\"places\":{\"value\":\
                         [{\"metric\":{\"reference\":\"SALES\"}}]}}";
    let bare = "\"type\":\"kpi\",\"description\":\"D\",\"data\":{\"places\":{\"value\":\
                [{\"metric\":{\"reference\":\"SALES\"}}]}}";
    let container = format!(
        "\"type\":\"container_tabs\",\"parts\":[{{\"id\":\"s_1\",\"name\":\"A\",\"placements\":[{}]}}]",
        [super::placement("p_in", 2), super::placement("p_up", 1)].join(",")
    );
    let bodies = [
        ("p_last", bare),
        ("p_none", bare),
        ("p_box", container.as_str()),
        ("p_in", bare),
        ("p_first", bare),
        ("p_other", without_words),
        ("p_up", bare),
    ];
    let bodies: Vec<String> = bodies.iter().map(|(id, body)| panel(id, body)).collect();
    let place = |id: &str, column: u8, row: u8| {
        format!("{{\"panel\":\"{id}\",\"column\":{column},\"columns\":1,\"row\":{row},\"rows\":1}}")
    };
    dashboard(&format!(
        "\"design_defaults\":2,\"structure\":[{{\"tab\":\"t_1\"}}],\"tabs\":[\
         {{\"id\":\"t_1\",\"name\":\"One\",\"placements\":[{},{},{}]}},\
         {{\"id\":\"t_2\",\"name\":\"Two\",\"detail\":{{\"receives\":[]}},\"placements\":[{}]}}],\
         \"panels\":[{}],\"choices\":[{{\"id\":\"c_1\",\"label\":\"L\",\"kind\":\"date_level\",\
         \"default\":0,\"options\":[{{\"date_level\":\"day\"}},{{\"date_level\":\"week\"}}]}}]",
        place("p_last", 1, 9),
        place("p_box", 5, 2),
        place("p_first", 1, 2),
        place("p_other", 1, 1),
        bodies.join(",")
    ))
}

#[test]
fn con_6_2_the_dashboards_own_come_first_then_each_tab_in_reading_order_then_what_has_no_place() {
    let (definition, catalog) = (out_of_order(), catalog());
    let checked = report_with(LATER, &definition, CheckScope::Whole, Some(&catalog));
    assert_eq!(
        lines(&checked),
        [
            "CHOICE_NO_EFFECT  /choices/0/targets",
            "TITLE_MISSING p_first /panels/4/title",
            "TITLE_MISSING p_up /panels/6/title",
            "TITLE_MISSING p_in /panels/3/title",
            "TITLE_MISSING p_last /panels/0/title",
            "DETAIL_TAB_UNREACHED t_2 /tabs/1/detail",
            "DESCRIPTION_MISSING p_other /panels/5/description",
            "TITLE_MISSING p_other /panels/5/title",
            "PANEL_UNPLACED p_none /panels/1",
            "TITLE_MISSING p_none /panels/1/title",
        ]
    );
    let tab_of = |line: usize| checked.findings[line].place.tab.clone();
    assert_eq!(tab_of(2), Some(id("t_1")), "in a container of the tab");
    assert_eq!((tab_of(7), tab_of(8)), (Some(id("t_2")), None));
    let of_tab = report_with(
        LATER,
        &definition,
        CheckScope::Tab(&id("t_2")),
        Some(&catalog),
    );
    assert_eq!(lines(&of_tab), lines(&checked)[5..8]);
    assert!(!of_tab.publishable, "case 23");
    assert_eq!(of_tab.scope.unwrap().tab, Some(id("t_2")));
    let of_panel = report_with(
        LATER,
        &definition,
        CheckScope::Panel(&id("p_in")),
        Some(&catalog),
    );
    assert_eq!(lines(&of_panel), lines(&checked)[3..4]);
}

#[test]
fn con_6_6_a_tab_or_a_panel_the_version_does_not_have_is_refused() {
    let definition = of_panels(&[("p_1", &card(""))], "");
    let (identity, tab, other) = (identity(), id("p_1"), id("t_1"));
    for scope in [CheckScope::Tab(&tab), CheckScope::Panel(&other)] {
        let input = CheckInput {
            dashboard: &definition.id,
            version: Version {
                identity: &identity,
                definition: &definition,
            },
            scope,
            catalog: None,
        };
        let refused = DefinitionCheck::default().check(&input).unwrap_err();
        assert_eq!(refused.code_text(), "CYX_CHECK_SCOPE_UNKNOWN");
    }
}

#[test]
fn con_6_5_an_accepted_warning_carries_its_reason_and_one_that_blocks_never_does() {
    let accepted =
        |code: &str| format!("{{\"code\":\"{code}\",\"reason\":\"Known by its place\"}}");
    let body = format!(
        "{},\"accepted_findings\":[{},{}]",
        card(",\"filters\":[{\"field\":{\"reference\":\"PAY.TEAM\"},\"operator\":\"is_empty\"}]")
            .replace("\"title\":\"Sales\",", ""),
        accepted("CYX_CHECK_TITLE_MISSING"),
        accepted("CYX_CHECK_REFERENCE_BROKEN"),
    );
    let checked = report(&of_panels(&[("p_1", &body)], ""));
    let expected = [
        "REFERENCE_BROKEN p_1 /panels/0/data/filters/0/field",
        "TITLE_MISSING p_1 /panels/0/title",
    ];
    assert_eq!(lines(&checked), expected);
    assert_eq!(checked.findings[0].accepted, None);
    let reason = checked.findings[1].accepted.as_deref();
    assert_eq!(reason, Some("Known by its place"));
    assert!(!checked.publishable);
}

#[test]
fn con_6_8_a_report_holds_at_most_5_000_findings_and_1_000_needs() {
    let item = "{\"metric\":{\"reference\":\"PAY\"}}";
    let values = vec![item; 20].join(",");
    let secondary = [item; 3].join(",");
    let body = format!(
        "\"type\":\"kpi\",\"title\":\"T\",\"description\":\"D\",\"data\":{{\"places\":{{\
         \"value\":[{values}],\"secondary\":[{secondary}]}}}}"
    );
    let names: Vec<String> = (0..60).map(|index| format!("p_{index}")).collect();
    let panels: Vec<(&str, &str)> = names
        .iter()
        .map(|id| (id.as_str(), body.as_str()))
        .collect();
    let mut definition = of_panels(&panels, "");
    let more = definition.panels.clone();
    for copy in 0..3 {
        for panel in &more {
            let mut panel = panel.clone();
            if let ceyx_contracts::generated::DashboardPanel::CeyxPanel(body) = &mut panel {
                body.id = id(&format!("{}_{copy}", body.id.as_str()));
            }
            definition.panels.push(panel);
        }
    }
    let checked = report(&definition);
    assert_eq!(
        (checked.findings.len(), checked.needs.len()),
        (5_000, 1_000)
    );
    assert!(!checked.publishable);
}

/// The definition that names an item in every part Delivery withholds something of.
fn naming_everything() -> DashboardDocument {
    let field = "{\"reference\":\"STORE.REGION\"}";
    let body = format!(
        "{},\"behavior\":{{\"drill\":{{\"path\":[{{\"field\":{field}}}],\"opens\":\"in_place\"}}}}",
        card(&format!(
            ",\"reader_may\":{{\"break_down_by\":[{field}]}},\
             \"unplaced\":[{{\"metric\":{{\"reference\":\"COST\"}}}}]"
        ))
    );
    let more = format!(
        ",\"filters\":[{{\"id\":\"f_1\",\"fields\":[{field}],\"control\":\"list\",\
         \"scope\":{{\"level\":\"dashboard\"}}}}],\"views\":[{{\"id\":\"v_1\",\"name\":\"Mine\",\
         \"state\":{{\"filters\":{{\"f_1\":{{\"form\":\"all\"}}}}}}}}]"
    );
    let second = card("").replace("SALES", "UNITS");
    of_panels(&[("p_1", &body), ("p_2", &second)], &more)
}

#[test]
fn con_6_10_con_1_25_what_a_person_receives_blocks_exactly_when_the_check_did_and_names_nothing() {
    let definition = naming_everything();
    let whole = catalog();
    let names = ["SALES", "COST", "UNITS", "STORE.REGION"];
    for hidden in names.iter().map(Some).chain([None]) {
        let mut seen = whole.clone();
        seen.items
            .retain(|item| Some(&item.reference.as_str()) != hidden);
        let checked = report_with(
            DefinitionCheck::default(),
            &definition,
            CheckScope::Whole,
            Some(&seen),
        );
        let delivered = Delivery.check_report(Some(&seen), &definition, checked.clone());
        assert_eq!(checked.publishable, hidden.is_none(), "{hidden:?}");
        assert_eq!(delivered.publishable, checked.publishable, "{hidden:?}");
        let text = String::from_utf8(bytes(&delivered)).unwrap();
        for name in names.iter().filter(|name| Some(*name) == hidden) {
            assert!(!text.contains(name), "{text}");
        }
    }
    let none = report_with(
        DefinitionCheck::default(),
        &definition,
        CheckScope::Whole,
        None,
    );
    assert!(!none.publishable);
    assert!(!Delivery.check_report(None, &definition, none).publishable);
}

#[test]
fn con_16_7_a_library_panel_is_checked_as_a_panel_of_its_own() {
    let versions = [ceyx_contracts::document::ContractVersion::parse("1.0.0").unwrap()];
    let text = panel("p_1", &card("").replace("\"title\":\"Sales\",", ""));
    let read = ceyx_contracts::document::read_document(
        text.as_bytes(),
        ceyx_contracts::document::ContractName::Panel,
        &versions,
        super::limits(),
        &|_| true,
    );
    let body = ceyx_contracts::generated::read_panel(&read.unwrap()).unwrap();
    let held = as_dashboard(&id("e_card"), &body).unwrap();
    let of = |catalog: Option<&Catalog>| {
        let check = DefinitionCheck::default();
        of_library_panel(report_with(check, &held, CheckScope::Whole, catalog))
    };
    let catalog = catalog();
    let checked = of(Some(&catalog));
    assert_eq!(lines(&checked), ["TITLE_MISSING p_1 /title"]);
    assert!(checked.publishable && checked.findings[0].place.tab.is_none());
    let none = of(None);
    assert_eq!(none.needs[0].place.pointer, "/data/places/value/0/metric");
    assert!(!none.publishable);
}

#[test]
fn con_5_1_sto_6_2_a_stored_edit_is_never_taken_as_one_that_changes_nothing() {
    use ceyx_contracts::document::{ContractName, ContractVersion, read_document};
    use ceyx_storage::draft::ApplyEdit;

    let edit =
        include_str!("../../../../../contracts/examples/ceyx.edit/stored_in_a_draft_step.json");
    let versions = [ContractVersion::parse("1.0.0").unwrap()];
    let read = read_document(
        edit.as_bytes(),
        ContractName::Edit,
        &versions,
        super::limits(),
        &|_| true,
    );
    let edit = ceyx_contracts::generated::read_edit(&read.unwrap()).unwrap();
    let applied = crate::NoEditYet.apply(&of_panels(&[("p_1", &card(""))], ""), &edit);
    assert_eq!(applied.unwrap_err().code_text(), "CYX_INTERNAL");
}
