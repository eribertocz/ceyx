//! The tests of Delivery: every place of a definition that may name the model, the forms of what a
//! person receives, the documents derived from a definition and the catalogs kept.

mod catalogs;
mod controls;
mod derived;
mod figures;
mod names;
mod offered;
mod places;
mod pointers;
mod report;
mod schema;

use ceyx_accipiter_client::{
    Catalog, CatalogIdentity, CatalogItem, CatalogItemKind, PermissionScope,
};
use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, Node, ReadDocument,
    canonical_bytes, read_document, read_json_object,
};
use ceyx_contracts::generated::{
    DashboardDocument, PanelDocument, read_dashboard, read_panel, write_dashboard,
};

use crate::{Deliver, Delivery};

/// The limits every document of a test is within.
fn limits() -> DocumentLimits {
    DocumentLimits {
        bytes: MaxDocumentBytes::new(2_000_000).unwrap(),
        depth: MaxDepth::new(32).unwrap(),
    }
}

/// `text` as a document of `contract`.
fn document(contract: ContractName, text: &[u8]) -> ReadDocument {
    let version = [ContractVersion::parse("1.0.0").unwrap()];
    read_document(text, contract, &version, limits(), &|_| true).unwrap()
}

/// The tree of the JSON object `text`.
fn tree(text: &str) -> Node {
    read_json_object(text.as_bytes(), limits()).unwrap()
}

/// The dashboard whose members, besides those every one has, are `members`.
fn dashboard(members: &str) -> DashboardDocument {
    let text = format!(
        "{{\"contract\":\"ceyx.dashboard\",\"contract_version\":\"1.0.0\",\"id\":\"d_1\",\
         \"name\":\"Sales\",\"language\":\"en\",\"design_defaults\":1,{members}}}"
    );
    read_dashboard(&document(ContractName::Dashboard, text.as_bytes())).unwrap()
}

/// The dashboard of one tab `t_1` with the panels `panels`, each given by its `id` and the rest of
/// its members, one placement each, and the members `more` of the dashboard.
fn of_panels(panels: &[(&str, &str)], more: &str) -> DashboardDocument {
    let placements: Vec<String> = panels.iter().map(|(id, _)| placement(id, "")).collect();
    let bodies: Vec<String> = panels.iter().map(|(id, body)| panel(id, body)).collect();
    dashboard(&format!(
        "\"structure\":[{{\"tab\":\"t_1\"}}],\"tabs\":[{{\"id\":\"t_1\",\"name\":\"One\",\
         \"placements\":[{}]}}],\"panels\":[{}]{more}",
        placements.join(","),
        bodies.join(",")
    ))
}

/// The placement of the panel `id`, with the members `more`.
fn placement(id: &str, more: &str) -> String {
    format!("{{\"panel\":\"{id}\",\"column\":1,\"columns\":4,\"row\":1,\"rows\":4{more}}}")
}

/// The panel `id` with the members `body`.
fn panel(id: &str, body: &str) -> String {
    format!("{{\"contract\":\"ceyx.panel\",\"contract_version\":\"1.0.0\",\"id\":\"{id}\",{body}}}")
}

/// The members of a card titled `title` that shows the metric `metric`.
fn card(title: &str, metric: &str) -> String {
    format!(
        "\"type\":\"kpi\",\"title\":\"{title}\",\"data\":{}",
        value_of(metric)
    )
}

/// The `data` whose one figure is the metric `metric`.
fn value_of(metric: &str) -> String {
    format!("{{\"places\":{{\"value\":[{{\"metric\":{{\"reference\":\"{metric}\"}}}}]}}}}")
}

/// The item `reference` of a catalog, without `id`: a field when its name has a dataset.
fn item(reference: &str) -> CatalogItem {
    CatalogItem {
        kind: if reference.contains('.') {
            CatalogItemKind::Field
        } else {
            CatalogItemKind::Metric
        },
        reference: reference.to_owned(),
        id: None,
        label: None,
        unit: None,
        as_read: Node::Object(Vec::new()),
    }
}

/// The catalog that holds `items`.
fn catalog_of(items: Vec<CatalogItem>) -> Catalog {
    Catalog {
        identity: CatalogIdentity {
            version: "acc-cat1:4f2a".to_owned(),
            permissions: PermissionScope::Fingerprint("all".to_owned()),
        },
        items,
        as_read: Node::Object(Vec::new()),
    }
}

/// The catalog that holds the items `references`.
fn catalog(references: &[&str]) -> Catalog {
    catalog_of(references.iter().map(|reference| item(reference)).collect())
}

/// What a person whose catalog holds `references` receives of `definition`, which every test finds
/// valid and without the name `PAY`.
fn received(references: &[&str], definition: &DashboardDocument) -> DashboardDocument {
    let received = Delivery.dashboard(Some(&catalog(references)), definition.clone());
    let bytes = canonical_bytes(&write_dashboard(&received));
    let text = String::from_utf8(bytes.clone()).unwrap();
    assert!(!text.contains("PAY"), "{text}");
    read_dashboard(&document(ContractName::Dashboard, &bytes)).unwrap()
}

/// `definition` as text, in canonical form.
fn text_of(definition: &DashboardDocument) -> String {
    String::from_utf8(canonical_bytes(&write_dashboard(definition))).unwrap()
}

/// The tree of the panel `id` of `definition`, if it has it.
fn body(definition: &DashboardDocument, id: &str) -> Option<Node> {
    crate::layout::bodies(definition)
        .find(|panel| panel.id.as_str() == id)
        .map(ceyx_contracts::generated::write_panel)
}

/// Whether the panel `id` of `definition` is there with only what it is.
fn is_emptied(definition: &DashboardDocument, id: &str) -> bool {
    let body = body(definition, id).unwrap();
    let Node::Object(members) = body else {
        return false;
    };
    let mut names: Vec<&str> = members.iter().map(|(name, _)| name.as_str()).collect();
    names.retain(|name| !["title", "subtitle", "description"].contains(name));
    names.sort_unstable();
    names == ["contract", "contract_version", "id", "type"]
        || names == ["blocks", "contract", "contract_version", "id", "type"]
}

/// The library panel of the members `body`.
fn library_panel(body: &str) -> PanelDocument {
    read_panel(&document(
        ContractName::Panel,
        panel("p_1", body).as_bytes(),
    ))
    .unwrap()
}
