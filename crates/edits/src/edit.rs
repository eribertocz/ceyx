//! Applying an edit to a draft (CON-5), which enters with 0.10.0.

use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{DashboardDocument, EditDocument};
use ceyx_storage::draft::ApplyEdit;

/// No edit is saved before 0.10.0, so no draft has one to apply: a stored edit is of a later Ceyx,
/// and is never read as if it changed nothing.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoEditYet;

impl ApplyEdit for NoEditYet {
    fn apply(
        &self,
        _version: &DashboardDocument,
        _edit: &EditDocument,
    ) -> Result<DashboardDocument, Failure> {
        Err(Failure::internal())
    }
}
