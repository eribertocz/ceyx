//! The differences between two versions.

use ceyx_contracts::generated::{ChangeSummaryDocument, DashboardDocument, Identity};
use ceyx_delivery::Catalog;

/// A version of a dashboard and its identity (CON-1.5).
#[derive(Clone, Copy, Debug)]
pub struct Version<'a> {
    /// Its identity.
    pub identity: &'a Identity,
    /// Its content.
    pub definition: &'a DashboardDocument,
}

/// Tells what changed between two versions (CON-7), a pure function. The queries that tell a change
/// of figures (CON-7.3) come by [`PanelQueries`](crate::PanelQueries).
pub trait SummarizeChanges: Send + Sync {
    /// What changed from `from` to `to`, planned with `catalog`, with the conflicts of the two when
    /// `base`, the version both were made from, is given (CON-7.4).
    fn changes(
        &self,
        from: Version<'_>,
        to: Version<'_>,
        base: Option<Version<'_>>,
        catalog: Option<&Catalog>,
    ) -> ChangeSummaryDocument;
}
