//! The refusals of the routes of the library that name a place or carry values: a parameter
//! (CON-31.5), a body of another request (CON-62.1), a refused import at its place in the file
//! (EXP-7.10), and a request of a later version (CON-62.5).

use ceyx_contracts::document::{
    AcceptedValue, ContractName, ContractVersion, DocumentLimits, Finding, Findings, JsonPointer,
    MaxDepth, MaxDocumentBytes, Rejection, read_document,
};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_http_server::{ReleaseVersion, Reply};
use ceyx_library::import::ImportFailure;

/// The empty page the place of a finding is set in: one finding has no other to be ordered
/// against, so its position orders nothing.
const EMPTY_PAGE: &[u8] = br#"{"contract":"ceyx.page","contract_version":"1.0.0","items":[]}"#;

/// The rejection of the one finding `code` at `place`, with `accepted`.
fn rejection_at(
    code: ErrorCode,
    place: JsonPointer,
    accepted: Vec<AcceptedValue>,
) -> Option<Rejection> {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(1_024)?,
        depth: MaxDepth::new(4)?,
    };
    let versions = [ContractVersion::parse("1.0.0")?];
    let page = read_document(EMPTY_PAGE, ContractName::Page, &versions, limits, &|_| true).ok()?;
    let position = page.position_of(&place);
    Rejection::new(Findings::new([Finding::new(
        code, place, position, accepted,
    )]))
}

/// The answer of the one finding `code` at `place`; `CYX_INTERNAL` should the empty page not be
/// read.
fn reply_at(code: ErrorCode, place: JsonPointer, accepted: Vec<AcceptedValue>) -> Reply {
    rejection_at(code, place, accepted)
        .map_or_else(|| Reply::failure(Failure::internal()), Reply::rejection)
}

/// `CYX_HTTP_PARAMETER_INVALID` at `/<name>` (CON-31.5).
pub(super) fn parameter_invalid(name: &str) -> Reply {
    reply_at(
        ErrorCode::HTTP_PARAMETER_INVALID,
        JsonPointer::root().property(name),
        Vec::new(),
    )
}

/// The answer of the refused import `refusal`: at its place in the file when it has one
/// (EXP-7.10).
pub(super) fn import_refused(refusal: ImportFailure) -> Reply {
    match refusal.pointer {
        Some(place) if refusal.failure.code_text() == ErrorCode::EXP_IMPORT_INVALID.as_str() => {
            reply_at(ErrorCode::EXP_IMPORT_INVALID, place, Vec::new())
        }
        _ => Reply::failure(refusal.failure),
    }
}

/// `CYX_LIB_PANEL_IN_USE`, with the entries the person may view that use it in `accepted`
/// (CON-16.12).
pub(super) fn panel_in_use(entries: &[ceyx_contracts::document::Identifier]) -> Reply {
    let accepted = entries
        .iter()
        .map(|entry| entry.as_str().to_owned())
        .collect();
    Reply::failure_accepting(Failure::new(ErrorCode::LIB_PANEL_IN_USE), accepted)
}

/// A request of a later version, by the version that brings it (CON-62.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Later {
    /// `publish`, `restore`, `download_definition` and the order `opened`: 0.5.0.
    Publishing,
    /// `create_dashboard` and the parameter `broken`: 0.10.0.
    Editing,
    /// `save_library_panel`: 0.15.0.
    LibraryPanels,
}

/// `CYX_NOT_YET_AVAILABLE` for a request of a later version, with that version in
/// `available_in` (CON-62.5, CON-26.7).
pub(super) fn not_yet_available(later: Later) -> Reply {
    let version = match later {
        Later::Publishing => ReleaseVersion::new(0, 5, 0),
        Later::Editing => ReleaseVersion::new(0, 10, 0),
        Later::LibraryPanels => ReleaseVersion::new(0, 15, 0),
    };
    Reply::not_yet_available(version)
}

/// `CYX_HTTP_BODY_INVALID`: a body of a request the route does not take (CON-62.1).
pub(super) const fn body_invalid() -> Reply {
    Reply::failure(Failure::new(ErrorCode::HTTP_BODY_INVALID))
}
