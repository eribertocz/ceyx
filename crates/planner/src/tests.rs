//! The plans of invented dashboards over an invented model.

mod card;
mod chart;
mod clauses;
mod days;
mod fixtures;
mod members;
mod order;
mod places;
mod property;
mod scope;

use ceyx_accipiter_client::{
    Catalog, CatalogIdentity, CatalogItem, CatalogItemKind, PermissionScope, ResultFormat,
};
use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, Node, ReadDocument,
    Rejection, canonical_bytes, read_document, read_json_object,
};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    DashboardDocument, Instant, OpeningSession, OpeningSessionKind, PanelRequestDocument,
    ViewStateDocument, read_dashboard, read_panel_request, read_view_state,
};

use crate::nodes::{member, text};
use crate::{
    AnswerPart, AskPlan, CalculationAsked, Plan, PlanInput, PlanQueries, PlannedRequest,
    QueryPlanner,
};

/// The metrics of the model: name, label, type, unit and the datasets they reach.
const METRICS: [(&str, &str, &str, &str, &str); 8] = [
    ("NET", "Net sales", DECIMAL, "EUR", ALL),
    ("COST", "Cost", DECIMAL, "EUR", ALL),
    (
        "ORDERS",
        "Orders",
        r#"{"kind":"integer","bits":64,"signed":true}"#,
        "",
        ALL,
    ),
    ("MARGIN", "Margin", DECIMAL, "%", ALL),
    ("RATE", "Rate", r#"{"kind":"float","bits":64}"#, "EUR", ALL),
    ("DOLLARS", "Dollars", DECIMAL, "USD", ALL),
    ("NET_TO_DATE", "", DECIMAL, "EUR", ALL),
    ("STOCK", "Stock", DECIMAL, "EUR", r#"["STORES"]"#),
];

/// A decimal type.
const DECIMAL: &str = r#"{"kind":"decimal","precision":18,"scale":2}"#;

/// Every dataset a sale reaches.
const ALL: &str = r#"["PRODUCTS","SALES","STORES"]"#;

/// The fields of the model: name, label and type.
const FIELDS: [(&str, &str, &str); 11] = [
    ("SALES.DAY", "Day", r#"{"kind":"date"}"#),
    ("SALES.SHIPPED", "Shipped", r#"{"kind":"date"}"#),
    (
        "SALES.PAID_AT",
        "Paid at",
        r#"{"kind":"timestamp","precision":"us","with_time_zone":true}"#,
    ),
    (
        "SALES.NOTED_AT",
        "Noted at",
        r#"{"kind":"timestamp","precision":"us","with_time_zone":false}"#,
    ),
    ("SALES.CHANNEL", "Channel", r#"{"kind":"text"}"#),
    ("SALES.PRICE", "Price", DECIMAL),
    ("SALES.IS_GIFT", "Gift", r#"{"kind":"boolean"}"#),
    (
        "SALES.TAGS",
        "Tags",
        r#"{"kind":"list","element":{"kind":"text"}}"#,
    ),
    ("STORES.REGION", "Region", r#"{"kind":"text"}"#),
    ("STORES.NAME", "Store", r#"{"kind":"text"}"#),
    ("PRODUCTS.NAME", "Product", r#"{"kind":"text"}"#),
];

/// The limits of the documents of these tests.
fn limits() -> DocumentLimits {
    DocumentLimits {
        bytes: MaxDocumentBytes::new(4 * 1024 * 1024).unwrap(),
        depth: MaxDepth::new(32).unwrap(),
    }
}

/// The document `text` of `contract`, read by `reader`.
fn read<T>(
    text: &str,
    contract: ContractName,
    reader: fn(&ReadDocument) -> Result<T, Rejection>,
) -> T {
    let versions = [ContractVersion::parse("1.0.0").unwrap()];
    let document = read_document(text.as_bytes(), contract, &versions, limits(), &|_| true);
    reader(&document.unwrap_or_else(|rejection| panic!("{rejection:?}\n{text}")))
        .unwrap_or_else(|rejection| panic!("{rejection:?}\n{text}"))
}

/// The object `text` writes.
fn node(text: &str) -> Node {
    read_json_object(text.as_bytes(), limits()).unwrap()
}

/// The catalog of a person who sees the whole model.
fn catalog() -> Catalog {
    let given = |text: &str| Some(text.to_owned()).filter(|text| !text.is_empty());
    let metrics = METRICS
        .iter()
        .map(|(name, label, logical, unit, reached)| CatalogItem {
            kind: CatalogItemKind::Metric,
            reference: (*name).to_owned(),
            id: Some(format!("m-{}", name.to_lowercase())),
            label: given(label),
            unit: given(unit),
            as_read: node(&format!(
                r#"{{"type":{logical},"reachable_datasets":{reached}}}"#
            )),
        });
    let fields = FIELDS.iter().map(|(name, label, logical)| CatalogItem {
        kind: CatalogItemKind::Field,
        reference: (*name).to_owned(),
        id: None,
        label: given(label),
        unit: None,
        as_read: node(&format!(r#"{{"type":{logical}}}"#)),
    });
    Catalog {
        identity: CatalogIdentity {
            version: "v1".to_owned(),
            permissions: PermissionScope::PersonOnly,
        },
        items: fields.chain(metrics).collect(),
        as_read: node("{}"),
    }
}

/// A session whose reference time is `now` in `zone`.
fn session(now: &str, zone: &str) -> OpeningSession {
    let instant = Instant::parse(now).unwrap();
    OpeningSession {
        ends_at: instant.clone(),
        expiry_shortened: false,
        has_live_tables: false,
        kind: OpeningSessionKind::Current,
        publication: "p1".to_owned(),
        published_at: instant.clone(),
        reference_time: instant,
        time_zone: zone.to_owned(),
    }
}

/// A call over a dashboard, each of its documents as JSON.
#[derive(Clone)]
struct Call {
    /// The panels, separated by commas.
    panels: String,
    /// The other members of the definition, each after a comma.
    definition: String,
    /// The placements of its only tab, or an empty text for one panel under another.
    placements: String,
    /// The members of the view state, each after a comma.
    view: String,
    /// The asks, separated by commas.
    asks: String,
    /// The screen.
    screen: &'static str,
    /// The reference time of the session.
    now: &'static str,
    /// The time zone of the session.
    zone: &'static str,
    /// Whether it is compared with another moment.
    has_then: bool,
}

/// The ask of the values of the panel `panel`.
fn values(panel: &str) -> String {
    format!(r#"{{"ask":"{panel}","part":"values","panel":"{panel}","sequence":0}}"#)
}

/// A call that asks for the values of each of `panels`, each `(id, type, data)`.
fn call(panels: &[(&str, &str, &str)]) -> Call {
    let panel = |(id, kind, data): &(&str, &str, &str)| {
        format!(
            r#"{{"contract":"ceyx.panel","contract_version":"1.0.0","id":"{id}","type":"{kind}","data":{data}}}"#
        )
    };
    let asks: Vec<String> = panels.iter().map(|(id, ..)| values(id)).collect();
    let written: Vec<String> = panels.iter().map(panel).collect();
    let place = |(row, (id, ..)): (usize, &(&str, &str, &str))| {
        let row = row + 1;
        format!(r#"{{"panel":"{id}","column":1,"columns":6,"row":{row},"rows":1}}"#)
    };
    let placements: Vec<String> = panels.iter().enumerate().map(place).collect();
    Call {
        panels: written.join(","),
        definition: String::new(),
        placements: placements.join(","),
        view: String::new(),
        asks: asks.join(","),
        screen: "computer",
        now: "2026-12-09T10:00:00Z",
        zone: "Europe/Madrid",
        has_then: false,
    }
}

/// The documents of a call.
struct Documents {
    /// The definition.
    definition: DashboardDocument,
    /// The request.
    request: PanelRequestDocument,
    /// The view state.
    view: ViewStateDocument,
    /// The catalog.
    catalog: Catalog,
    /// The session.
    session: OpeningSession,
    /// The session of the moment to compare with.
    then: Option<OpeningSession>,
}

impl Documents {
    /// The input of the plan.
    fn input(&self) -> PlanInput<'_> {
        PlanInput {
            definition: &self.definition,
            request: &self.request,
            view: &self.view,
            catalog: &self.catalog,
            session: &self.session,
            then: self.then.as_ref(),
        }
    }

    /// The plan.
    fn plan(&self) -> Plan {
        QueryPlanner::new().plan(&self.input())
    }
}

impl Call {
    /// Its documents.
    fn documents(&self) -> Documents {
        let Self {
            panels,
            definition,
            placements,
            view,
            asks,
            screen,
            ..
        } = self;
        let identity = format!("sha256:{}", "0".repeat(64));
        let tabs = if definition.contains(r#""tabs""#) {
            String::new()
        } else {
            format!(
                r#","structure":[{{"tab":"t1"}}],"tabs":[{{"id":"t1","name":"One","placements":[{placements}]}}]"#
            )
        };
        let dashboard = format!(
            r#"{{"contract":"ceyx.dashboard","contract_version":"1.0.0","id":"d1","name":"Sales","language":"en","design_defaults":1,"panels":[{panels}]{tabs}{definition}}}"#
        );
        let state = format!(
            r#"{{"contract":"ceyx.view_state","contract_version":"1.0.0","form":"complete","dashboard":"d1","made_on":"{identity}"{view}}}"#
        );
        let request = format!(
            r#"{{"contract":"ceyx.panel_request","contract_version":"1.0.0","open":"o1","dashboard":"d1","version":"{identity}","view":{{"stored":"s1"}},"screen":"{screen}","asks":[{asks}]}}"#
        );
        Documents {
            definition: read(&dashboard, ContractName::Dashboard, read_dashboard),
            request: read(&request, ContractName::PanelRequest, read_panel_request),
            view: read(&state, ContractName::ViewState, read_view_state),
            catalog: catalog(),
            session: session(self.now, self.zone),
            then: self
                .has_then
                .then(|| session("2026-11-09T10:00:00Z", self.zone)),
        }
    }

    /// Its plan.
    fn plan(&self) -> Plan {
        self.documents().plan()
    }

    /// The failure its only ask is refused with.
    fn refused(&self) -> Failure {
        match self.plan().asks.remove(0) {
            AskPlan::Refused(failure) => {
                assert!(self.plan().queries.is_empty());
                failure
            }
            other => panic!("{other:?}"),
        }
    }
}

/// The member `query` of what `plan` asks at `position`, in its canonical form; for the values of a
/// field, its whole body.
fn query_at(plan: &Plan, position: usize) -> String {
    let node = match &plan.queries[position].request {
        PlannedRequest::Query(query) => {
            assert_eq!(text(&query.body, "contract"), Some("accipiter.request"));
            assert_eq!(text(&query.body, "contract_version"), Some("1.0.0"));
            member(&query.body, "query").unwrap()
        }
        PlannedRequest::Values(values) => &values.body,
    };
    String::from_utf8(canonical_bytes(node)).unwrap()
}

/// Every query of `plan`.
fn queries(plan: &Plan) -> Vec<String> {
    (0..plan.queries.len())
        .map(|at| query_at(plan, at))
        .collect()
}

/// The format of the query of `plan` at `position`.
fn format_at(plan: &Plan, position: usize) -> ResultFormat {
    match &plan.queries[position].request {
        PlannedRequest::Query(query) => query.format,
        PlannedRequest::Values(_) => ResultFormat::Json,
    }
}

/// The parts and the calculations of the ask of `plan` at `position`.
fn answered(plan: &Plan, position: usize) -> (&[AnswerPart], &[CalculationAsked]) {
    match &plan.asks[position] {
        AskPlan::Answered {
            parts,
            calculations,
            ..
        } => (parts, calculations),
        other => panic!("{other:?}"),
    }
}

/// Each part of `parts` as `role query: name=place/position, …`.
fn told(parts: &[AnswerPart]) -> Vec<String> {
    let column = |column: &crate::PlannedColumn| {
        let position = column.item.position.get();
        format!("{}={}/{position}", column.name, column.item.place)
    };
    let part = |part: &AnswerPart| {
        let columns: Vec<String> = part.columns.iter().map(column).collect();
        format!(
            "{} {}: {}",
            part.role.as_str(),
            part.query.0,
            columns.join(", ")
        )
    };
    parts.iter().map(part).collect()
}

/// Each of `calculations` as `name = kind(columns)`.
fn calculated(calculations: &[CalculationAsked]) -> Vec<String> {
    let one = |asked: &CalculationAsked| {
        format!(
            "{} = {}({})",
            asked.name,
            asked.kind().as_str(),
            asked.of().join(", ")
        )
    };
    calculations.iter().map(one).collect()
}

/// A query of the extension of Menura with `members`, each before a comma, after `query`.
fn extended(query: &str, members: &str) -> String {
    let after = [r#""order_by""#, r#""paths""#, r#""time_grains""#];
    let found = after.iter().filter_map(|name| members.find(name)).min();
    let (before, after) = members.split_at(found.unwrap_or(members.len()));
    let extension = format!(
        r#""nonportable_extensions":[{{"data":{{{before}"namespace":"menura",{after}"version":1}},"vendor_name":"MENURA"}}]"#
    );
    format!("{{{query},{extension}}}")
}
