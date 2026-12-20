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
    let place = JsonPointer::root().property(name);
    let limits = MaxDocumentBytes::new(1_024).zip(MaxDepth::new(4));
    let versions = ContractVersion::parse("1.0.0").map(|version| [version]);
    let (Some((bytes, depth)), Some(versions)) = (limits, versions) else {
        return Reply::failure(Failure::internal());
    };
    let limits = DocumentLimits { bytes, depth };
    let Ok(page) = read_document(EMPTY_PAGE, ContractName::Page, &versions, limits, &|_| true)
    else {
        return Reply::failure(Failure::internal());
    };
    let position = page.position_of(&place);
    let finding = Finding::new(
        ErrorCode::HTTP_PARAMETER_INVALID,
        place,
        position,
        Vec::new(),
    );
    Rejection::new(Findings::new([finding]))
        .map_or_else(|| Reply::failure(Failure::internal()), Reply::rejection)
}
