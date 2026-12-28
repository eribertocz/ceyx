//! The documents as a person may receive them.

use ceyx_accipiter_client::Catalog;
use ceyx_contracts::generated::{
    ChangeSummaryDocument, CheckReportDocument, DashboardDocument, PanelDocument,
};

/// Removes from a document every reference to what is not in a catalog, silently: nothing tells
/// that it was there (PRI-8). `None` in place of a catalog is an empty one. Each is a pure function
/// of its arguments.
pub trait Deliver: Send + Sync {
    /// Whether the metric or the field `reference` is in `catalog`.
    fn may_see(&self, catalog: Option<&Catalog>, reference: &str) -> bool;

    /// The dashboard `definition` for the person of `catalog` (ROL-4.1).
    fn dashboard(
        &self,
        catalog: Option<&Catalog>,
        definition: DashboardDocument,
    ) -> DashboardDocument;

    /// The library panel `definition` for the person of `catalog` (ROL-4.1).
    fn panel(&self, catalog: Option<&Catalog>, definition: PanelDocument) -> PanelDocument;

    /// The change summary `summary` for the person of `catalog` (CON-1.25, CON-16.6).
    fn change_summary(
        &self,
        catalog: Option<&Catalog>,
        summary: ChangeSummaryDocument,
    ) -> ChangeSummaryDocument;

    /// The check report `report` for the person of `catalog` (CON-6.10).
    fn check_report(
        &self,
        catalog: Option<&Catalog>,
        report: CheckReportDocument,
    ) -> CheckReportDocument;
}
