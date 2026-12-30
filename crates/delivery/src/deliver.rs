//! The documents as a person may receive them.

use ceyx_accipiter_client::Catalog;
use ceyx_contracts::generated::{
    ChangeSummaryDocument, CheckReportDocument, DashboardDocument, PanelDocument,
};

use crate::panel::{Panel, emptied, offered};
use crate::removal::without;
use crate::report::deliver_report;
use crate::seen::Seen;
use crate::summary::deliver_summary;
use crate::withheld::Withheld;

/// The versions a change summary speaks of (CON-7.1, CON-7.4).
#[derive(Clone, Copy, Debug)]
pub struct SummaryVersions<'a> {
    /// The version the changes start from.
    pub from: &'a DashboardDocument,
    /// The version they lead to.
    pub to: &'a DashboardDocument,
    /// The version both were made from, when the summary compares three.
    pub base: Option<&'a DashboardDocument>,
}

/// Removes from a document every reference to what is not in a catalog, silently: nothing tells
/// that it was there (PRI-8). `None` in place of a catalog is an empty one. Each is a pure function
/// of its arguments.
pub trait Deliver: Send + Sync {
    /// Whether the metric or the field `reference`, with the `id` the definition gives it, is in
    /// `catalog` (CON-3.2).
    fn may_see(&self, catalog: Option<&Catalog>, reference: &str, id: Option<&str>) -> bool;

    /// The dashboard `definition` for the person of `catalog` (ROL-4.1).
    fn dashboard(
        &self,
        catalog: Option<&Catalog>,
        definition: DashboardDocument,
    ) -> DashboardDocument;

    /// The library panel `definition` for the person of `catalog` (ROL-4.1).
    fn panel(&self, catalog: Option<&Catalog>, definition: PanelDocument) -> PanelDocument;

    /// The change summary `summary` of `versions`, as they are stored, for the person of `catalog`
    /// (CON-7.5, CON-16.6).
    fn change_summary(
        &self,
        catalog: Option<&Catalog>,
        versions: SummaryVersions<'_>,
        summary: ChangeSummaryDocument,
    ) -> ChangeSummaryDocument;

    /// The check report `report` of `version`, as it is stored, for the person of `catalog`
    /// (CON-6.10).
    fn check_report(
        &self,
        catalog: Option<&Catalog>,
        version: &DashboardDocument,
        report: CheckReportDocument,
    ) -> CheckReportDocument;
}

/// Delivery as every document leaves the server (ROL-4.1).
#[derive(Clone, Copy, Debug, Default)]
pub struct Delivery;

impl Deliver for Delivery {
    fn may_see(&self, catalog: Option<&Catalog>, reference: &str, id: Option<&str>) -> bool {
        Seen::of(catalog).item(reference, id)
    }

    fn dashboard(
        &self,
        catalog: Option<&Catalog>,
        definition: DashboardDocument,
    ) -> DashboardDocument {
        let seen = Seen::of(catalog);
        let withheld = Withheld::of(&definition, &seen);
        without(&definition, &withheld, &seen)
    }

    fn panel(&self, catalog: Option<&Catalog>, definition: PanelDocument) -> PanelDocument {
        match offered(&definition, &Seen::of(catalog)) {
            (panel, Panel::Shown) => panel,
            (_, Panel::Emptied) => emptied(&definition),
        }
    }

    fn change_summary(
        &self,
        catalog: Option<&Catalog>,
        versions: SummaryVersions<'_>,
        summary: ChangeSummaryDocument,
    ) -> ChangeSummaryDocument {
        deliver_summary(&Seen::of(catalog), versions, summary)
    }

    fn check_report(
        &self,
        catalog: Option<&Catalog>,
        version: &DashboardDocument,
        report: CheckReportDocument,
    ) -> CheckReportDocument {
        deliver_report(&Seen::of(catalog), version, report)
    }
}
