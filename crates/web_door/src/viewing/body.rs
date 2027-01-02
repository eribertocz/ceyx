//! The bodies of the routes of an opening, each read strictly (CON-1.2): `ceyx.panel_request`, and the
//! members of `POST /opens`, which are those of the same names of that contract (CON-9.8) and `as_of`
//! as a view state has it (CON-8.9).

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, DocumentPosition, Finding, Findings,
    JsonPointer, MaxDepth, MaxDocumentBytes, Node, Rejection, canonical_bytes, read_document,
    read_json_object,
};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{Instant, PanelRequestDocument, ViewStateAsOf, read_panel_request};
use ceyx_http_server::{BodyLimit, InboundRequest, Reply};
use ceyx_text::normalization::is_nfc;
use ceyx_viewing::{OpenRequest, check_request, check_view_limits};

/// The most bytes of a panel request (CON-9.16), and of the body that opens a dashboard, which holds a
/// view state as it does.
const MOST_BYTES: u64 = 256 * 1_024;

/// The greatest depth of either: that of a view state is checked on its own (CON-8.18).
const MOST_DEPTH: u32 = 64;

/// The version of the contracts read.
const VERSION: &str = "1.0.0";

/// The members `POST /opens` takes (CON-27.1).
const OPEN_MEMBERS: [&str; 5] = ["dashboard", "version", "view", "screen", "as_of"];

/// What is wrong at a place, and what refuses the body because of it.
fn refused_at(code: ErrorCode, place: JsonPointer) -> Reply {
    let finding = Finding::new(code, place, DocumentPosition::START, Vec::new());
    let rejection = Rejection::new(Findings::new([finding]));
    rejection.map_or_else(internal, Reply::rejection)
}

/// The answer of a defect of Ceyx.
const fn internal() -> Reply {
    Reply::failure(Failure::internal())
}

/// The limits of a body.
fn limits() -> Option<DocumentLimits> {
    Some(DocumentLimits {
        bytes: MaxDocumentBytes::new(MOST_BYTES)?,
        depth: MaxDepth::new(MOST_DEPTH)?,
    })
}

/// The text of the body of `request`.
async fn text_of(request: InboundRequest) -> Result<String, Reply> {
    let limit = BodyLimit::new(MOST_BYTES).ok_or_else(internal)?;
    let read = request.body.read_json(&request.head, limit).await;
    read.map_err(Reply::failure)
}

/// The panel request `bytes` hold.
fn panel_request(bytes: &[u8]) -> Result<PanelRequestDocument, Box<Reply>> {
    let internal = || Box::new(internal());
    let refused = |rejection| Box::new(Reply::rejection(rejection));
    let versions = [ContractVersion::parse(VERSION).ok_or_else(internal)?];
    let limits = limits().ok_or_else(internal)?;
    let read = read_document(
        bytes,
        ContractName::PanelRequest,
        &versions,
        limits,
        &is_nfc,
    );
    read_panel_request(&read.map_err(refused)?).map_err(refused)
}

/// Reads the body of a panel call, with the limits of CON-9.16 and CON-8.18.
///
/// # Errors
///
/// The answer that refuses it, whole: `CYX_HTTP_BODY_INVALID`, `CYX_HTTP_BODY_TOO_LARGE`, the findings
/// of its contract, or a limit it passes.
pub(super) async fn read_call(request: InboundRequest) -> Result<PanelRequestDocument, Reply> {
    let text = text_of(request).await?;
    let request = panel_request(text.as_bytes()).map_err(|refusal| *refusal)?;
    check_request(&request).map_err(Reply::rejection)?;
    Ok(request)
}

/// Reads the body that opens a dashboard: `dashboard` and `screen` are required; without `version` it
/// is the published one, without `view` the author's, and without `as_of` the current data. A view state holds its own
/// `as_of`.
///
/// # Errors
///
/// As [`read_call`]; `CYX_VIEW_STORED_NOT_FOUND` for a stored view, which this version does not keep.
pub(super) async fn read_open(request: InboundRequest) -> Result<OpenRequest, Reply> {
    let text = text_of(request).await?;
    let read = read_json_object(text.as_bytes(), limits().ok_or_else(internal)?);
    let Node::Object(members) = read.map_err(Reply::rejection)? else {
        return Err(internal());
    };
    let unknown = members
        .iter()
        .find(|(name, _)| !OPEN_MEMBERS.contains(&name.as_str()));
    if let Some((name, _)) = unknown {
        let place = JsonPointer::root().property(name);
        return Err(refused_at(ErrorCode::CON_UNKNOWN_FIELD, place));
    }
    let has = |name: &str| members.iter().any(|(found, _)| found == name);
    let (has_version, has_view) = (has("version"), has("view"));
    let (as_of, members): (Vec<_>, Vec<_>) =
        members.into_iter().partition(|(name, _)| name == "as_of");
    // The members it shares with a panel request are read as one that asks for nothing real.
    let members = as_a_call(members, has_version, has_view);
    let read = panel_request(&canonical_bytes(&members)).map_err(|refusal| *refusal)?;
    if has_view && read.view.stored.is_some() {
        return Err(Reply::failure(Failure::new(
            ErrorCode::VIEW_STORED_NOT_FOUND,
        )));
    }
    let view = read.view.state;
    if let Some(view) = &view {
        let place = JsonPointer::root().property("view").property("state");
        check_view_limits(view, &place).map_err(Reply::rejection)?;
    }
    if view.is_some() && !as_of.is_empty() {
        // A state holds its own (CON-9.10).
        let place = JsonPointer::root().property("as_of");
        return Err(refused_at(ErrorCode::CON_VALUE_INVALID, place));
    }
    let as_of = as_of.first().map(|(_, node)| as_of_in(node)).transpose();
    let as_of = as_of.map_err(|refusal| *refusal)?;
    Ok(OpenRequest {
        dashboard: read.dashboard,
        version: read.version,
        view: view.map(|view| *view),
        screen: read.screen,
        as_of,
    })
}

/// The members `members` of an opening as a panel request, with what an opening does not say.
fn as_a_call(mut members: Vec<(String, Node)>, has_version: bool, has_view: bool) -> Node {
    let text = |name: &str, text: &str| (name.to_owned(), Node::Text(text.to_owned()));
    if !has_version {
        members.push(("draft".to_owned(), Node::Boolean(true)));
    }
    if !has_view {
        let stored = Node::Object(vec![text("stored", "none")]);
        // Read as a stored one, and left out: it was not asked.
        members.push(("view".to_owned(), stored));
    }
    let ask = Node::Object(vec![
        text("ask", "none"),
        text("part", "values"),
        text("panel", "p_none"),
        ("sequence".to_owned(), Node::Integer(0.into())),
    ]);
    members.extend([
        text("contract", ContractName::PanelRequest.as_str()),
        text("contract_version", VERSION),
        text("open", "none"),
        ("asks".to_owned(), Node::List(vec![ask])),
    ]);
    Node::Object(members)
}

/// The past moment `node`, the member `as_of`, names (CON-8.9): `instant`, and `reference_time` when
/// "today" is pinned.
fn as_of_in(node: &Node) -> Result<ViewStateAsOf, Box<Reply>> {
    let refused_at = |code, place| Box::new(refused_at(code, place));
    let place = JsonPointer::root().property("as_of");
    let Node::Object(members) = node else {
        return Err(refused_at(ErrorCode::CON_VALUE_INVALID, place));
    };
    let mut as_of = [None, None];
    for (name, value) in members {
        let place = place.property(name);
        let slot = match name.as_str() {
            "instant" => &mut as_of[0],
            "reference_time" => &mut as_of[1],
            _ => return Err(refused_at(ErrorCode::CON_UNKNOWN_FIELD, place)),
        };
        let instant = match value {
            Node::Text(text) => Instant::parse(text),
            _ => None,
        };
        let invalid = || refused_at(ErrorCode::CON_VALUE_INVALID, place);
        *slot = Some(instant.ok_or_else(invalid)?);
    }
    let [instant, reference_time] = as_of;
    let missing = || refused_at(ErrorCode::CON_FIELD_MISSING, place.property("instant"));
    Ok(ViewStateAsOf {
        instant: instant.ok_or_else(missing)?,
        reference_time,
    })
}
