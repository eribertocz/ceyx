//! What decides the figures of a panel empties it (ROL-4.1, ROL-4.2, ROL-2.1, SGN-6.4).

use ceyx_contracts::document::canonical_bytes;
use ceyx_contracts::generated::write_panel;

use super::{
    body, card, catalog_of, is_emptied, item, library_panel, of_panels, received, text_of, value_of,
};
use crate::tree::{member, text};
use crate::{Deliver, Delivery};

#[test]
fn rol_4_1_rol_4_2_an_emptied_panel_keeps_what_it_is_and_the_texts_of_its_author() {
    let hidden = "\"type\":\"kpi\",\"title\":\"Wages\",\"subtitle\":\"All\",\"description\":\"Each month\",\
                  \"data\":{\"places\":{\"value\":[{\"metric\":{\"reference\":\"PAY\"},\"label\":\"PAY\"}]}},\
                  \"look\":{\"empty_text\":\"Nobody\"},\
                  \"accepted_findings\":[{\"code\":\"CYX_CHECK_BUTTON_TEXT\",\"reason\":\"PAY\"}]";
    let definition = of_panels(&[("p_1", hidden), ("p_2", &card("Sales", "SALES"))], "");
    let seen = received(&["SALES"], &definition);

    assert!(is_emptied(&seen, "p_1"));
    let first = body(&seen, "p_1").unwrap();
    assert_eq!(text(&first, "title"), Some("Wages"));
    assert_eq!(text(&first, "subtitle"), Some("All"));
    assert_eq!(text(&first, "description"), Some("Each month"));
    assert_eq!(body(&seen, "p_2"), body(&definition, "p_2"));
    assert_eq!(seen.tabs, definition.tabs, "it stays in its place");
}

#[test]
fn rol_4_1_a_panel_without_title_does_not_say_its_first_metric() {
    let untitled = format!("\"type\":\"kpi\",\"data\":{}", value_of("PAY"));
    let seen = received(&[], &of_panels(&[("p_1", &untitled)], ""));
    assert!(is_emptied(&seen, "p_1"));
    assert!(member(&body(&seen, "p_1").unwrap(), "title").is_none());
}

#[test]
fn rol_4_1_a_text_with_a_live_value_that_is_hidden_has_no_blocks() {
    let live = "\"type\":\"text\",\"blocks\":[{\"type\":\"paragraph\",\"runs\":[{\"text\":\"We paid \"},\
                {\"value\":{\"metric\":{\"reference\":\"PAY\"}}}]}]";
    let link = "\"type\":\"text\",\"blocks\":[{\"type\":\"paragraph\",\"runs\":[{\"text\":\"See\",\
                \"link\":{\"reference\":\"ceyx:dashboard:d_2\"}}]}]";
    let definition = of_panels(&[("p_1", live), ("p_2", link)], "");
    let seen = received(&[], &definition);
    assert!(is_emptied(&seen, "p_1"));
    assert_eq!(
        body(&seen, "p_2"),
        body(&definition, "p_2"),
        "the reference of a link names no item of the model"
    );
}

#[test]
fn rol_4_1_a_path_through_a_dataset_the_person_has_no_field_of_empties_the_panel() {
    let with_path = "\"type\":\"kpi\",\"data\":{\"places\":{\"value\":[{\"metric\":{\"reference\":\"SALES\"}}]},\
                     \"paths\":[{\"from\":\"stores\",\"to\":\"people\",\"path\":\"manager\"}]}";
    let definition = of_panels(&[("p_1", with_path)], "");
    let seen = received(&["SALES", "stores.city"], &definition);
    assert!(is_emptied(&seen, "p_1"));
    let whole = received(&["SALES", "stores.city", "people.name"], &definition);
    assert_eq!(text_of(&whole), text_of(&definition));
}

#[test]
fn rol_4_1_pri_6_without_a_catalog_every_figure_is_hidden() {
    let definition = of_panels(&[("p_1", &card("Wages", "PAY"))], "");
    let seen = Delivery.dashboard(None, definition.clone());
    assert!(is_emptied(&seen, "p_1"));
    assert_eq!(text_of(&seen), text_of(&received(&[], &definition)));
}

#[test]
fn rol_2_1_sgn_6_4_adm_1_1_only_the_catalog_decides_what_is_received() {
    // Delivery takes no role: an administrator and a reader of the same catalog receive the same
    // bytes, and each of two administrators what their own permissions give.
    let definition = of_panels(
        &[
            ("p_1", &card("Costs", "COST")),
            ("p_2", &card("Sales", "SALES")),
        ],
        "",
    );
    let one = received(&["SALES"], &definition);
    let other = received(&["COST"], &definition);
    assert!(is_emptied(&one, "p_1") && !is_emptied(&one, "p_2"));
    assert!(!is_emptied(&other, "p_1") && is_emptied(&other, "p_2"));
}

#[test]
fn rol_4_1_con_3_2_an_item_is_the_one_of_its_id_whatever_its_name() {
    let named = |reference: &str, id: &str| {
        let mut item = item(reference);
        item.id = Some(id.to_owned());
        item
    };
    let catalog = catalog_of(vec![named("SALES", "m_2"), named("NET_COST", "m_3")]);
    let sees = |reference: &str, id: Option<&str>| Delivery.may_see(Some(&catalog), reference, id);
    assert!(sees("SALES", None));
    assert!(sees("COST", Some("m_3")), "renamed in the model");
    assert!(
        !sees("SALES", Some("m_1")),
        "another item took the name of a hidden one"
    );
    assert!(!Delivery.may_see(None, "SALES", None));
}

#[test]
fn rol_4_1_a_library_panel_is_emptied_as_one_of_a_dashboard() {
    let panel = library_panel(&card("Wages", "PAY"));
    let seen = Delivery.panel(None, panel.clone());
    let text = String::from_utf8(canonical_bytes(&write_panel(&seen))).unwrap();
    assert_eq!(
        text,
        "{\"contract\":\"ceyx.panel\",\"contract_version\":\"1.0.0\",\"id\":\"p_1\",\
         \"title\":\"Wages\",\"type\":\"kpi\"}"
    );
    let whole = Delivery.panel(Some(&super::catalog(&["PAY"])), panel.clone());
    assert_eq!(whole, panel);
}

#[test]
fn dsg_9_3_case_31_the_texts_of_the_author_are_those_written_whatever_the_catalog_says() {
    let mut definition = of_panels(&[("p_1", &card("Ventas netas", "SALES"))], "");
    definition.language = ceyx_contracts::generated::Language::parse("es").unwrap();
    for label in ["Net sales", "Ventas"] {
        let mut sales = item("SALES");
        sales.label = Some(label.to_owned());
        let seen = Delivery.dashboard(Some(&catalog_of(vec![sales])), definition.clone());
        assert_eq!(text_of(&seen), text_of(&definition));
    }
}
