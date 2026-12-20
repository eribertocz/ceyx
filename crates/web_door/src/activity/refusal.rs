//! The answer `CYX_HTTP_PARAMETER_INVALID`, which names the parameter in `location.pointer`
//! as `/<name>` (CON-31.5, CON-13.3).

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, Finding, Findings, JsonPointer, MaxDepth,
    MaxDocumentBytes, Rejection, read_document,
};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_http_server::Reply;

/// The empty page `GET /activity` answers: the document a finding about a parameter is placed
/// in. One finding has no other to be ordered against, so its position orders nothing.
const EMPTY_PAGE: &[u8] = br#"{"contract":"ceyx.page","contract_version":"1.0.0","items":[]}"#;

/// The answer `CYX_HTTP_PARAMETER_INVALID` at `/<name>`; `CYX_INTERNAL` should the empty page
/// not be read.
pub(super) fn parameter_invalid(name: &str) -> Reply {
    rejection_at(name).map_or_else(|| Reply::failure(Failure::internal()), Reply::rejection)
}

/// The rejection of the one finding `CYX_HTTP_PARAMETER_INVALID` at `/<name>`, placed in the
/// empty page.
fn rejection_at(name: &str) -> Option<Rejection> {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(1_024)?,
        depth: MaxDepth::new(4)?,
    };
    let versions = [ContractVersion::parse("1.0.0")?];
    let page = read_document(EMPTY_PAGE, ContractName::Page, &versions, limits, &|_| true).ok()?;
    let place = JsonPointer::root().property(name);
    let position = page.position_of(&place);
    let finding = Finding::new(
        ErrorCode::HTTP_PARAMETER_INVALID,
        place,
        position,
        Vec::new(),
    );
    Rejection::new(Findings::new([finding]))
}
