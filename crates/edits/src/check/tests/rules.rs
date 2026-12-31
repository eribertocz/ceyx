//! Each rule of CON-36.8: a definition that meets its condition and one that does not.

use ceyx_contracts::generated::{
    CheckReportFinding, CheckReportFindingLevel, DashboardDocument, write_dashboard,
};

use super::super::{CheckScope, rule};
use super::{LATER, card, catalog, of_panels, report_with, told};

/// The filter `f_1` on the region, of `scope`, with the members `more`.
pub(super) fn filter(scope: &str, more: &str) -> String {
    format!(
        ",\"filters\":[{{\"id\":\"f_1\",\"fields\":[{{\"reference\":\"STORE.REGION\"}}],\
         \"control\":\"list\",\"scope\":{scope}{more}}}]"
    )
}

/// A choice between two metrics with the members `more`.
pub(super) fn choice(more: &str) -> String {
    let option = |metric: &str| format!("{{\"item\":{{\"reference\":\"{metric}\"}}}}");
    format!(
        ",\"choices\":[{{\"id\":\"c_1\",\"label\":\"Metric\",\"kind\":\"metric\",\"default\":0,\
         \"options\":[{},{}]{more}}}]",
        option("SALES"),
        option("COST")
    )
}

/// The dashboard of one card with the members `more` of its `data`.
pub(super) fn of_card(more: &str) -> DashboardDocument {
    of_panels(&[("p_1", &card(more))], "")
}

/// The dashboard of one card and the members `more` of the dashboard.
pub(super) fn beside_card(more: &str) -> DashboardDocument {
    of_panels(&[("p_1", &card(""))], more)
}

/// The dashboard of the one panel of the members `body` and the members `more` of the dashboard.
pub(super) fn of_one(body: &str, more: &str) -> DashboardDocument {
    of_panels(&[("p_1", body)], more)
}

/// A card whose title is `title` and whose description is `description`, with the members `more`.
pub(super) fn named_card(title: &str, description: &str, more: &str) -> String {
    card("")
        .replace("\"Sales\"", &format!("\"{title}\""))
        .replace("\"The sales.\"", &format!("\"{description}\""))
        + more
}

/// `count` colors for the members of the region.
pub(super) fn colors(count: usize) -> String {
    let color = |member| {
        format!(
            "{{\"field\":{{\"reference\":\"STORE.REGION\"}},\"member\":\"m{member}\",\
             \"slot\":\"category_1\"}}"
        )
    };
    let colors: Vec<String> = (0..count).map(color).collect();
    format!(",\"look\":{{\"member_colors\":[{}]}}", colors.join(","))
}

/// `definition` with other texts in place of some, read again.
pub(super) fn changed(
    definition: &DashboardDocument,
    changes: &[(&str, &str)],
) -> DashboardDocument {
    use ceyx_contracts::document::{ContractName, ContractVersion, canonical_bytes, read_document};

    let bytes = canonical_bytes(&write_dashboard(definition));
    let mut text = String::from_utf8(bytes).unwrap();
    for (from, to) in changes {
        assert!(text.contains(from), "{from}: {text}");
        text = text.replacen(from, to, 1);
    }
    let versions = [ContractVersion::parse("1.0.0").unwrap()];
    let name = ContractName::Dashboard;
    let limits = super::limits();
    let read = read_document(text.as_bytes(), name, &versions, limits, &|_| true);
    ceyx_contracts::generated::read_dashboard(&read.unwrap()).unwrap()
}

/// The findings of `definition` in a Ceyx that has every type of panel.
pub(super) fn found(definition: &DashboardDocument) -> Vec<CheckReportFinding> {
    let catalog = catalog();
    report_with(LATER, definition, CheckScope::Whole, Some(&catalog)).findings
}

/// Checks that `rule` finds `with` at `pointer` with its code, level, stage and rule, no value and no
/// fix, and does not find `without`.
#[track_caller]
pub(super) fn check(
    rule: super::super::rule::Rule,
    pointer: &str,
    with: &DashboardDocument,
    without: &DashboardDocument,
) {
    let of_rule = |findings: Vec<CheckReportFinding>| -> Vec<CheckReportFinding> {
        let code = rule.code.as_str();
        let own = findings.into_iter();
        own.filter(|finding| finding.code == code).collect()
    };
    let findings = of_rule(found(with));
    let places: Vec<&str> = findings
        .iter()
        .map(|found| found.place.pointer.as_str())
        .collect();
    assert_eq!(places, [pointer], "{:?}", rule.code);
    let finding = &findings[0];
    assert_eq!((finding.level, finding.stage), (rule.level(), rule.stage));
    assert_eq!(finding.rule, rule.enforces);
    assert!(finding.reason.is_empty() && finding.fixes.is_empty());
    assert_eq!(of_rule(found(without)), [], "{:?}", rule.code);
}

#[test]
fn con_36_8_case_17_the_rules_are_those_of_the_three_stages_with_the_first_rule_of_each_row() {
    let text = include_str!("../../../../../spec/contracts/check-rules.md");
    for rule in rule::ALL {
        let start = format!("| `{}` | `{}` |", rule.code.as_str(), rule.level().as_str());
        let row = text.lines().find(|line| line.starts_with(&start));
        let cells: Vec<&str> = row
            .unwrap_or_else(|| panic!("{start}"))
            .split(" | ")
            .collect();
        let enforced = cells[4].split(',').next().unwrap();
        assert_eq!(enforced.trim(), rule.enforces, "{start}");
        assert_eq!(cells[3], rule.code.message(), "{start}");
    }
    assert_eq!(rule::RULES_VERSION, 1);
}

#[test]
fn con_36_2_case_17_a_panel_that_lacks_something() {
    let complete = of_card("");
    let value = "/panels/0/data/places/value";
    let without = of_one("\"type\":\"kpi\",\"title\":\"Sales\"", "");
    check(rule::PANEL_INCOMPLETE, value, &without, &complete);
    let empty = changed(
        &complete,
        &[(
            "{\"metric\":{\"reference\":\"SALES\"}}",
            "{\"empty\":{\"accepts\":\"metric\"}}",
        )],
    );
    check(
        rule::PANEL_INCOMPLETE,
        "/panels/0/data/places/value/0",
        &empty,
        &complete,
    );
    let placeholder = of_one("\"type\":\"placeholder\"", "");
    check(rule::PANEL_INCOMPLETE, "/panels/0", &placeholder, &complete);
    let blocks = "{\"type\":\"paragraph\",\"runs\":[{\"text\":\"Hello\"}]}";
    let text = |blocks: &str| of_one(&format!("\"type\":\"text\",\"blocks\":[{blocks}]"), "");
    check(
        rule::PANEL_INCOMPLETE,
        "/panels/0/blocks",
        &text(""),
        &text(blocks),
    );
    let image = "\"type\":\"image\",\"image\":\"i_1\",\"decorative\":true";
    let images = format!(
        ",\"images\":[{{\"id\":\"i_1\",\"hash\":\"sha256:{}\",\"media_type\":\"image/png\",\
         \"width\":1,\"height\":1}}]",
        "ab".repeat(32)
    );
    let (missing, named) = (of_one(image, ""), of_one(image, &images));
    check(rule::PANEL_INCOMPLETE, "/panels/0/image", &missing, &named);
    let map = |set: &str| {
        let layer = format!("{{\"id\":\"l_1\",\"type\":\"map_regions\"{set}}}");
        of_one(
            &format!("\"type\":\"map\",\"data\":{{\"layers\":[{layer}]}}"),
            "",
        )
    };
    let set = map(",\"boundary_set\":\"regions\",\"property\":\"code\"");
    let place = "/panels/0/data/layers/0/boundary_set";
    check(rule::PANEL_INCOMPLETE, place, &map(""), &set);
}

#[test]
fn con_36_2_case_17_a_panel_or_an_item_without_a_place() {
    let placed = of_card("");
    let mut unplaced = placed.clone();
    unplaced.tabs[0].placements = None;
    check(rule::PANEL_UNPLACED, "/panels/0", &unplaced, &placed);
    let container = format!(
        "\"type\":\"container_plain\",\"placements\":[{}]",
        super::placement("p_1", 1)
    );
    let mut held = of_panels(&[("p_1", &card("")), ("p_2", &container)], "");
    held.tabs[0].placements.as_mut().unwrap().remove(0);
    assert!(!told_codes(&held).contains(&"PANEL_UNPLACED".to_owned()));
    let aside = of_card(",\"unplaced\":[{\"metric\":{\"reference\":\"COST\"}}]");
    check(
        rule::ITEMS_UNPLACED,
        "/panels/0/data/unplaced",
        &aside,
        &placed,
    );
}

/// The codes found in `definition`, without their prefix.
pub(super) fn told_codes(definition: &DashboardDocument) -> Vec<String> {
    let catalog = catalog();
    let report = report_with(LATER, definition, CheckScope::Whole, Some(&catalog));
    told(&report).into_iter().map(|(code, _, _)| code).collect()
}

#[test]
fn con_36_2_case_4_case_17_a_filter_and_a_choice_that_reach_nothing() {
    let everything = beside_card(&filter("{\"level\":\"dashboard\"}", ""));
    let nothing = "{\"level\":\"dashboard\",\"remove\":[\"p_1\"]}";
    let nothing = beside_card(&filter(nothing, ""));
    check(
        rule::FILTER_NO_EFFECT,
        "/filters/0/scope",
        &nothing,
        &everything,
    );
    let tab = |level: &str, target: &str| {
        let scope = format!("{{\"level\":\"{level}\",\"target\":\"{target}\"}}");
        beside_card(&filter(&scope, ""))
    };
    let mut two = tab("tab", "t_2");
    two.tabs.push(ceyx_contracts::generated::DashboardTab {
        id: super::id("t_2"),
        placements: None,
        ..two.tabs[0].clone()
    });
    check(
        rule::FILTER_NO_EFFECT,
        "/filters/0/scope",
        &two,
        &tab("tab", "t_1"),
    );
    let group =
        "{\"tab_group\":{\"id\":\"g_1\",\"name\":\"All\",\"children\":[{\"tab\":\"t_1\"}]}}";
    let grouped =
        |target: &str| changed(&tab("tab_group", target), &[("{\"tab\":\"t_1\"}", group)]);
    check(
        rule::FILTER_NO_EFFECT,
        "/filters/0/scope",
        &grouped("g_2"),
        &grouped("g_1"),
    );
    let panel = |target| tab("panel", target);
    check(
        rule::FILTER_NO_EFFECT,
        "/filters/0/scope",
        &panel("p_9"),
        &panel("p_1"),
    );
    let target = ",\"targets\":[{\"panel\":\"p_1\",\"place\":\"value\",\"position\":0}]";
    let (idle, acting) = (beside_card(&choice("")), beside_card(&choice(target)));
    check(rule::CHOICE_NO_EFFECT, "/choices/0/targets", &idle, &acting);
}

#[test]
fn con_36_2_case_17_a_locked_filter_without_a_value() {
    let locked = filter("{\"level\":\"dashboard\"}", ",\"locked\":true");
    let with = |value: &str| {
        let view = format!(",\"default_view\":{{\"filters\":{{\"f_1\":{value}}}}}");
        beside_card(&format!("{locked}{view}"))
    };
    let place = "/filters/0/locked";
    let valued = with("{\"form\":\"values\",\"values\":[\"North\"]}");
    check(
        rule::LOCKED_FILTER_EMPTY,
        place,
        &beside_card(&locked),
        &valued,
    );
    check(
        rule::LOCKED_FILTER_EMPTY,
        place,
        &with("{\"form\":\"all\"}"),
        &valued,
    );
}

#[test]
fn con_36_2_case_17_a_drill_without_a_target_and_a_detail_tab_nobody_reaches() {
    let drill = |opens: &str| {
        format!(
            "{},\"behavior\":{{\"drill\":{{\"opens\":\"{opens}\"}}}}",
            card("")
        )
    };
    let target =
        |to: &str| format!(",\"interactions\":{{\"drill_targets\":[{{\"panel\":\"p_1\",{to}}}]}}");
    let place = "/panels/0/behavior/drill";
    let into_tab = drill("detail_tab");
    let (none, tab) = (
        of_one(&into_tab, ""),
        of_one(&into_tab, &target("\"tab\":\"t_1\"")),
    );
    check(rule::TARGET_MISSING, place, &none, &tab);
    let elsewhere = of_one(&into_tab, &target("\"tab\":\"t_9\""));
    check(
        rule::TARGET_MISSING,
        place,
        &elsewhere,
        &of_one(&drill("in_place"), ""),
    );
    let into_other = drill("dashboard");
    let other = target("\"dashboard\":\"/dashboards/d_2\"");
    check(
        rule::TARGET_MISSING,
        place,
        &of_one(&into_other, ""),
        &of_one(&into_other, &other),
    );
    let detail = (
        "\"id\":\"t_1\"",
        "\"detail\":{\"receives\":[]},\"id\":\"t_1\"",
    );
    let (alone, reached) = (changed(&none, &[detail]), changed(&tab, &[detail]));
    check(
        rule::DETAIL_TAB_UNREACHED,
        "/tabs/0/detail",
        &alone,
        &reached,
    );
}

#[test]
fn con_36_2_case_17_a_button_without_the_target_its_action_needs() {
    let view = ",\"views\":[{\"id\":\"v_1\",\"name\":\"Mine\",\"state\":{}}]";
    for (action, needed) in [
        ("go_to_tab", "\"tab\":\"t_1\""),
        ("open_detail_tab", "\"tab\":\"t_1\""),
        ("apply_view", "\"view\":\"v_1\""),
        (
            "set_filters",
            "\"set_filters\":{\"f_1\":{\"form\":\"all\"}}",
        ),
        ("clear_filters", "\"clear_filters\":[\"f_1\"]"),
    ] {
        let button = format!("\"type\":\"button\",\"text\":\"Go\",\"action\":\"{action}\"");
        let of = |target: &str| {
            let targets = format!(
                ",\"interactions\":{{\"button_targets\":[{{\"panel\":\"p_1\"{target}}}]}}{view}"
            );
            of_one(&button, &targets)
        };
        let served = of(&format!(",{needed}"));
        check(rule::TARGET_MISSING, "/panels/0/action", &of(""), &served);
        check(
            rule::TARGET_MISSING,
            "/panels/0/action",
            &of_one(&button, ""),
            &served,
        );
    }
}

#[test]
fn con_36_2_case_17_no_tab_is_sure_to_be_shown() {
    let sure = of_card("");
    let condition = "\"visible_when\":[{\"screen_is\":\"phone\"}],\"id\":\"t_1\"";
    let conditional = changed(&sure, &[("\"id\":\"t_1\"", condition)]);
    check(rule::NO_TAB_SHOWN, "/structure", &conditional, &sure);
    let nowhere = changed(
        &sure,
        &[("\"structure\":[{\"tab\":\"t_1\"}]", "\"structure\":[]")],
    );
    let own =
        "{\"tab_group\":{\"id\":\"g_1\",\"name\":\"All\",\"own_tab\":\"t_1\",\"children\":[]}}";
    let grouped = changed(&sure, &[("{\"tab\":\"t_1\"}", own)]);
    check(rule::NO_TAB_SHOWN, "/structure", &nowhere, &grouped);
}

#[test]
fn con_36_2_case_5_case_17_a_link_to_an_address_is_off_the_list_and_one_to_a_dashboard_is_not() {
    let text = |link: &str| {
        let run = format!("{{\"text\":\"Guide\",\"link\":{{{link}}}}}");
        of_one(
            &format!("\"type\":\"text\",\"blocks\":[{{\"type\":\"paragraph\",\"runs\":[{run}]}}]"),
            "",
        )
    };
    let address = text("\"address\":\"https://docs.example.com/guide\"");
    let place = "/panels/0/blocks/0/runs/0/link/address";
    check(
        rule::LINK_HOST,
        place,
        &address,
        &text("\"reference\":\"/dashboards/d_2\""),
    );
    let button = |link: &str| {
        let action = "\"type\":\"button\",\"text\":\"Go\",\"action\":\"open_link\"";
        of_one(&format!("{action},\"link\":{{{link}}}"), "")
    };
    let address = button("\"address\":\"https://docs.example.com/guide\"");
    let dashboard = button("\"reference\":\"/dashboards/d_2\"");
    check(
        rule::LINK_HOST,
        "/panels/0/link/address",
        &address,
        &dashboard,
    );
}

#[test]
fn con_36_2_case_17_what_this_ceyx_does_not_have() {
    let set = |set: &str| {
        let from = "\"design_defaults\":1";
        changed(
            &of_card(""),
            &[(from, &format!("\"design_defaults\":{set}"))],
        )
    };
    check(
        rule::TYPE_NOT_AVAILABLE,
        "/design_defaults",
        &set("3"),
        &set("2"),
    );
    check(
        rule::DESIGN_DEFAULTS_OLD,
        "/design_defaults",
        &set("1"),
        &set("2"),
    );
    let look =
        |name: &str, value: &str| beside_card(&format!(",\"look\":{{\"{name}\":\"{value}\"}}"));
    for name in ["palette", "typeface"] {
        let place = format!("/look/{name}");
        let (other, own) = (look(name, "other"), look(name, "ceyx"));
        check(rule::LOOK_NOT_AVAILABLE, &place, &other, &own);
    }
}

#[test]
fn con_36_2_case_17_an_acceptance_of_nothing() {
    let accepted = |code: &str| {
        let card = named_card("", "The sales.", "");
        let accepted =
            format!("{card},\"accepted_findings\":[{{\"code\":\"{code}\",\"reason\":\"Known\"}}]");
        of_one(&accepted, "")
    };
    let (unused, used) = (
        accepted("CYX_CHECK_COLOR_ONLY"),
        accepted("CYX_CHECK_TITLE_MISSING"),
    );
    check(
        rule::ACCEPTANCE_UNUSED,
        "/panels/0/accepted_findings/0",
        &unused,
        &used,
    );
    let of_filter = |item: &str| {
        let scope = "{\"level\":\"dashboard\",\"remove\":[\"p_1\"]}";
        beside_card(&format!(
            "{},\"accepted_findings\":[{{\"item\":\"{item}\",\
             \"code\":\"CYX_CHECK_FILTER_NO_EFFECT\",\"reason\":\"Later\"}}]",
            filter(scope, "")
        ))
    };
    let place = "/accepted_findings/0";
    check(
        rule::ACCEPTANCE_UNUSED,
        place,
        &of_filter("f_2"),
        &of_filter("f_1"),
    );
}

#[test]
fn con_36_1_every_rule_that_blocks_says_so_in_the_registry() {
    let blocking = rule::ALL.iter().filter(|rule| rule.blocks()).count();
    let named = rule::ALL
        .iter()
        .filter(|rule| rule.level() == CheckReportFindingLevel::Blocks);
    assert_eq!((blocking, named.count()), (12, 12));
}
