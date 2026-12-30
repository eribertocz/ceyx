//! Every place of a definition that may name the model, taken from the schemas: nothing hidden is
//! received, and what is received does not depend on what was hidden (ROL-4.1, PRI-8, ADM-1.1).

use std::collections::BTreeSet;

use ceyx_contracts::document::{ContractName, canonical_bytes};
use ceyx_contracts::generated::{read_dashboard, read_panel, write_dashboard, write_panel};

use super::schema::{Schemas, Texts};
use super::{catalog, document};
use crate::{Catalog, Deliver, Delivery};

/// The two names hidden in turn: their lengths differ, so that one more byte would be seen.
const HIDDEN: [&str; 2] = ["SECRET", "SECRET_OF_ANOTHER_LENGTH"];

/// The members of the definitions with a text no reader of the schema can tell from a name of the
/// model, each looked at: they hold a text of the author, a value, a name of Ceyx or of a map, or
/// are read by Delivery (`catalog_item`, `path`).
const FREE_TEXTS: &[&str] = &[
    "accepted_finding.reason",
    "boundary_match.boundary_set",
    "boundary_match.property",
    "calculation.label",
    "catalog_item.id",
    "catalog_item.reference",
    "choice_of_date_levels.label",
    "choice_of_date_levels.options.label",
    "choice_of_items.label",
    "choice_of_items.options.label",
    "choice_of_panel_types.label",
    "choice_of_panel_types.options.label",
    "constant.unit",
    "container_part.name",
    "dashboard.description",
    "dashboard.name",
    "empty_item.hint",
    "filter.label",
    "filter.values",
    "format_rule.icon",
    "format_rule.slot",
    "format_rule.text",
    "format_rule.unit",
    "interactions.drill_targets.dashboard",
    "layer.boundary_set",
    "layer.property",
    "link.address",
    "link.reference",
    "linked_panel.library",
    "linked_panel.title",
    "look.empty_text",
    "look.member_colors.member",
    "look.member_colors.slot",
    "look.palette",
    "look.typeface",
    "note.text",
    "note_point.value",
    "panel.description",
    "panel.hint",
    "panel.subtitle",
    "panel.text",
    "panel.title",
    "panel_change.expanded.nodes.path",
    "panel_change.range.from",
    "panel_change.range.to",
    "path.from",
    "path.path",
    "path.to",
    "place_item.label",
    "reference_value.label",
    "run.text",
    "tab.description",
    "tab.name",
    "tab_group.icon",
    "tab_group.name",
    "value_all_except.values",
    "value_at_least.from",
    "value_at_most.to",
    "value_range.from",
    "value_range.to",
    "value_value.value",
    "value_values.values",
    "view.description",
    "view.name",
];

/// What a person of `catalog` receives of the document `bytes` of `contract`, and it whole.
fn received(contract: ContractName, bytes: &[u8], catalog: &Catalog) -> (Vec<u8>, Vec<u8>) {
    let read = document(contract, bytes);
    if contract == ContractName::Panel {
        let whole = read_panel(&read).unwrap();
        let received = Delivery.panel(Some(catalog), whole.clone());
        let bytes = [received, whole].map(|panel| canonical_bytes(&write_panel(&panel)));
        read_panel(&document(contract, &bytes[0])).unwrap();
        let [received, whole] = bytes;
        (received, whole)
    } else {
        let whole = read_dashboard(&read).unwrap();
        let received = Delivery.dashboard(Some(catalog), whole.clone());
        let bytes = [received, whole].map(|each| canonical_bytes(&write_dashboard(&each)));
        read_dashboard(&document(contract, &bytes[0])).unwrap();
        let [received, whole] = bytes;
        (received, whole)
    }
}

/// Every place of the schema `file` of `contract` that names the model says nothing of a name the
/// person may not see; answers how many places there are.
fn every_place_is_silent(contract: ContractName, file: &str) -> usize {
    let schemas = Schemas::new();
    let [first, second] = HIDDEN.map(|name| schemas.naming(schemas.root(file), name, &[]));
    assert_eq!(first.len(), second.len());
    let seen = catalog(&["visible", "visible.field"]);
    let all = catalog(&["visible", "visible.field", HIDDEN[0], "SECRET.field"]);
    for ((place, one), (_, other)) in first.iter().zip(&second) {
        let [one, other] = [one, other].map(canonical_bytes);
        let (silent, whole) = received(contract, &one, &seen);
        let text = String::from_utf8(silent.clone()).unwrap();
        assert!(!text.contains("SECRET"), "{place}: {text}");
        assert_eq!(received(contract, &other, &seen).0, silent, "{place}");
        assert_eq!(received(contract, &one, &all).0, whole, "{place}");
    }
    first.len()
}

#[test]
fn rol_4_1_adm_1_1_no_place_of_a_dashboard_tells_a_name_the_person_may_not_see() {
    let places = every_place_is_silent(ContractName::Dashboard, "ceyx.dashboard.schema.json");
    assert!(places > 500, "{places}");
}

#[test]
fn rol_4_1_no_place_of_a_library_panel_tells_a_name_the_person_may_not_see() {
    let places = every_place_is_silent(ContractName::Panel, "ceyx.panel.schema.json");
    assert!(places > 500, "{places}");
}

#[test]
fn rol_4_1_every_free_text_of_a_definition_was_looked_at() {
    let schemas = Schemas::new();
    let mut found = Texts::default();
    let root = schemas.root("ceyx.dashboard.schema.json");
    schemas.free_texts(root, "dashboard", &mut found);
    // The panels, the looks and the layers of each type are alike: `bar_panel` is a `panel`.
    let of_every_type = |place: &String| {
        let (within, name) = place.split_once('.').unwrap_or((place, ""));
        let kind = ["panel", "look", "layer"].into_iter().find(|kind| {
            let kind = within.strip_suffix(kind);
            kind.is_some_and(|kind| kind.ends_with('_') && kind != "linked_")
        });
        format!("{}.{name}", kind.unwrap_or(within))
    };
    let found: BTreeSet<String> = found.texts.iter().map(of_every_type).collect();
    let found: Vec<&str> = found.iter().map(String::as_str).collect();
    assert_eq!(
        found, FREE_TEXTS,
        "a new text that may name the model has its place in Delivery first"
    );
}
