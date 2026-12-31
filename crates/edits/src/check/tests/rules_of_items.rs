//! The rules of the stages `catalog` and `accessibility` of CON-36.8: a definition that meets the
//! condition of each and one that does not.

use ceyx_accipiter_client::CatalogItemKind;
use ceyx_contracts::generated::write_dashboard;

use super::super::{CheckScope, rule};
use super::rules::{
    beside_card, changed, check, choice, colors, filter, found, named_card, of_card, of_one,
    told_codes,
};
use super::{LATER, card, catalog, node_at, report_with, told};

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
    // A constant without a unit was typed when the catalog gave none.
    check(
        rule::CONSTANT_UNIT,
        place,
        &constant(""),
        &constant(",\"unit\":\"EUR\""),
    );
}

#[test]
fn con_36_3_con_3_9_case_17_a_bound_of_a_format_rule_in_another_unit() {
    let data = ",\"comparisons\":[{\"id\":\"k_1\",\"kind\":\"target\",\"metric\":{\"reference\":\
                \"TARGET\"}}],\"calculations\":[{\"id\":\"q_1\",\"kind\":\"difference\",\"of\":{\"place\":\
                \"value\"},\"against\":{\"id\":\"k_1\"}},{\"id\":\"q_2\",\"kind\":\"percent_of\",\"of\":\
                {\"place\":\"value\"},\"against\":{\"id\":\"k_1\"}}],\"reference_values\":[{\"id\":\"r_1\",\"metric\":{\"reference\":\
                \"COST\"}},{\"id\":\"r_2\",\"constant\":{\"value\":\"1\",\"unit\":\"EUR\",\"for\":{\"reference\":\
                \"SALES\"}}}]";
    let ruled = |on: &str, item: &str, unit: &str| {
        let body = format!(
            "{},\"look\":{{\"format_rules\":[{{\"on\":\"{on}\",\"item\":{{{item}}},\"from\":\"10\",\
             \"status\":\"good\"{unit}}}]}}",
            card(data)
        );
        of_one(&body, "")
    };
    let (euros, dollars) = (",\"unit\":\"EUR\"", ",\"unit\":\"USD\"");
    let place = "/panels/0/look/format_rules/0/unit";
    for item in [
        "\"place\":\"value\"",
        "\"place\":\"value\",\"position\":0",
        "\"id\":\"k_1\"",
        "\"id\":\"q_1\"",
        "\"id\":\"r_1\"",
        "\"id\":\"r_2\"",
    ] {
        let same = ruled("value", item, euros);
        check(
            rule::CONSTANT_UNIT,
            place,
            &ruled("value", item, dollars),
            &same,
        );
        check(rule::CONSTANT_UNIT, place, &ruled("value", item, ""), &same);
    }
    let other = ruled("value", "\"place\":\"value\"", dollars);
    // A percent has no unit of the model.
    for (on, item) in [
        ("value", "\"id\":\"q_2\""),
        ("change", "\"place\":\"value\""),
    ] {
        check(rule::CONSTANT_UNIT, place, &other, &ruled(on, item, ""));
    }
}

#[test]
fn con_36_3_con_6_10_a_dataset_is_had_by_a_field_of_it_and_not_by_a_metric() {
    let joined = of_card(",\"paths\":[{\"from\":\"STORE\",\"to\":\"STORE\",\"path\":\"own\"}]");
    let broken = |kind| {
        let mut catalog = catalog();
        catalog
            .items
            .retain(|item| item.reference != "STORE.REGION");
        let mut item = crate::tests::item("STORE.SIZE");
        item.kind = kind;
        catalog.items.push(item);
        let report = report_with(LATER, &joined, CheckScope::Whole, Some(&catalog));
        let broken = told(&report).into_iter();
        let broken = broken.filter(|(code, _, _)| code == "REFERENCE_BROKEN");
        (report.publishable, broken.count())
    };
    assert_eq!(broken(CatalogItemKind::Field), (true, 0));
    assert_eq!(broken(CatalogItemKind::Metric), (false, 2));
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
