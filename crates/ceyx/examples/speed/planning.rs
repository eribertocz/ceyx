//! The plan of a whole dashboard, over a catalog that has what its definition names.

use std::collections::BTreeMap;
use std::error::Error;
use std::hint::black_box;

use ceyx_accipiter_client::{
    Catalog, CatalogIdentity, CatalogItem, CatalogItemKind, PermissionScope,
};
use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, Node, ReadDocument,
    Rejection, read_document,
};
use ceyx_contracts::generated::{
    Instant, OpeningSession, OpeningSessionKind, read_dashboard, read_panel_request,
    read_view_state,
};
use ceyx_planner::{Plan, PlanInput, PlanQueries, QueryPlanner};
use ceyx_text::normalization::is_nfc;

/// Why a definition cannot be planned.
const NOT_PLANNED: &str = "the definition cannot be planned";

/// The members of a catalog item: its kind, and whether it is of dates.
type Kinds = BTreeMap<String, (CatalogItemKind, bool)>;

/// The member `name` of `node`.
fn member<'a>(node: &'a Node, name: &str) -> Option<&'a Node> {
    let Node::Object(members) = node else {
        return None;
    };
    let found = members.iter().find(|(member, _)| member == name);
    found.map(|(_, value)| value)
}

/// The text `name` of `node`.
fn text<'a>(node: &'a Node, name: &str) -> Option<&'a str> {
    match member(node, name)? {
        Node::Text(text) => Some(text),
        _ => None,
    }
}

/// Adds to `found` every metric and field that `node` names: the field of a range of dates or with a
/// level of dates is one of dates.
fn add_names(node: &Node, found: &mut Kinds) {
    match node {
        Node::Object(members) => {
            for (name, value) in members {
                let kind = match name.as_str() {
                    "metric" => Some(CatalogItemKind::Metric),
                    "field" => Some(CatalogItemKind::Field),
                    _ => None,
                };
                if let Some((kind, reference)) = kind.zip(text(value, "reference")) {
                    let is_date = ["from", "date_level", "relative"]
                        .iter()
                        .any(|name| member(node, name).is_some());
                    let entry = found.entry(reference.to_owned()).or_insert((kind, false));
                    entry.1 |= is_date;
                }
                add_names(value, found);
            }
        }
        Node::List(items) => items.iter().for_each(|item| add_names(item, found)),
        _ => {}
    }
}

/// A catalog with what `definition` names.
fn catalog(definition: &Node) -> Catalog {
    let mut found = Kinds::new();
    add_names(definition, &mut found);
    let datasets: Vec<Node> = found
        .keys()
        .filter_map(|reference| reference.split_once('.'))
        .map(|(dataset, _)| Node::Text(dataset.to_owned()))
        .collect();
    let object = |members: Vec<(&str, Node)>| {
        let owned = members.into_iter();
        Node::Object(
            owned
                .map(|(name, value)| (name.to_owned(), value))
                .collect(),
        )
    };
    let item = |(reference, (kind, is_date)): (String, (CatalogItemKind, bool))| {
        let logical = match (kind, is_date) {
            (CatalogItemKind::Metric, _) => "decimal",
            (CatalogItemKind::Field, true) => "date",
            (CatalogItemKind::Field, false) => "text",
        };
        CatalogItem {
            kind,
            label: Some(reference.clone()),
            reference,
            id: None,
            unit: None,
            as_read: object(vec![
                (
                    "type",
                    object(vec![("kind", Node::Text(logical.to_owned()))]),
                ),
                ("reachable_datasets", Node::List(datasets.clone())),
            ]),
        }
    };
    Catalog {
        identity: CatalogIdentity {
            version: "v1".to_owned(),
            permissions: PermissionScope::PersonOnly,
        },
        items: found.into_iter().map(item).collect(),
        as_read: object(Vec::new()),
    }
}

/// The document `text` of `contract`.
fn read<T>(
    text: &str,
    contract: ContractName,
    reader: fn(&ReadDocument) -> Result<T, Rejection>,
) -> Option<T> {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(256 * 1_024)?,
        depth: MaxDepth::new(16)?,
    };
    let versions = [ContractVersion::parse("1.0.0")?];
    let document = read_document(text.as_bytes(), contract, &versions, limits, &is_nfc);
    reader(&document.ok()?).ok()
}

/// The session: today is after the range of the fixtures.
fn session() -> Option<OpeningSession> {
    let instant = Instant::parse("2026-07-15T12:00:00Z")?;
    Some(OpeningSession {
        ends_at: instant.clone(),
        expiry_shortened: false,
        has_live_tables: false,
        kind: OpeningSessionKind::Current,
        publication: "p1".to_owned(),
        published_at: instant.clone(),
        reference_time: instant,
        time_zone: "Europe/Madrid".to_owned(),
    })
}

/// Plans the values of every panel of the definition `document`, once.
pub fn run(document: &ReadDocument) -> Result<(), Box<dyn Error>> {
    let definition = read_dashboard(document).map_err(|_| NOT_PLANNED)?;
    let Some(Node::List(panels)) = member(document.tree(), "panels") else {
        return Err(NOT_PLANNED.into());
    };
    let ids = panels.iter().filter_map(|panel| text(panel, "id"));
    let asks: Vec<String> = ids
        .map(|id| format!(r#"{{"ask":"{id}","part":"values","panel":"{id}","sequence":0}}"#))
        .collect();
    let version = format!("sha256:{}", "0".repeat(64));
    let dashboard = definition.id.as_str();
    let request = format!(
        r#"{{"contract":"ceyx.panel_request","contract_version":"1.0.0","open":"o1","dashboard":"{dashboard}","version":"{version}","view":{{"stored":"s1"}},"screen":"computer","asks":[{}]}}"#,
        asks.join(",")
    );
    let view = format!(
        r#"{{"contract":"ceyx.view_state","contract_version":"1.0.0","form":"complete","dashboard":"{dashboard}","made_on":"{version}"}}"#
    );
    let request = read(&request, ContractName::PanelRequest, read_panel_request);
    let view = read(&view, ContractName::ViewState, read_view_state);
    let catalog = catalog(document.tree());
    let input = PlanInput {
        definition: &definition,
        request: &request.ok_or(NOT_PLANNED)?,
        view: &view.ok_or(NOT_PLANNED)?,
        catalog: &catalog,
        session: &session().ok_or(NOT_PLANNED)?,
        then: None,
    };
    let planner = QueryPlanner::new();
    let plan = black_box(counted_plan(&planner, black_box(&input)));
    if plan.queries.is_empty() {
        return Err(NOT_PLANNED.into());
    }
    Ok(())
}

/// The plan of `input`: what is counted, never put inside its caller.
#[inline(never)]
fn counted_plan(planner: &QueryPlanner, input: &PlanInput<'_>) -> Plan {
    planner.plan(input)
}
