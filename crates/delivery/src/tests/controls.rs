//! The filters, the choices, the views, the buttons and the conditions that name something the person
//! may not see (ROL-4.1, CON-1.14, CON-2.8).

use ceyx_contracts::document::Identifier;
use ceyx_contracts::generated::DashboardDocument;

use super::{
    body, card, dashboard, is_emptied, of_panels, panel, placement, received, text_of, value_of,
};

/// A filter `id` by the field `reference`, in the scope `scope`, with the members `more`.
fn filter(id: &str, reference: &str, scope: &str, more: &str) -> String {
    format!(
        "{{\"id\":\"{id}\",\"fields\":[{{\"reference\":\"{reference}\"}}],\"control\":\"list\",\
         \"scope\":{scope}{more}}}"
    )
}

/// The scope of the whole dashboard.
const EVERYWHERE: &str = "{\"level\":\"dashboard\"}";

/// The members `filters` and `default_view`, with one filter by a hidden field.
fn filtered(scope: &str, more: &str, view: &str) -> String {
    let hidden = filter("f_1", "staff.PAY", scope, more);
    format!(",\"filters\":[{hidden}],\"default_view\":{{\"filters\":{{{view}}}}}")
}

/// Two cards of `SALES` with the members `more`.
fn two_cards(more: &str) -> DashboardDocument {
    let sales = card("Sales", "SALES");
    of_panels(&[("p_1", &sales), ("p_2", &sales)], more)
}

/// The values of a filter: `North`.
const NORTH: &str = "{\"form\":\"values\",\"values\":[\"North\"]}";

#[test]
fn rol_4_1_a_hidden_filter_goes_and_the_figures_it_did_not_change_stay() {
    let seen = received(&["SALES"], &two_cards(&filtered(EVERYWHERE, "", "")));
    assert!(seen.filters.is_none());
    assert!(!is_emptied(&seen, "p_1"));
    let all = filtered(EVERYWHERE, "", "\"f_1\":{\"form\":\"all\"}");
    let seen = received(&["SALES"], &two_cards(&all));
    assert!(!is_emptied(&seen, "p_1") && seen.default_view.is_none());
}

#[test]
fn rol_4_1_pri_1_the_figures_a_hidden_filter_decided_go_with_it() {
    let valued = format!("\"f_1\":{NORTH}");
    for members in [
        filtered(EVERYWHERE, ",\"required\":true", ""),
        filtered(EVERYWHERE, "", &valued),
        filtered(EVERYWHERE, ",\"locked\":true", &valued),
    ] {
        let seen = received(&["SALES"], &two_cards(&members));
        assert!(is_emptied(&seen, "p_1") && is_emptied(&seen, "p_2"));
        assert!(!text_of(&seen).contains("f_1"));
    }
}

#[test]
fn rol_4_1_con_2_16_only_the_panels_in_the_scope_lose_their_figures() {
    let required = ",\"required\":true";
    let of_first = [
        "{\"level\":\"panel\",\"target\":\"p_1\"}",
        "{\"level\":\"tab\",\"target\":\"t_1\",\"remove\":[\"p_2\"]}",
        "{\"level\":\"dashboard\",\"remove\":[\"p_2\"]}",
    ];
    for scope in of_first {
        let seen = received(&["SALES"], &two_cards(&filtered(scope, required, "")));
        assert!(
            is_emptied(&seen, "p_1") && !is_emptied(&seen, "p_2"),
            "{scope}"
        );
    }
    let both = "{\"level\":\"panel\",\"target\":\"p_1\",\"add\":[\"p_2\"]}";
    let seen = received(&["SALES"], &two_cards(&filtered(both, required, "")));
    assert!(is_emptied(&seen, "p_1") && is_emptied(&seen, "p_2"));
}

#[test]
fn rol_4_1_con_2_16_a_filter_of_a_tab_group_reaches_the_live_texts_and_the_containers_of_its_tabs()
{
    let container = format!(
        "\"type\":\"container_plain\",\"placements\":[{}]",
        placement("p_2", "")
    );
    let live = "\"type\":\"text\",\"blocks\":[{\"type\":\"list\",\"items\":[{\"runs\":[{\"value\":\
                {\"metric\":{\"reference\":\"SALES\"}}}]}]}]";
    let still =
        "\"type\":\"text\",\"blocks\":[{\"type\":\"paragraph\",\"runs\":[{\"text\":\"Hello\"}]}]";
    let sales = card("Sales", "SALES");
    let definition = dashboard(&format!(
        "\"structure\":[{{\"tab\":\"t_1\"}},{{\"tab_group\":{{\"id\":\"g_1\",\"name\":\"More\",\"children\":\
         [{{\"tab\":\"t_2\"}}]}}}}],\"tabs\":[{{\"id\":\"t_1\",\"name\":\"One\",\"placements\":[{}]}},\
         {{\"id\":\"t_2\",\"name\":\"Two\",\"placements\":[{},{},{}]}}],\"panels\":[{},{},{},{},{}],\
         \"filters\":[{}]",
        placement("p_1", ""),
        placement("c_1", ""),
        placement("x_1", ""),
        placement("x_2", ""),
        panel("p_1", &sales),
        panel("p_2", &sales),
        panel("c_1", &container),
        panel("x_1", live),
        panel("x_2", still),
        filter(
            "f_1",
            "staff.PAY",
            "{\"level\":\"tab_group\",\"target\":\"g_1\"}",
            ",\"required\":true"
        )
    ));
    let seen = received(&["SALES"], &definition);
    assert!(!is_emptied(&seen, "p_1"));
    assert!(is_emptied(&seen, "p_2") && is_emptied(&seen, "x_1"));
    for asks_nothing in ["c_1", "x_2"] {
        assert_eq!(body(&seen, asks_nothing), body(&definition, asks_nothing));
    }
}

#[test]
fn rol_4_1_a_filter_with_one_hidden_equivalent_goes_whole_and_its_child_stays() {
    let filters = format!(
        ",\"filters\":[{{\"id\":\"f_1\",\"fields\":[{{\"reference\":\"stores.city\"}},{{\"reference\":\
         \"staff.PAY\"}}],\"control\":\"list\",\"scope\":{EVERYWHERE}}},{},{{\"id\":\"f_3\",\
         \"parameter\":{{\"reference\":\"PAY\"}},\"control\":\"parameter\",\"scope\":{EVERYWHERE}}}]",
        filter("f_2", "stores.city", EVERYWHERE, ",\"parent\":\"f_1\"")
    );
    let seen = received(&["SALES", "stores.city"], &two_cards(&filters));
    let left = seen.filters.unwrap();
    assert_eq!(left.len(), 1);
    assert_eq!(
        (left[0].id.as_str(), left[0].parent.as_ref()),
        ("f_2", None)
    );
}

#[test]
fn rol_4_1_a_linked_panel_whose_figures_go_stays_as_a_text_without_blocks() {
    let link = |id: &str, title: &str| {
        format!(
            "{{\"id\":\"{id}\",\"library\":\"ceyx:panel:e_1\",\"version\":\"sha256:{}\",\"linked\":true{title}}}",
            "ab".repeat(32)
        )
    };
    let definition = dashboard(&format!(
        "\"structure\":[{{\"tab\":\"t_1\"}}],\"tabs\":[{{\"id\":\"t_1\",\"name\":\"One\",\"placements\":\
         [{},{}]}}],\"panels\":[{},{}],\"filters\":[{}]",
        placement("p_1", ""),
        placement("p_2", ""),
        link("p_1", ",\"title\":\"Margin\""),
        link("p_2", ""),
        filter("f_1", "staff.PAY", EVERYWHERE, ",\"required\":true")
    ));
    let seen = received(&[], &definition);
    assert_eq!(seen.tabs, definition.tabs);
    let text = text_of(&seen);
    assert!(text.contains(
        "{\"blocks\":[],\"contract\":\"ceyx.panel\",\"contract_version\":\"1.0.0\",\"id\":\"p_1\",\
         \"title\":\"Margin\",\"type\":\"text\"}"
    ));
    assert!(is_emptied(&seen, "p_2") && !text.contains("library"));
}

/// The choice `c_1` between `SALES` and `other`, on the value of `p_1`, with `default` in force.
fn choice(other: &str, default: usize) -> String {
    format!(
        ",\"choices\":[{{\"id\":\"c_1\",\"label\":\"Figure\",\"kind\":\"metric\",\"default\":{default},\
         \"options\":[{{\"item\":{{\"reference\":\"SALES\"}}}},{{\"item\":{{\"reference\":\"{other}\"}}}}],\
         \"targets\":[{{\"panel\":\"p_1\",\"place\":\"value\",\"position\":0}}]}}]"
    )
}

#[test]
fn rol_4_1_a_choice_with_a_hidden_option_goes_whole_and_the_panel_keeps_its_own_item() {
    let seen = received(&["SALES"], &two_cards(&choice("PAY", 0)));
    assert!(seen.choices.is_none());
    assert!(!is_emptied(&seen, "p_1"));
}

#[test]
fn rol_4_1_pri_1_a_panel_that_opened_on_another_option_loses_its_figures() {
    let by_default = received(&["SALES"], &two_cards(&choice("PAY", 1)));
    assert!(is_emptied(&by_default, "p_1") && !is_emptied(&by_default, "p_2"));
    let in_view = |position: usize, default: usize| {
        let view = format!(",\"default_view\":{{\"choices\":{{\"c_1\":{position}}}}}");
        received(&["SALES"], &two_cards(&(choice("PAY", default) + &view)))
    };
    let seen = in_view(1, 0);
    assert!(is_emptied(&seen, "p_1") && seen.default_view.is_none());
    assert!(!is_emptied(&in_view(0, 1), "p_1"));
}

#[test]
fn rol_4_1_a_choice_that_acts_on_no_figure_any_more_goes() {
    let hidden = card("Wages", "PAY");
    let sales = card("Sales", "SALES");
    let definition = of_panels(&[("p_1", &hidden), ("p_2", &sales)], &choice("COST", 0));
    assert!(received(&["SALES", "COST"], &definition).choices.is_none());
}

#[test]
fn rol_4_1_a_view_and_a_button_that_set_what_goes_leave_with_it() {
    let button = "\"type\":\"button\",\"text\":\"North\",\"action\":\"set_filters\"";
    let sales = card("Sales", "SALES");
    let more = format!(
        ",\"filters\":[{},{}],\"views\":[{{\"id\":\"v_1\",\"name\":\"North\",\"state\":{{\"filters\":{{\
         \"f_1\":{NORTH}}}}}}},{{\"id\":\"v_2\",\"name\":\"City\",\"state\":{{\"filters\":{{\"f_2\":{NORTH}}}}}}},\
         {{\"id\":\"v_3\",\"name\":\"By pay\",\"state\":{{\"panels\":{{\"p_1\":{{\"breakdown\":{{\"reference\":\
         \"staff.PAY\"}}}}}}}}}}],\"interactions\":{{\"button_targets\":[{{\"panel\":\"b_1\",\"view\":\"v_1\"}},\
         {{\"panel\":\"b_2\",\"set_filters\":{{\"f_2\":{NORTH}}}}},{{\"panel\":\"b_3\",\"clear_filters\":[\"f_1\"]}}]}},\
         \"accepted_findings\":[{{\"item\":\"v_1\",\"code\":\"CYX_CHECK_BUTTON_TEXT\",\"reason\":\"Known\"}},\
         {{\"code\":\"CYX_CHECK_BUTTON_TEXT\",\"reason\":\"Known\"}}]",
        filter("f_1", "staff.PAY", EVERYWHERE, ""),
        filter("f_2", "stores.city", EVERYWHERE, "")
    );
    let panels = [
        ("p_1", &*sales),
        ("b_1", button),
        ("b_2", button),
        ("b_3", button),
    ];
    let seen = received(&["SALES", "stores.city"], &of_panels(&panels, &more));
    let views = seen.views.as_ref().unwrap().iter();
    assert_eq!(
        views.map(|view| view.id.as_str()).collect::<Vec<_>>(),
        ["v_2"]
    );
    let left = seen.panels.iter().map(crate::layout::id_of);
    assert_eq!(
        left.map(Identifier::as_str).collect::<Vec<_>>(),
        ["p_1", "b_2"]
    );
    let placed = seen.tabs[0].placements.as_ref().unwrap().iter();
    assert_eq!(
        placed.map(|each| each.panel.as_str()).collect::<Vec<_>>(),
        ["p_1", "b_2"]
    );
    let targets = seen.interactions.as_ref().unwrap().button_targets.as_ref();
    assert_eq!(targets.unwrap().len(), 1);
    assert_eq!(seen.accepted_findings.unwrap().len(), 1);
}

/// A dashboard of two tabs, the second with the condition `test`, which holds a container of a card
/// with that condition too, over a hidden filter with the value `North`.
fn conditional(test: &str) -> DashboardDocument {
    let condition = format!(",\"visible_when\":[{test},{{\"screen_is\":\"phone\"}}]");
    let container = format!(
        "\"type\":\"container_tabs\",\"parts\":[{{\"id\":\"s_1\",\"name\":\"Part\",\"placements\":[{}]}}]",
        placement("p_2", &condition)
    );
    dashboard(&format!(
        "\"structure\":[{{\"tab\":\"t_1\"}},{{\"tab_group\":{{\"id\":\"g_1\",\"name\":\"More\",\"own_tab\":\"t_2\",\
         \"children\":[{{\"tab\":\"t_2\"}}]}}}}],\"tabs\":[{{\"id\":\"t_1\",\"name\":\"One\",\"placements\":[{}],\
         \"screens\":{{\"phone\":{{\"order\":[\"p_1\"]}}}}}},{{\"id\":\"t_2\",\"name\":\"Two\"{condition}}}],\
         \"panels\":[{},{}],\"filters\":[{}],\"default_view\":{{\"tab\":{{\"id\":\"t_2\"}},\"filters\":{{\"f_1\":\
         {NORTH}}}}},\"screen_mode\":{{\"tabs\":[\"t_2\"]}}",
        placement("p_1", ""),
        panel("p_1", &container),
        panel("p_2", &card("Sales", "SALES")),
        filter(
            "f_1",
            "staff.PAY",
            "{\"level\":\"tab\",\"target\":\"t_2\"}",
            ""
        )
    ))
}

#[test]
fn rol_4_1_con_2_7_a_condition_on_what_goes_is_decided_with_the_default_view() {
    for (test, holds) in [
        ("{\"filter_has_value\":\"f_1\"}", true),
        ("{\"filter_has_one_value\":\"f_1\"}", true),
        ("{\"filter_has_no_value\":\"f_1\"}", false),
    ] {
        let seen = received(&["SALES"], &conditional(test));
        let text = text_of(&seen);
        assert!(!text.contains("f_1"), "{text}");
        assert_eq!(seen.tabs.len(), if holds { 2 } else { 1 }, "{test}");
        assert_eq!(text.contains("p_2"), holds);
        assert_eq!(text.contains("t_2"), holds);
        assert_eq!(text.contains("g_1"), holds);
        assert_eq!(
            text.matches("visible_when").count(),
            if holds { 2 } else { 0 }
        );
        assert_eq!(text.matches("screen_is").count(), if holds { 2 } else { 0 });
    }
}

#[test]
fn rol_4_1_con_2_7_a_condition_on_a_choice_that_goes_is_decided_too() {
    for (option, holds) in [(0, true), (1, false)] {
        let condition = format!(
            ",\"visible_when\":[{{\"choice_is\":{{\"choice\":\"c_1\",\"option\":{option}}}}}]"
        );
        let definition = dashboard(&format!(
            "\"structure\":[{{\"tab\":\"t_1\"}}],\"tabs\":[{{\"id\":\"t_1\",\"name\":\"One\",\"placements\":\
             [{},{}],\"screens\":{{\"tablet\":{{\"hidden\":[\"p_2\"]}}}}}}],\"panels\":[{},{}]{}",
            placement("p_1", ""),
            placement("p_2", &condition),
            panel("p_1", &card("Sales", "SALES")),
            panel("p_2", &card("Sales", "SALES")),
            choice("PAY", 0)
        ));
        let seen = received(&["SALES"], &definition);
        let text = text_of(&seen);
        assert_eq!(text.contains("p_2"), holds, "{text}");
        assert!(!text.contains("visible_when") && !text.contains("c_1"));
    }
}

#[test]
fn rol_4_1_the_first_tab_stays_empty_when_no_other_would_be_left() {
    let tab = |id: &str, panel: &str| {
        format!(
            "{{\"id\":\"{id}\",\"name\":\"{id}\",\"placements\":[{}],\"screens\":{{\"phone\":{{\"hidden\":\
             [\"{panel}\"]}}}},\"visible_when\":[{{\"filter_has_value\":\"f_1\"}}]}}",
            placement(panel, "")
        )
    };
    let definition = dashboard(&format!(
        "\"structure\":[{{\"tab_group\":{{\"id\":\"g_1\",\"name\":\"All\",\"children\":[{{\"tab\":\"t_1\"}},\
         {{\"tab\":\"t_2\"}}]}}}}],\"tabs\":[{},{}],\"panels\":[{},{}],\"filters\":[{}]",
        tab("t_1", "p_1"),
        tab("t_2", "p_2"),
        panel("p_1", &card("Sales", "SALES")),
        panel("p_2", &card("Sales", "SALES")),
        filter("f_1", "staff.PAY", EVERYWHERE, "")
    ));
    let seen = received(&["SALES"], &definition);
    assert_eq!(
        text_of(&seen),
        text_of(&dashboard(
            "\"structure\":[{\"tab_group\":{\"id\":\"g_1\",\"name\":\"All\",\"children\":[{\"tab\":\"t_1\"}]}}],\
             \"tabs\":[{\"id\":\"t_1\",\"name\":\"t_1\"}],\"panels\":[]"
        ))
    );
}

#[test]
fn rol_4_1_what_joins_an_emptied_panel_to_others_goes() {
    let sales = card("Sales", "SALES");
    let hidden = format!(
        "\"type\":\"kpi\",\"data\":{},\"behavior\":{{\"drill\":{{\"opens\":\"dashboard\"}}}}",
        value_of("PAY")
    );
    let panels = [("p_1", &*hidden), ("p_2", &sales), ("p_3", &sales)];
    let more = ",\"interactions\":{\"cross_filter_mode\":\"highlight\",\"cross_filter\":[{\"from\":\"p_1\",\"to\":\"p_2\",\
                \"on\":false},{\"from\":\"p_2\",\"to\":\"p_3\",\"on\":false}],\"drill_sets\":[[\"p_1\",\"p_2\"]],\
                \"linked_scales\":[[\"p_1\",\"p_2\",\"p_3\"]],\"drill_targets\":[{\"panel\":\"p_1\",\"dashboard\":\
                \"ceyx:dashboard:d_2\"}]},\"default_view\":{\"panels\":{\"p_1\":{\"as_table\":true},\"p_2\":\
                {\"as_table\":true}}},\
                \"look\":{\"member_colors\":[{\"field\":{\"reference\":\"staff.PAY\"},\"member\":\"High\",\
                \"slot\":\"category_1\"}]}";
    let seen = received(&["SALES"], &of_panels(&panels, more));
    let joined = seen.interactions.unwrap();
    assert_eq!(joined.cross_filter.unwrap().len(), 1);
    assert!(joined.cross_filter_mode.is_some());
    assert!(joined.drill_sets.is_none() && joined.drill_targets.is_none());
    assert_eq!(joined.linked_scales.unwrap()[0].len(), 2);
    assert_eq!(seen.default_view.unwrap().panels.unwrap().len(), 1);
    assert!(seen.look.is_none());
}

#[test]
fn rol_4_1_the_image_of_a_panel_that_goes_is_not_named() {
    let image = |id: &str| {
        format!(
            "{{\"id\":\"{id}\",\"hash\":\"sha256:{}\",\"media_type\":\"image/png\",\"width\":1,\"height\":1}}",
            "ab".repeat(32)
        )
    };
    let shows = |image: &str| {
        format!("\"type\":\"image\",\"image\":\"{image}\",\"description\":\"A picture\"")
    };
    let definition = dashboard(&format!(
        "\"structure\":[{{\"tab\":\"t_1\"}}],\"tabs\":[{{\"id\":\"t_1\",\"name\":\"One\",\"placements\":[{},{}]}}],\
         \"panels\":[{},{}],\"images\":[{},{}],\"filters\":[{}]",
        placement("p_1", ",\"visible_when\":[{\"filter_has_value\":\"f_1\"}]"),
        placement("p_2", ""),
        panel("p_1", &shows("i_1")),
        panel("p_2", &shows("i_2")),
        image("i_1"),
        image("i_2"),
        filter(
            "f_1",
            "staff.PAY",
            EVERYWHERE,
            ",\"sits\":{\"place\":\"panel\",\"panel\":\"p_1\"}"
        )
    ));
    let seen = received(&[], &definition);
    let images = seen.images.unwrap();
    assert_eq!(images.len(), 1);
    assert_eq!(images[0].id.as_str(), "i_2");
}

#[test]
fn rol_4_1_pri_1_a_panel_that_opened_changed_by_a_hidden_item_loses_its_figures() {
    let link = format!(
        "{{\"id\":\"p_2\",\"library\":\"ceyx:panel:e_1\",\"version\":\"sha256:{}\",\"linked\":true}}",
        "ab".repeat(32)
    );
    let areas = |rows: &str| {
        format!(
            "{{\"areas\":{{\"rows\":[{{\"reference\":\"{rows}\"}}],\"columns\":[],\"values\":[]}}}}"
        )
    };
    let breakdown = |field: &str| format!("{{\"breakdown\":{{\"reference\":\"{field}\"}}}}");
    for (changed, is_hidden) in [
        (breakdown("staff.PAY"), true),
        (areas("staff.PAY"), true),
        (breakdown("stores.city"), false),
        (areas("stores.city"), false),
    ] {
        let definition = dashboard(&format!(
            "\"structure\":[{{\"tab\":\"t_1\"}}],\"tabs\":[{{\"id\":\"t_1\",\"name\":\"One\",\"placements\":\
             [{},{},{}]}}],\"panels\":[{},{link},{}],\"default_view\":{{\"panels\":{{\"p_1\":{changed},\
             \"p_2\":{changed}}}}}",
            placement("p_1", ""),
            placement("p_2", ""),
            placement("p_3", ""),
            panel("p_1", &card("Sales", "SALES")),
            panel("p_3", &card("Sales", "SALES"))
        ));
        let seen = received(&["SALES", "stores.city"], &definition);
        assert_eq!(seen.tabs, definition.tabs);
        assert!(!is_emptied(&seen, "p_3"), "{changed}");
        if is_hidden {
            assert!(is_emptied(&seen, "p_1") && is_emptied(&seen, "p_2"));
            assert!(seen.default_view.is_none());
        } else {
            assert_eq!(text_of(&seen), text_of(&definition));
        }
    }
}

#[test]
fn rol_4_1_rol_4_2_case_14_a_dashboard_without_one_metric() {
    let sales = card("Sales", "SALES");
    let drilled = sales.clone()
        + ",\"behavior\":{\"drill\":{\"path\":[{\"field\":{\"reference\":\"staff.PAY\"}}]}}";
    let option = |metric: &str| format!("{{\"item\":{{\"reference\":\"{metric}\"}}}}");
    let more = format!(
        ",\"filters\":[{}],\"choices\":[{{\"id\":\"c_1\",\"label\":\"Figure\",\"kind\":\"metric\",\"default\":0,\
         \"options\":[{},{},{}],\"targets\":[{{\"panel\":\"p_4\",\"place\":\"value\",\"position\":0}}]}}]",
        filter(
            "f_1",
            "staff.PAY",
            "{\"level\":\"panel\",\"target\":\"p_3\"}",
            ",\"required\":true"
        ),
        option("SALES"),
        option("COST"),
        option("PAY")
    );
    let hidden = card("Wages", "PAY");
    let panels = [
        ("p_1", &*hidden),
        ("p_2", &drilled),
        ("p_3", &sales),
        ("p_4", &sales),
    ];
    let definition = of_panels(&panels, &more);
    let seen = received(&["SALES", "COST"], &definition);

    assert!(is_emptied(&seen, "p_1") && is_emptied(&seen, "p_3"));
    assert!(text_of(&seen).contains("\"title\":\"Wages\""));
    let whole = of_panels(&[("p_2", &sales), ("p_4", &sales)], "");
    assert_eq!(body(&seen, "p_2"), body(&whole, "p_2"), "without its drill");
    assert_eq!(body(&seen, "p_4"), body(&whole, "p_4"));
    assert!(seen.filters.is_none() && seen.choices.is_none());
}
