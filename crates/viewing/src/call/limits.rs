//! What refuses a whole request before its opening is looked for (CON-9.16, CON-8.18).

use std::collections::BTreeSet;

use ceyx_contracts::document::{
    AcceptedValue, DocumentPosition, Finding, Findings, JsonPointer, Rejection,
};
use ceyx_contracts::error::ErrorCode;
use ceyx_contracts::frames::MOST_ASKS;
use ceyx_contracts::generated::PanelRequestDocument;

use crate::view::check_view_limits;
use crate::view::node::text;

/// Checks what the schema of `request` does not: how many asks it has, that no two have one name,
/// and the limits of its view state.
///
/// # Errors
///
/// `CYX_VIEW_TOO_MANY_ASKS` with the limit in `accepted`, `CYX_VIEW_ASK_REPEATED` at the second ask of
/// a name, or what [`check_view_limits`] refuses.
pub fn check_request(request: &PanelRequestDocument) -> Result<(), Rejection> {
    let root = JsonPointer::root();
    let asks = root.property("asks");
    if request.asks.len() > usize::try_from(MOST_ASKS).unwrap_or(usize::MAX) {
        let most = vec![AcceptedValue::Integer(i64::from(MOST_ASKS))];
        return refused(ErrorCode::VIEW_TOO_MANY_ASKS, asks, most);
    }
    let mut names = BTreeSet::new();
    for (index, ask) in request.asks.iter().enumerate() {
        if !text(&ask.as_read, "ask").is_some_and(|name| names.insert(name)) {
            let place = asks.index(index).property("ask");
            return refused(ErrorCode::VIEW_ASK_REPEATED, place, Vec::new());
        }
    }
    match &request.view.state {
        Some(view) => check_view_limits(view, &root.property("view").property("state")),
        None => Ok(()),
    }
}

/// The refusal `code` at `place`, where `accepted` would have been.
fn refused(
    code: ErrorCode,
    place: JsonPointer,
    accepted: Vec<AcceptedValue>,
) -> Result<(), Rejection> {
    let finding = Finding::new(code, place, DocumentPosition::START, accepted);
    Rejection::new(Findings::new([finding])).map_or(Ok(()), Err)
}
