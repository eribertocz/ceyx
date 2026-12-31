//! A library panel checked as the only panel of a dashboard (CON-16.7: it is published the same
//! way).

use ceyx_contracts::document::{Identifier, SafeInteger};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    CheckReportDocument, CheckReportPlace, DashboardContract, DashboardDocument, DashboardNode,
    DashboardPanel, DashboardPlacement, DashboardTab, Language, PanelDocument,
};

/// The place of the panel in the dashboard it is checked in.
const PANEL: &str = "/panels/0";

/// The dashboard of one tab that holds only `panel`, with the `id` `id`: what the check and Delivery
/// read of a library panel.
///
/// # Errors
///
/// [`Failure::internal`] when a constant is out of its form, which none is.
pub fn as_dashboard(id: &Identifier, panel: &PanelDocument) -> Result<DashboardDocument, Failure> {
    let one = SafeInteger::new(1).ok_or_else(Failure::internal)?;
    let tab = Identifier::parse("t_panel").ok_or_else(Failure::internal)?;
    Ok(DashboardDocument {
        accepted_findings: None,
        choices: None,
        contract: DashboardContract::CeyxDashboard,
        contract_version: panel.contract_version.clone(),
        default_view: None,
        description: None,
        design_defaults: one,
        filters: None,
        id: id.clone(),
        images: None,
        interactions: None,
        kind: None,
        language: Language::parse("en").ok_or_else(Failure::internal)?,
        look: None,
        name: id.as_str().to_owned(),
        navigation: None,
        panels: vec![DashboardPanel::CeyxPanel(Box::new(panel.clone()))],
        screen_mode: None,
        structure: vec![DashboardNode {
            tab: Some(tab.clone()),
            tab_group: None,
        }],
        tabs: vec![DashboardTab {
            description: None,
            detail: None,
            fit_to_screen: None,
            id: tab.clone(),
            name: id.as_str().to_owned(),
            placements: Some(vec![DashboardPlacement {
                column: one,
                columns: one,
                height: None,
                locked: None,
                panel: panel.id.clone(),
                row: one,
                rows: one,
                visible_when: None,
            }]),
            screens: None,
            visible_when: None,
        }],
        views: None,
    })
}

/// The report `report` of the dashboard [`as_dashboard`] gives, as that of the library panel: every
/// pointer is into the panel, and no place names the tab.
#[must_use]
pub fn of_library_panel(mut report: CheckReportDocument) -> CheckReportDocument {
    let into_panel = |place: &mut CheckReportPlace| {
        place.tab = None;
        if let Some(inside) = place.pointer.strip_prefix(PANEL) {
            place.pointer = inside.to_owned();
        }
    };
    for finding in &mut report.findings {
        into_panel(&mut finding.place);
    }
    for need in &mut report.needs {
        into_panel(&mut need.place);
    }
    report
}
