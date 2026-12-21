//! How an import is refused: a code, and for a finding inside a member its place, prefixed by
//! the member's name as one token of the pointer (EXP-7.10, RFC 6901).

use ceyx_contracts::document::{JsonPointer, Rejection};
use ceyx_contracts::error::{ErrorCode, Failure};

/// A refused import: its failure and, for `CYX_EXP_IMPORT_INVALID` at a place, that place as
/// `location.pointer` (EXP-7.10). Nothing was written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportFailure {
    /// The failure.
    pub failure: Failure,
    /// The place, inside the member prefixed by its name.
    pub pointer: Option<JsonPointer>,
}

impl From<Failure> for ImportFailure {
    fn from(failure: Failure) -> Self {
        Self {
            failure,
            pointer: None,
        }
    }
}

/// `CYX_EXP_IMPORT_INVALID`, at `pointer` when given.
pub(super) fn invalid_at(pointer: Option<JsonPointer>) -> ImportFailure {
    ImportFailure {
        failure: Failure::new(ErrorCode::EXP_IMPORT_INVALID),
        pointer,
    }
}

/// `CYX_EXP_IMPORT_TOO_LARGE` (EXP-7.4).
pub(super) fn too_large() -> ImportFailure {
    ImportFailure::from(Failure::new(ErrorCode::EXP_IMPORT_TOO_LARGE))
}

/// The place `inner`, of a document of the member `member`, as the place in the file: the
/// member's name as one token, then the tokens of `inner` (EXP-7.10).
pub(super) fn in_member(member: &str, inner: &JsonPointer) -> JsonPointer {
    inner
        .as_str()
        .split('/')
        .skip(1)
        .map(|token| token.replace("~1", "/").replace("~0", "~"))
        .fold(JsonPointer::root().property(member), |pointer, token| {
            pointer.property(&token)
        })
}

/// `CYX_EXP_IMPORT_INVALID` at the first finding of `rejection`, a rejection of the document of
/// the member `member` (EXP-7.10).
pub(super) fn rejected_in(member: &str, rejection: &Rejection) -> ImportFailure {
    let first = rejection.findings().as_slice().first();
    invalid_at(Some(first.map_or_else(
        || JsonPointer::root().property(member),
        |finding| in_member(member, finding.place()),
    )))
}
