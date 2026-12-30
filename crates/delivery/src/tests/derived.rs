//! The change summary a person receives (CON-7.5, CON-1.25, CON-16.6).

use ceyx_contracts::document::{ContractName, canonical_bytes};
use ceyx_contracts::generated::{
    ChangeSummaryDocument, DashboardDocument, read_change_summary, write_change_summary,
};

use super::{card, catalog, document, of_panels};
use crate::{Deliver, Delivery, SummaryVersions};

/// The version with a card of `PAY`, one of `SALES` titled `title`, a hidden filter before a seen one
/// labelled `label`, and the color of a member of a hidden field.
fn version(title: &str, label: &str) -> DashboardDocument {
    let filter = |id: &str, reference: &str, label: &str| {
        format!(
            "{{\"id\":\"{id}\",\"label\":\"{label}\",\"fields\":[{{\"reference\":\"{reference}\"}}],\
             \"control\":\"list\",\"scope\":{{\"level\":\"dashboard\"}}}}"
        )
    };
    of_panels(
        &[
            ("p_1", &card("Wages", "PAY")),
            ("p_2", &card(title, "SALES")),
        ],
        &format!(
            ",\"filters\":[{},{}],\"look\":{{\"palette\":\"soft\",\"member_colors\":[{{\"field\":{{\"reference\":\
             \"staff.PAY\"}},\"member\":\"High\",\"slot\":\"category_1\"}}]}}",
            filter("f_1", "staff.PAY", "Pay"),
            filter("f_2", "stores.city", label)
        ),
    )
}

/// The change `kind` with the effect `effect` of the item `item`, with the fields `fields`.
fn change(kind: &str, effect: &str, item: &str, fields: &str) -> String {
    format!(
        "{{\"kind\":\"{kind}\",\"effect\":\"{effect}\",\"item\":{{{item}}},\"fields\":[{fields}]}}"
    )
}

/// The field `pointer` that changed from `before` to `after`.
fn field(pointer: &str, before: &str, after: &str) -> String {
    format!(
        "{{\"pointer\":\"{pointer}\",\"before\":{{\"value\":{before}}},\"after\":{{\"value\":{after}}}}}"
    )
}

/// The summary of `changes`, with the members `more`; its counts are of no change.
fn summary(changes: &[String], more: &str) -> ChangeSummaryDocument {
    let (from, to) = ("ab".repeat(32), "cd".repeat(32));
    let text = format!(
        "{{\"contract\":\"ceyx.change_summary\",\"contract_version\":\"1.0.0\",\"from\":\"sha256:{from}\",\
         \"to\":\"sha256:{to}\",\"changes\":[{}],\"counts\":{{\"by_kind\":{{\"added\":9,\"removed\":9,\
         \"changed\":9,\"moved\":9,\"renamed\":9}},\"by_effect\":{{\"figures\":9,\"look\":9,\"structure\":9,\
         \"behavior\":9}}}}{more}}}",
        changes.join(",")
    );
    read_change_summary(&document(ContractName::ChangeSummary, text.as_bytes())).unwrap()
}

/// What a person whose catalog holds `references` receives of `summary`, as text.
fn received(references: &[&str], summary: ChangeSummaryDocument) -> ChangeSummaryDocument {
    let (from, to) = (version("Sales", "City"), version("Net sales", "Town"));
    let versions = SummaryVersions {
        from: &from,
        to: &to,
        base: Some(&from),
    };
    let received = Delivery.change_summary(Some(&catalog(references)), versions, summary);
    let bytes = canonical_bytes(&write_change_summary(&received));
    let text = String::from_utf8(bytes.clone()).unwrap();
    assert!(
        references.contains(&"PAY") || !text.contains("PAY"),
        "{text}"
    );
    read_change_summary(&document(ContractName::ChangeSummary, &bytes)).unwrap()
}

/// The items of the changes of `summary`, each with whether it has fields.
fn told(summary: &ChangeSummaryDocument) -> Vec<(String, bool)> {
    let changes = summary.changes.iter();
    changes
        .map(|change| {
            let id = change.item.id.as_ref();
            let item = id.map_or(change.item.r#type.as_str(), |id| id.as_str());
            (item.to_owned(), change.fields.is_some())
        })
        .collect()
}

#[test]
fn con_7_5_case_29_the_changes_of_an_emptied_panel_are_one_without_fields() {
    let hidden = "\"type\":\"panel\",\"id\":\"p_1\",\"name\":\"Wages\"";
    let changes = [
        change(
            "moved",
            "structure",
            hidden,
            &field("/tabs/0/placements/0/row", "1", "2"),
        ),
        change(
            "changed",
            "look",
            hidden,
            &field("/panels/0/data/limit/count", "5", "6"),
        ),
        change(
            "changed",
            "figures",
            hidden,
            &field("/panels/0/title", "\"Pay\"", "\"Wages\""),
        ),
    ];
    let seen = received(&["SALES", "stores.city"], summary(&changes, ""));
    assert_eq!(told(&seen), [("p_1".to_owned(), false)]);
    assert_eq!(seen.changes[0].kind.as_str(), "changed");
    assert_eq!(seen.changes[0].effect.as_str(), "figures");
    assert_eq!(seen.counts.by_kind.changed.get(), 1);
    assert_eq!(seen.counts.by_kind.moved.get(), 0);
    assert_eq!(seen.counts.by_effect.figures.get(), 1);
}

/// A change of a hidden filter, of a seen one, of a title, of a look with a hidden color and without
/// anything else, and of a button that clears the hidden filter.
fn changes_around_a_hidden_filter() -> [String; 6] {
    [
        change(
            "renamed",
            "structure",
            "\"type\":\"filter\",\"id\":\"f_1\"",
            &field("/filters/0/label", "\"A\"", "\"B\""),
        ),
        change(
            "renamed",
            "structure",
            "\"type\":\"filter\",\"id\":\"f_2\"",
            &field("/filters/1/label", "\"City\"", "\"Town\""),
        ),
        change(
            "renamed",
            "look",
            "\"type\":\"panel\",\"id\":\"p_2\"",
            &field("/panels/1/title", "\"Sales\"", "\"PAYMENTS\"").replace("PAYMENTS", "Net sales"),
        ),
        change(
            "changed",
            "look",
            "\"type\":\"look\"",
            &format!(
                "{},{}",
                field(
                    "/look/member_colors/0/slot",
                    "\"category_2\"",
                    "\"category_1\""
                ),
                field("/look/palette", "\"soft\"", "\"vivid\"")
            ),
        ),
        change(
            "changed",
            "look",
            "\"type\":\"look\"",
            &field("/look/member_colors/0/slot", "\"a\"", "\"b\""),
        ),
        change(
            "changed",
            "structure",
            "\"type\":\"interactions\"",
            &field(
                "/interactions",
                "{}",
                "{\"button_targets\":[{\"panel\":\"p_2\",\"clear_filters\":[\"f_1\"]}]}",
            ),
        ),
    ]
}

#[test]
fn con_7_5_con_1_25_what_goes_is_not_listed_and_the_rest_says_no_position_of_it() {
    let changes = changes_around_a_hidden_filter();
    let seen = received(&["SALES", "stores.city"], summary(&changes, ""));
    let expected = [("f_2", true), ("p_2", true), ("look", true)];
    assert_eq!(
        told(&seen),
        expected.map(|(item, fields)| (item.to_owned(), fields))
    );
    let pointer = |at: usize| seen.changes[at].fields.as_ref().unwrap()[0].pointer.clone();
    assert_eq!(pointer(0), "/filters/0/label");
    assert_eq!(pointer(1), "/panels/1/title");
    assert_eq!(pointer(2), "/look/palette");
    assert_eq!(seen.counts.by_kind.renamed.get(), 2);
}

#[test]
fn con_7_5_a_change_of_what_a_panel_only_offered_is_told_without_its_field() {
    let long = format!(
        "\"identity\":\"sha256:{}\",\"length\":2001",
        "ef".repeat(32)
    );
    let of_value = |value: &str| {
        let fields = format!("{{\"pointer\":\"/panels/1/behavior\",\"after\":{{{value}}}}}");
        change(
            "changed",
            "behavior",
            "\"type\":\"panel\",\"id\":\"p_2\"",
            &fields,
        )
    };
    for value in [
        "\"value\":{\"drill\":[{\"field\":{\"reference\":\"staff.PAY\"}}]}",
        &long,
    ] {
        let seen = received(&["SALES", "stores.city"], summary(&[of_value(value)], ""));
        assert_eq!(told(&seen), [("p_2".to_owned(), false)], "{value}");
    }
}

#[test]
fn con_7_4_con_7_5_the_conflicts_are_told_as_the_changes() {
    let side = |id: &str, pointer: &str| {
        format!(
            "{{\"item\":{{\"type\":\"panel\",\"id\":\"{id}\"}},\"fields\":[{{\"pointer\":\"{pointer}\",\"theirs\":\
             {{\"value\":\"a\"}},\"mine\":{{\"value\":\"b\"}}}}]}}"
        )
    };
    let conflicts = format!(
        ",\"base\":\"sha256:{}\",\"conflicts\":[{},{},{},{{\"item\":{{\"type\":\"filter\",\"id\":\"f_1\"}}}}]",
        "ef".repeat(32),
        side("p_1", "/panels/0/title"),
        side("p_1", "/panels/0/data"),
        side("p_2", "/panels/1/title")
    );
    let seen = received(&["SALES", "stores.city"], summary(&[], &conflicts));
    let conflicts = seen.conflicts.unwrap();
    let told: Vec<(&str, bool)> = conflicts
        .iter()
        .map(|each| {
            (
                each.item.id.as_ref().unwrap().as_str(),
                each.fields.is_some(),
            )
        })
        .collect();
    assert_eq!(told, [("p_1", false), ("p_2", true)]);
}

#[test]
fn con_7_5_who_may_see_everything_receives_the_summary_as_it_is() {
    let changes = [change(
        "renamed",
        "structure",
        "\"type\":\"filter\",\"id\":\"f_1\"",
        "",
    )];
    let whole = summary(&changes, "");
    let all = ["SALES", "PAY", "stores.city", "staff.PAY"];
    assert_eq!(received(&all, whole.clone()), whole);
}
