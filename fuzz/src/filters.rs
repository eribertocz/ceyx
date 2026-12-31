//! What the target of the filters of the planner uses: a card with one filter, the query the planner
//! writes for it, and a reader of the text literals of Menura (Menura E0F-9.3) that shares nothing
//! with the writer.

use ceyx_accipiter_client::{
    Catalog, CatalogIdentity, CatalogItem, CatalogItemKind, PermissionScope,
};
use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, Node, ReadDocument,
    Rejection, read_document, read_json_object,
};
use ceyx_contracts::generated::{
    DashboardDocument, DashboardPanel, Instant, OpeningSession, OpeningSessionKind,
    PanelRequestDocument, ViewStateDocument, read_dashboard, read_panel_request, read_view_state,
};
use ceyx_planner::{PlanInput, PlanQueries, PlannedRequest, QueryPlanner};

/// The operators that take one text (CON-3.23).
pub const OPERATORS: [&str; 6] =
    ["is", "is_not", "one_of", "contains", "starts_with", "ends_with"];

/// The dashboard, whose only filter is put by [`Written::new`].
const DASHBOARD: &str = r#"{"contract":"ceyx.dashboard","contract_version":"1.0.0","id":"d1","name":"D","language":"en","design_defaults":1,"structure":[{"tab":"t1"}],"tabs":[{"id":"t1","name":"T"}],"panels":[{"contract":"ceyx.panel","contract_version":"1.0.0","id":"p1","type":"kpi","data":{}}]}"#;

/// The view state, but the version it was made on.
const VIEW: &str = r#"{"contract":"ceyx.view_state","contract_version":"1.0.0","form":"complete","dashboard":"d1","made_on":"IDENTITY"}"#;

/// The request, but the version it asks for.
const REQUEST: &str = r#"{"contract":"ceyx.panel_request","contract_version":"1.0.0","open":"o1","dashboard":"d1","version":"IDENTITY","view":{"stored":"s1"},"screen":"computer","asks":[{"ask":"a1","part":"values","panel":"p1","sequence":0}]}"#;

/// The text of the filter of a query.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Written(String);

/// A text read: the value of its only literal, and what is around it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    /// The value.
    pub value: String,
    /// The text before the literal and the text after it.
    pub around: (String, String),
}

/// The limits of the documents here.
fn limits() -> Option<DocumentLimits> {
    Some(DocumentLimits {
        bytes: MaxDocumentBytes::new(64 * 1024)?,
        depth: MaxDepth::new(16)?,
    })
}

/// The document `text` of `contract`.
fn read<T>(
    text: &str,
    contract: ContractName,
    reader: fn(&ReadDocument) -> Result<T, Rejection>,
) -> Option<T> {
    let text = text.replace("IDENTITY", &format!("sha256:{}", "0".repeat(64)));
    let versions = [ContractVersion::parse("1.0.0")?];
    let document = read_document(text.as_bytes(), contract, &versions, limits()?, &|_| true);
    reader(&document.ok()?).ok()
}

/// An item of the catalog, whose document is `document`.
fn item(kind: CatalogItemKind, reference: &str, document: &str) -> Option<CatalogItem> {
    Some(CatalogItem {
        kind,
        reference: reference.to_owned(),
        id: None,
        label: None,
        unit: None,
        as_read: read_json_object(document.as_bytes(), limits()?).ok()?,
    })
}

/// The catalog: a metric, and a text it can be asked by.
fn catalog() -> Option<Catalog> {
    let metric = r#"{"type":{"kind":"decimal"},"reachable_datasets":["STORES"]}"#;
    Some(Catalog {
        identity: CatalogIdentity {
            version: "v1".to_owned(),
            permissions: PermissionScope::PersonOnly,
        },
        items: vec![
            item(CatalogItemKind::Metric, "NET", metric)?,
            item(CatalogItemKind::Field, "STORES.REGION", r#"{"type":{"kind":"text"}}"#)?,
        ],
        as_read: Node::Object(Vec::new()),
    })
}

/// The session.
fn session() -> Option<OpeningSession> {
    let instant = Instant::parse("2026-12-09T10:00:00Z")?;
    Some(OpeningSession {
        ends_at: instant.clone(),
        expiry_shortened: false,
        has_live_tables: false,
        kind: OpeningSessionKind::Current,
        publication: "p1".to_owned(),
        published_at: instant.clone(),
        reference_time: instant,
        time_zone: "UTC".to_owned(),
    })
}

/// The data of the card with the filter of `operator` and `value`.
fn data(operator: &str, value: &str) -> Option<Node> {
    let document = r#"{"places":{"value":[{"metric":{"reference":"NET"}}]},"filters":[{"field":{"reference":"STORES.REGION"},"operator":"OPERATOR"}]}"#;
    let document = document.replace("OPERATOR", operator);
    let mut data = read_json_object(document.as_bytes(), limits()?).ok()?;
    let filter = member(&mut data, "filters").and_then(|filters| match filters {
        Node::List(filters) => filters.first_mut(),
        _ => None,
    });
    if let Some(Node::Object(members)) = filter {
        let values = Node::List(vec![Node::Text(value.to_owned())]);
        members.push(("values".to_owned(), values));
    }
    Some(data)
}

/// The member `name` of `node`.
fn member<'a>(node: &'a mut Node, name: &str) -> Option<&'a mut Node> {
    let Node::Object(members) = node else {
        return None;
    };
    let found = members.iter_mut().find(|(member, _)| member == name);
    found.map(|(_, value)| value)
}

impl Written {
    /// The text the planner writes for the operator at `operator` of [`OPERATORS`] and `value`;
    /// `None` when it writes none.
    #[must_use]
    pub fn new(operator: usize, value: &str) -> Option<Self> {
        let mut definition: DashboardDocument =
            read(DASHBOARD, ContractName::Dashboard, read_dashboard)?;
        let request: PanelRequestDocument =
            read(REQUEST, ContractName::PanelRequest, read_panel_request)?;
        let view: ViewStateDocument = read(VIEW, ContractName::ViewState, read_view_state)?;
        let DashboardPanel::CeyxPanel(panel) = definition.panels.first_mut()? else {
            return None;
        };
        *member(&mut panel.as_read, "data")? = data(OPERATORS.get(operator)?, value)?;
        let plan = QueryPlanner::new().plan(&PlanInput {
            definition: &definition,
            request: &request,
            view: &view,
            catalog: &catalog()?,
            session: &session()?,
            then: None,
        });
        let PlannedRequest::Query(mut query) = plan.queries.into_iter().next()?.request else {
            return None;
        };
        match member(member(&mut query.body, "query")?, "filters")? {
            Node::List(filters) => match filters.as_slice() {
                [Node::Text(text)] => Some(Self(text.clone())),
                _ => None,
            },
            _ => None,
        }
    }
}

/// The only literal of `written`, read as Menura reads one: from a `'` to the next one that is not
/// followed by another. `None` when there is none, when it does not end, or when there is another.
#[must_use]
pub fn literal_of(written: &Written) -> Option<Reading> {
    let (before, mut rest) = written.0.split_once('\'')?;
    let mut value = String::new();
    loop {
        let (part, after) = rest.split_once('\'')?;
        value.push_str(part);
        if let Some(more) = after.strip_prefix('\'') {
            value.push('\'');
            rest = more;
        } else {
            let around = (before.to_owned(), after.to_owned());
            return (!after.contains('\'')).then_some(Reading { value, around });
        }
    }
}
