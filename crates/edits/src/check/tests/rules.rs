//! Each rule of CON-36.8: a definition that meets its condition and one that does not.

use ceyx_contracts::generated::{
    CheckReportFinding, CheckReportFindingLevel, DashboardDocument, write_dashboard,
};

use super::super::{CheckScope, rule};
use super::{LATER, card, catalog, node_at, of_panels, report_with, told};

/// The filter `f_1` on the region, of `scope`, with the members `more`.
fn filter(scope: &str, more: &str) -> String {
    format!(
        ",\"filters\":[{{\"id\":\"f_1\",\"fields\":[{{\"reference\":\"STORE.REGION\"}}],\
         \"control\":\"list\",\"scope\":{scope}{more}}}]"
    )
}

/// A choice between two metrics with the members `more`.
fn choice(more: &str) -> String {
    let option = |metric: &str| format!("{{\"item\":{{\"reference\":\"{metric}\"}}}}");
    format!(
        ",\"choices\":[{{\"id\":\"c_1\",\"label\":\"Metric\",\"kind\":\"metric\",\"default\":0,\
         \"options\":[{},{}]{more}}}]",
        option("SALES"),
        option("COST")
    )
}

/// The dashboard of one card with the members `more` of its `data`.
fn of_card(more: &str) -> DashboardDocument {
    of_panels(&[("p_1", &card(more))], "")
}

/// The dashboard of one card and the members `more` of the dashboard.
fn beside_card(more: &str) -> DashboardDocument {
    of_panels(&[("p_1", &card(""))], more)
}

/// The dashboard of the one panel of the members `body` and the members `more` of the dashboard.
fn of_one(body: &str, more: &str) -> DashboardDocument {
    of_panels(&[("p_1", body)], more)
}

/// A card whose title is `title` and whose description is `description`, with the members `more`.
fn named_card(title: &str, description: &str, more: &str) -> String {
    card("")
        .replace("\"Sales\"", &format!("\"{title}\""))
        .replace("\"The sales.\"", &format!("\"{description}\""))
        + more
}

/// `count` colors for the members of the region.
fn colors(count: usize) -> String {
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
fn changed(definition: &DashboardDocument, changes: &[(&str, &str)]) -> DashboardDocument {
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
fn found(definition: &DashboardDocument) -> Vec<CheckReportFinding> {
    let catalog = catalog();
    report_with(LATER, definition, CheckScope::Whole, Some(&catalog)).findings
}

/// Checks that `rule` finds `with` at `pointer` with its code, level, stage and rule, no value and no
/// fix, and does not find `without`.
#[track_caller]
fn check(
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
fn told_codes(definition: &DashboardDocument) -> Vec<String> {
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
        let accepted = format!(
            "{card},\"accepted_findings\":[{{\"code\":\"CYX_CHECK_{code}\",\"reason\":\"Known\"}}]"
        );
        of_one(&accepted, "")
    };
    let (unused, used) = (accepted("COLOR_ONLY"), accepted("TITLE_MISSING"));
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
fn con_36_3_case_6_case_17_an_item_gone_from_the_catalog_and_one_renamed() {
    let named = |item: &str| changed(&of_card(""), &[("{\"reference\":\"SALES\"}", item)]);
    let place = "/panels/0/data/places/value/0/metric";
    let gone = named("{\"reference\":\"PAY\"}");
    check(rule::REFERENCE_BROKEN, place, &gone, &of_card(""));
    // Another item that took the name of one that is gone is not it (CON-3.2).
    let other = named("{\"id\":\"m_old\",\"reference\":\"NEW\"}");
    let renamed = named("{\"id\":\"m_new\",\"reference\":\"OLD\"}");
    check(rule::REFERENCE_BROKEN, place, &other, &renamed);
    let same = named("{\"id\":\"m_new\",\"reference\":\"NEW\"}");
    check(rule::REFERENCE_RENAMED, place, &renamed, &same);
    let paths = |from: &str| {
        of_card(&format!(
            ",\"paths\":[{{\"from\":\"{from}\",\"to\":\"STORE\",\"path\":\"direct\"}}]"
        ))
    };
    let place = "/panels/0/data/paths/0/from";
    check(
        rule::REFERENCE_BROKEN,
        place,
        &paths("PAYROLL"),
        &paths("STORE"),
    );
}

#[test]
fn con_36_3_case_17_every_part_that_names_an_item_is_read() {
    let region = "{\"reference\":\"STORE.REGION\"}";
    let whole = beside_card(&format!(
        "{}{}{},\"views\":[{{\"id\":\"v_1\",\"name\":\"Mine\",\"state\":{{\"panels\":{{\"p_1\":\
         {{\"breakdown\":{region}}}}}}}}}],\"default_view\":{{\"panels\":{{\"p_1\":\
         {{\"breakdown\":{region}}}}}}}",
        filter("{\"level\":\"dashboard\"}", ""),
        choice(",\"targets\":[{\"panel\":\"p_1\",\"place\":\"value\",\"position\":0}]"),
        colors(1),
    ));
    let detail = format!("\"detail\":{{\"receives\":[{region}]}},\"id\":\"t_1\"");
    let whole = changed(&whole, &[("\"id\":\"t_1\"", &detail)]);
    let broken = |definition| {
        let findings = found(definition).into_iter();
        let broken = findings.filter(|found| found.code == "CYX_CHECK_REFERENCE_BROKEN");
        broken.map(|found| found.place.pointer).collect::<Vec<_>>()
    };
    assert_eq!(broken(&whole), Vec::<String>::new());
    let report = report_with(LATER, &whole, CheckScope::Whole, None);
    assert_eq!(report.catalog_version, "");
    let mut pointers: Vec<String> = told(&report)
        .into_iter()
        .filter(|(code, _, _)| code == "REFERENCE_BROKEN")
        .map(|(_, _, pointer)| pointer)
        .collect();
    let node = write_dashboard(&whole);
    assert!(
        pointers
            .iter()
            .all(|pointer| node_at(&node, pointer).is_some())
    );
    pointers.sort_unstable();
    assert_eq!(
        pointers,
        [
            "/choices/0/options/0/item",
            "/choices/0/options/1/item",
            "/default_view/panels/p_1/breakdown",
            "/filters/0/fields/0",
            "/look/member_colors/0/field",
            "/panels/0/data/places/value/0/metric",
            "/tabs/0/detail/receives/0",
            "/views/0/state/panels/p_1/breakdown",
        ]
    );
    assert_eq!(report.needs.len(), pointers.len());
}

#[test]
fn con_36_3_case_17_a_target_and_a_constant_in_another_unit() {
    let target = |kind: &str, metric: &str| {
        of_card(&format!(
            ",\"comparisons\":[{{\"id\":\"k_1\",\"kind\":\"{kind}\",\
             \"metric\":{{\"reference\":\"{metric}\"}}}}]"
        ))
    };
    let place = "/panels/0/data/comparisons/0/metric";
    let other = target("target", "UNITS");
    check(
        rule::TARGET_UNIT,
        place,
        &other,
        &target("target", "TARGET"),
    );
    // Neither a comparison that is no target nor a unit the model does not give is another unit.
    check(rule::TARGET_UNIT, place, &other, &target("metric", "UNITS"));
    check(rule::TARGET_UNIT, place, &other, &target("target", "BARE"));
    let reference = |value: &str| {
        of_card(&format!(
            ",\"reference_values\":[{{\"id\":\"r_1\",{value}}}]"
        ))
    };
    let metric = |metric: &str| reference(&format!("\"metric\":{{\"reference\":\"{metric}\"}}"));
    let place = "/panels/0/data/reference_values/0/metric";
    check(rule::TARGET_UNIT, place, &metric("UNITS"), &metric("COST"));
    let constant = |unit: &str| {
        let of = "\"for\":{\"reference\":\"SALES\"}";
        reference(&format!("\"constant\":{{\"value\":\"10\",{of}{unit}}}"))
    };
    let place = "/panels/0/data/reference_values/0/constant/unit";
    let other = constant(",\"unit\":\"USD\"");
    check(
        rule::CONSTANT_UNIT,
        place,
        &other,
        &constant(",\"unit\":\"EUR\""),
    );
    check(rule::CONSTANT_UNIT, place, &other, &constant(""));
}

#[test]
fn con_36_3_case_17_a_link_to_a_library_panel_is_not_available_before_0_15_0() {
    let example =
        include_str!("../../../../../contracts/examples/ceyx.dashboard/sales_overview.json");
    let start = example.find("\"library\"").unwrap();
    assert!(example[start..].contains("\"linked\": true"));
    let mut linked = of_card("");
    let link = ceyx_contracts::generated::DashboardLinkedPanel {
        id: super::id("p_1"),
        library: "/library/finance/margin".to_owned(),
        linked: true,
        title: None,
        version: super::identity(),
    };
    linked.panels = vec![ceyx_contracts::generated::DashboardPanel::LinkedPanel(link)];
    check(
        rule::LIBRARY_PANEL,
        "/panels/0/library",
        &linked,
        &of_card(""),
    );
}

#[test]
fn con_36_5_case_17_a_panel_without_its_words() {
    let whole = of_card("");
    for (rule, title, description, place) in [
        (rule::TITLE_MISSING, "", "The sales.", "/panels/0/title"),
        (
            rule::DESCRIPTION_MISSING,
            "Sales",
            "  ",
            "/panels/0/description",
        ),
    ] {
        let without = of_one(&named_card(title, description, ""), "");
        check(rule, place, &without, &whole);
    }
    let table = of_one("\"type\":\"table\",\"title\":\"Sales\"", "");
    assert_eq!(
        told_codes(&table),
        ["DESIGN_DEFAULTS_OLD"],
        "a table is read as it is"
    );
    let button = |text: &str| {
        of_one(
            &format!("\"type\":\"button\",\"text\":\"{text}\",\"action\":\"export\""),
            "",
        )
    };
    check(
        rule::BUTTON_TEXT,
        "/panels/0/text",
        &button(""),
        &button("Export"),
    );
}

#[test]
fn con_36_5_case_11_case_17_an_image_without_description() {
    let images = format!(
        ",\"images\":[{{\"id\":\"i_1\",\"hash\":\"sha256:{}\",\"media_type\":\"image/png\",\
         \"width\":1,\"height\":1}}]",
        "ab".repeat(32)
    );
    let image = |more: &str| {
        of_one(
            &format!("\"type\":\"image\",\"image\":\"i_1\",{more}"),
            &images,
        )
    };
    let without = image("\"description\":\"\"");
    let place = "/panels/0/description";
    check(
        rule::IMAGE_DESCRIPTION,
        place,
        &without,
        &image("\"description\":\"A logo\""),
    );
    check(
        rule::IMAGE_DESCRIPTION,
        place,
        &without,
        &image("\"decorative\":true"),
    );
}

#[test]
fn con_36_5_case_12_case_17_color_as_the_only_sign_and_too_many_colors() {
    let format = |sign: &str| {
        let rule = format!(
            "{{\"on\":\"value\",\"item\":{{\"place\":\"value\"}},\"from\":\"1\",\
             \"status\":\"good\",\"slot\":\"good\"{sign}}}"
        );
        let look = format!(",\"look\":{{\"format_rules\":[{rule}]}}");
        of_one(&named_card("Sales", "The sales.", &look), "")
    };
    let place = "/panels/0/look/format_rules/0";
    for sign in [",\"icon\":\"check\"", ",\"text\":\"On target\""] {
        check(rule::COLOR_ONLY, place, &format(""), &format(sign));
    }
    let (nine, eight) = (beside_card(&colors(9)), beside_card(&colors(8)));
    check(rule::MEMBER_COLORS, "/look/member_colors/0", &nine, &eight);
}

#[test]
fn con_36_5_case_17_headings_that_skip_a_level() {
    let text = |levels: &[u8]| {
        let heading = |level| {
            format!("{{\"type\":\"heading\",\"level\":{level},\"runs\":[{{\"text\":\"A\"}}]}}")
        };
        let blocks: Vec<String> = levels.iter().map(heading).collect();
        of_one(
            &format!("\"type\":\"text\",\"blocks\":[{}]", blocks.join(",")),
            "",
        )
    };
    let place = "/panels/0/blocks/1/level";
    check(
        rule::HEADING_ORDER,
        place,
        &text(&[2, 4]),
        &text(&[2, 3, 4, 2, 3]),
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
