//! What a panel only offers, or keeps aside, goes without a trace, and the panel stays (ROL-4.1).

use super::{body, dashboard, is_emptied, of_panels, panel, placement, received};
use crate::tree::{items, member, member_at};

/// A card of the metric `SALES` with the members `data` in its data and `more` beside them.
fn offering(data: &str, more: &str) -> String {
    format!(
        "\"type\":\"kpi\",\"data\":{{\"places\":{{\"value\":[{{\"metric\":{{\"reference\":\"SALES\"}}}}]}}{data}}}{more}"
    )
}

/// An item of the field `reference`.
fn field(reference: &str) -> String {
    format!("{{\"field\":{{\"reference\":\"{reference}\"}}}}")
}

#[test]
fn rol_4_1_what_the_reader_may_add_the_drill_and_the_window_go_whole() {
    let more = format!(
        ",\"look\":{{\"options\":{{\"on_click\":\"drill\"}}}},\"behavior\":{{\"drill\":{{\"path\":[{},{}],\
         \"opens\":\"beside\"}},\"detail_window\":{{\"values\":[{{\"reference\":\"PAY\"}}]}}}}",
        field("stores.city"),
        field("staff.PAY")
    );
    let data = ",\"reader_may\":{\"move_fields\":true,\"add_fields\":[{\"reference\":\"staff.PAY\"},\
                {\"reference\":\"stores.city\"}]}";
    let definition = of_panels(&[("p_1", &offering(data, &more))], "");
    let seen = body(&received(&["SALES", "stores.city"], &definition), "p_1").unwrap();

    assert!(member_at(&seen, &["data", "places"]).is_some());
    assert!(member_at(&seen, &["data", "reader_may"]).is_none());
    assert!(member(&seen, "behavior").is_none());
    assert!(
        member(&seen, "look").is_none(),
        "a click that drills would tell that there was a drill"
    );
}

#[test]
fn rol_4_1_what_stays_offered_is_not_touched() {
    let more = format!(
        ",\"look\":{{\"options\":{{\"on_click\":\"open\",\"trend_periods\":6}}}},\
         \"behavior\":{{\"cross_filter\":{{\"sends\":false}},\"drill\":{{\"path\":[{}]}}}}",
        field("staff.PAY")
    );
    let definition = of_panels(&[("p_1", &offering("", &more))], "");
    let seen = body(&received(&["SALES"], &definition), "p_1").unwrap();
    let before = body(&definition, "p_1").unwrap();
    assert_eq!(member(&seen, "look"), member(&before, "look"));
    assert_eq!(
        member_at(&seen, &["behavior", "cross_filter"]),
        member_at(&before, &["behavior", "cross_filter"])
    );
    assert!(member_at(&seen, &["behavior", "drill"]).is_none());
}

#[test]
fn rol_4_1_notes_and_items_set_aside_go_one_by_one() {
    let note = |id: &str, reference: &str| {
        format!(
            "{{\"id\":\"{id}\",\"text\":\"Look\",\"anchor\":{{\"point\":[{{\"field\":{{\"reference\":\
             \"{reference}\"}},\"value\":\"North\"}}]}}}}"
        )
    };
    let aside = format!(
        ",\"unplaced\":[{},{}]",
        field("staff.PAY"),
        field("stores.city")
    );
    let notes = format!(
        ",\"notes\":[{},{}]",
        note("n_1", "staff.PAY"),
        note("n_2", "stores.city")
    );
    let definition = of_panels(&[("p_1", &offering(&aside, &notes))], "");
    let seen = body(&received(&["SALES", "stores.city"], &definition), "p_1").unwrap();
    assert_eq!(items(&seen, "notes").len(), 1);
    assert_eq!(items(member(&seen, "data").unwrap(), "unplaced").len(), 1);
    let without = body(&received(&["SALES"], &definition), "p_1").unwrap();
    assert!(member(&without, "notes").is_none());
    assert!(member_at(&without, &["data", "unplaced"]).is_none());
}

#[test]
fn rol_4_1_the_mark_of_a_cell_is_a_figure_and_empties_its_table() {
    let table = "\"type\":\"table\",\"data\":{\"places\":{\"values\":[{\"metric\":{\"reference\":\"SALES\"}}]}},\
                 \"look\":{\"options\":{\"cell_marks\":[{\"item\":{\"place\":\"values\"},\"mark\":\"trend\",\
                 \"date\":{\"reference\":\"staff.PAY\"}}]}}";
    let seen = received(&["SALES"], &of_panels(&[("p_1", table)], ""));
    assert!(is_emptied(&seen, "p_1"));
}

#[test]
fn rol_4_1_a_drill_into_a_tab_that_goes_is_not_offered() {
    let drill = offering(
        "",
        ",\"behavior\":{\"drill\":{\"path\":[{\"field\":{\"reference\":\"stores.city\"}}],\
         \"opens\":\"detail_tab\"}}",
    );
    let definition = dashboard(&format!(
        "\"structure\":[{{\"tab\":\"t_1\"}}],\"tabs\":[{{\"id\":\"t_1\",\"name\":\"One\",\"placements\":[{}]}},\
         {{\"id\":\"t_2\",\"name\":\"Detail\",\"detail\":{{\"receives\":[{{\"reference\":\"staff.PAY\"}},\
         {{\"reference\":\"stores.city\"}}]}},\"visible_when\":[{{\"filter_has_value\":\"f_1\"}}]}}],\
         \"panels\":[{}],\"filters\":[{{\"id\":\"f_1\",\"fields\":[{{\"reference\":\"staff.PAY\"}}],\
         \"control\":\"list\",\"scope\":{{\"level\":\"tab\",\"target\":\"t_2\"}}}}],\
         \"interactions\":{{\"drill_targets\":[{{\"panel\":\"p_1\",\"tab\":\"t_2\"}}]}}",
        placement("p_1", ""),
        panel("p_1", &drill)
    ));
    let seen = received(&["SALES", "stores.city"], &definition);
    assert_eq!(seen.tabs.len(), 1);
    assert!(seen.interactions.is_none());
    assert!(member(&body(&seen, "p_1").unwrap(), "behavior").is_none());

    let whole = received(&["SALES", "stores.city", "staff.PAY"], &{
        let mut whole = definition.clone();
        whole.tabs[1].visible_when = None;
        whole.tabs[1].detail.as_mut().unwrap().receives.remove(0);
        whole.filters = None;
        whole
    });
    assert!(whole.interactions.is_some());
}
