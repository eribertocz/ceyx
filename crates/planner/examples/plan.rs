//! The plan of each call it is given, for the check that Menura accepts every query the planner
//! writes (`conformance/planner/`).
//!
//! Each line of the standard input is an object with `definition`, `request`, `view`, `catalog` (an
//! `accipiter.catalog`) and `session`. For each, one line leaves: an object with `queries`, the bodies
//! of its requests in their order, and `asks`, `answered`, `waiting` or the code of its refusal for
//! each ask.

use std::error::Error;
use std::io::{BufRead, Write};

use ceyx_accipiter_client::{
    Catalog, CatalogIdentity, CatalogItem, CatalogItemKind, PermissionScope,
};
use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, Node, ReadDocument,
    Rejection, canonical_bytes, read_document, read_open_json_object,
};
use ceyx_contracts::generated::{
    Instant, OpeningSession, OpeningSessionKind, read_dashboard, read_panel_request,
    read_view_state,
};
use ceyx_planner::{AskPlan, Plan, PlanInput, PlanQueries, PlannedRequest, QueryPlanner};
use ceyx_text::normalization::is_nfc;

/// What a call lacks.
const INCOMPLETE: &str = "a call has a definition, a request, a view, a catalog and a session";

fn main() -> Result<(), Box<dyn Error>> {
    let planner = QueryPlanner::new();
    let mut output = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines() {
        let call = read_open_json_object(line?.as_bytes(), limits()?)
            .map_err(|rejection| format!("{rejection:?}"))?;
        output.write_all(&canonical_bytes(&planned(&planner, &call)?))?;
        output.write_all(b"\n")?;
    }
    Ok(())
}

/// The limits of a call.
fn limits() -> Result<DocumentLimits, Box<dyn Error>> {
    Ok(DocumentLimits {
        bytes: MaxDocumentBytes::new(16 * 1_024 * 1_024).ok_or("no such limit of bytes")?,
        depth: MaxDepth::new(64).ok_or("no such limit of levels")?,
    })
}

/// The member `name` of `node`.
fn member<'a>(node: &'a Node, name: &str) -> Option<&'a Node> {
    let Node::Object(members) = node else {
        return None;
    };
    let found = members.iter().find(|(member, _)| member == name);
    found.map(|(_, value)| value)
}

/// The text `name` of `node`.
fn text(node: &Node, name: &str) -> Option<String> {
    match member(node, name)? {
        Node::Text(text) => Some(text.clone()),
        _ => None,
    }
}

/// The list `name` of `node`.
fn list<'a>(node: &'a Node, name: &str) -> &'a [Node] {
    match member(node, name) {
        Some(Node::List(items)) => items,
        _ => &[],
    }
}

/// The document `name` of `call`, read as the server reads one of `contract`.
fn read<T>(
    call: &Node,
    name: &str,
    contract: ContractName,
    reader: fn(&ReadDocument) -> Result<T, Rejection>,
) -> Result<T, Box<dyn Error>> {
    let bytes = canonical_bytes(member(call, name).ok_or(INCOMPLETE)?);
    let versions = [ContractVersion::parse("1.0.0").ok_or("no such version")?];
    let document = read_document(&bytes, contract, &versions, limits()?, &is_nfc);
    let read = document.and_then(|document| reader(&document));
    read.map_err(|rejection| format!("{name}: {rejection:?}").into())
}

/// The catalog `node`, an `accipiter.catalog`.
fn catalog(node: &Node) -> Option<Catalog> {
    let item = |kind, node: &Node| {
        Some(CatalogItem {
            kind,
            reference: text(node, "reference")?,
            id: text(node, "id"),
            label: text(node, "label"),
            unit: None,
            as_read: node.clone(),
        })
    };
    let datasets = list(node, "datasets").iter();
    let fields = datasets.flat_map(|dataset| list(dataset, "fields"));
    let fields = fields.map(|node| item(CatalogItemKind::Field, node));
    let metrics = list(node, "metrics").iter();
    let metrics = metrics.map(|node| item(CatalogItemKind::Metric, node));
    Some(Catalog {
        identity: CatalogIdentity {
            version: text(node, "catalog_version")?,
            permissions: PermissionScope::PersonOnly,
        },
        items: fields.chain(metrics).collect::<Option<_>>()?,
        as_read: node.clone(),
    })
}

/// The session `node`, of which a plan reads the moment and the time zone.
fn session(node: &Node) -> Option<OpeningSession> {
    let reference_time = Instant::parse(&text(node, "reference_time")?)?;
    Some(OpeningSession {
        ends_at: reference_time.clone(),
        expiry_shortened: false,
        has_live_tables: false,
        kind: OpeningSessionKind::Current,
        publication: "invented".to_owned(),
        published_at: reference_time.clone(),
        reference_time,
        time_zone: text(node, "time_zone")?,
    })
}

/// What the planner plans for `call`.
fn planned(planner: &QueryPlanner, call: &Node) -> Result<Node, Box<dyn Error>> {
    let definition = read(call, "definition", ContractName::Dashboard, read_dashboard)?;
    let request = read(
        call,
        "request",
        ContractName::PanelRequest,
        read_panel_request,
    )?;
    let view = read(call, "view", ContractName::ViewState, read_view_state)?;
    let catalog = member(call, "catalog")
        .and_then(catalog)
        .ok_or(INCOMPLETE)?;
    let session = member(call, "session")
        .and_then(session)
        .ok_or(INCOMPLETE)?;
    let plan = planner.plan(&PlanInput {
        definition: &definition,
        request: &request,
        view: &view,
        catalog: &catalog,
        session: &session,
        then: None,
    });
    Ok(written(plan))
}

/// The line that says `plan`.
fn written(plan: Plan) -> Node {
    let queries = plan.queries.into_iter().map(|query| match query.request {
        PlannedRequest::Query(query) => query.body,
        PlannedRequest::Values(values) => values.body,
    });
    let asks = plan.asks.iter().map(|ask| {
        Node::Text(match ask {
            AskPlan::Answered { .. } => "answered".to_owned(),
            AskPlan::WaitingForFilter(_) => "waiting".to_owned(),
            AskPlan::Refused(failure) => failure.code_text().to_owned(),
        })
    });
    Node::Object(vec![
        ("asks".to_owned(), Node::List(asks.collect())),
        ("queries".to_owned(), Node::List(queries.collect())),
    ])
}
