//! Where each panel of a dashboard is: in a tab or in a container (CON-2.15, CON-3.15).

use std::collections::BTreeSet;

use ceyx_contracts::document::{Identifier, Node};
use ceyx_contracts::generated::{
    DashboardDocument, DashboardFilterScope, DashboardFilterScopeLevel, DashboardNode,
    DashboardPanel, PanelDocument,
};

use crate::tree::{identifier_in, items};

/// The `id` of `panel`.
pub(crate) const fn id_of(panel: &DashboardPanel) -> &Identifier {
    match panel {
        DashboardPanel::LinkedPanel(link) => &link.id,
        DashboardPanel::CeyxPanel(panel) => &panel.id,
    }
}

/// The placements of the container `node`, of its parts too; none for another panel.
pub(crate) fn placements_in(node: &Node) -> impl Iterator<Item = &Node> {
    let parts = items(node, "parts").iter();
    items(node, "placements")
        .iter()
        .chain(parts.flat_map(|part| items(part, "placements")))
}

/// The panel bodies of `dashboard`.
pub(crate) fn bodies(dashboard: &DashboardDocument) -> impl Iterator<Item = &PanelDocument> {
    dashboard.panels.iter().filter_map(|panel| match panel {
        DashboardPanel::CeyxPanel(panel) => Some(&**panel),
        DashboardPanel::LinkedPanel(_) => None,
    })
}

/// Adds to `panels` those that the containers among them hold.
pub(crate) fn add_held(dashboard: &DashboardDocument, panels: &mut BTreeSet<Identifier>) {
    for body in bodies(dashboard) {
        if panels.contains(&body.id) {
            panels.extend(
                placements_in(&body.as_read)
                    .filter_map(|placement| identifier_in(placement, "panel")),
            );
        }
    }
}

/// The panels of the tabs `tabs`, those of their containers too.
pub(crate) fn panels_of_tabs(
    dashboard: &DashboardDocument,
    tabs: &BTreeSet<Identifier>,
) -> BTreeSet<Identifier> {
    let mut panels = dashboard
        .tabs
        .iter()
        .filter(|tab| tabs.contains(&tab.id))
        .flat_map(|tab| tab.placements.iter().flatten())
        .map(|placement| placement.panel.clone())
        .collect();
    add_held(dashboard, &mut panels);
    panels
}

/// The tabs under the nodes `nodes`.
fn tabs_under(nodes: &[DashboardNode]) -> BTreeSet<Identifier> {
    let of_group = |node: &DashboardNode| {
        let group = node.tab_group.as_ref();
        group.map(|group| tabs_under(&group.children))
    };
    nodes
        .iter()
        .flat_map(|node| {
            let below = of_group(node).unwrap_or_default();
            node.tab.clone().into_iter().chain(below)
        })
        .collect()
}

/// The tabs of the navigation of `dashboard`.
pub(crate) fn navigated(dashboard: &DashboardDocument) -> BTreeSet<Identifier> {
    tabs_under(&dashboard.structure)
}

/// The panels a filter of scope `scope` reaches (CON-2.16).
pub(crate) fn reached(
    dashboard: &DashboardDocument,
    scope: &DashboardFilterScope,
) -> BTreeSet<Identifier> {
    let target = scope.target.iter().cloned().collect();
    let mut panels: BTreeSet<Identifier> = match scope.level {
        DashboardFilterScopeLevel::Dashboard => dashboard
            .panels
            .iter()
            .map(|panel| id_of(panel).clone())
            .collect(),
        DashboardFilterScopeLevel::Panel => {
            let mut panels = target;
            add_held(dashboard, &mut panels);
            panels
        }
        DashboardFilterScopeLevel::Tab => panels_of_tabs(dashboard, &target),
        DashboardFilterScopeLevel::TabGroup => {
            let groups = dashboard
                .structure
                .iter()
                .filter_map(|node| node.tab_group.as_ref());
            let tabs = groups
                .filter(|group| scope.target.as_ref() == Some(&group.id))
                .flat_map(|group| tabs_under(&group.children))
                .collect();
            panels_of_tabs(dashboard, &tabs)
        }
    };
    panels.extend(scope.add.iter().flatten().cloned());
    for removed in scope.remove.iter().flatten() {
        panels.remove(removed);
    }
    panels
}
