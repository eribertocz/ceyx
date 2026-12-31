//! Where each panel of a dashboard is, in reading order, and which panels a filter reaches (CON-2.4,
//! CON-2.16, CON-6.2, CON-6.11).

use std::collections::{BTreeMap, BTreeSet};

use ceyx_contracts::document::{Identifier, Node};
use ceyx_contracts::generated::{
    DashboardDocument, DashboardFilterScope, DashboardFilterScopeLevel, DashboardNode,
    DashboardPanel, DashboardTab, PanelDocument,
};

use super::node::{identifier_in, items_at, member};

/// The `id` of `panel`.
pub(super) const fn id_of(panel: &DashboardPanel) -> &Identifier {
    match panel {
        DashboardPanel::LinkedPanel(link) => &link.id,
        DashboardPanel::CeyxPanel(panel) => &panel.id,
    }
}

/// Where a panel is placed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Spot {
    /// The position of its tab among the tabs.
    pub(super) tab: usize,
    /// Its place in the reading order of the tab: by rows, then by columns, a container before
    /// what it holds.
    pub(super) order: usize,
}

/// The integer in the member `name` of `node`.
fn integer(node: &Node, name: &str) -> i64 {
    match member(node, name) {
        Some(Node::Integer(integer)) => integer.get(),
        _ => 0,
    }
}

/// The panels that the container `node` holds, in reading order, each part after the one before it;
/// none for another panel (CON-3.15).
fn held_by(node: &Node) -> Vec<Identifier> {
    let parts = items_at(node, &["parts"]).iter();
    std::iter::once(node)
        .chain(parts)
        .flat_map(|part| {
            let mut placements: Vec<&Node> = items_at(part, &["placements"]).iter().collect();
            placements
                .sort_by_key(|placement| (integer(placement, "row"), integer(placement, "column")));
            placements
        })
        .filter_map(|placement| identifier_in(placement, "panel"))
        .collect()
}

/// The panels placed directly in `tab`, in reading order.
fn placed_in(tab: &DashboardTab) -> Vec<Identifier> {
    let mut placements: Vec<_> = tab.placements.iter().flatten().collect();
    placements.sort_by_key(|placement| (placement.row.get(), placement.column.get()));
    let panels = placements.into_iter().map(|placement| &placement.panel);
    panels.cloned().collect()
}

/// The panels and the tabs of a dashboard.
pub(super) struct Layout<'a> {
    /// The dashboard.
    dashboard: &'a DashboardDocument,
    /// The panels each container holds.
    held: BTreeMap<&'a Identifier, Vec<Identifier>>,
    /// Where each panel placed in a tab is, directly or in a container.
    spots: BTreeMap<Identifier, Spot>,
}

impl<'a> Layout<'a> {
    /// The layout of `dashboard`.
    pub(super) fn of(dashboard: &'a DashboardDocument) -> Self {
        let held = bodies(dashboard)
            .map(|body| (&body.id, held_by(&body.as_read)))
            .collect();
        let mut layout = Self {
            dashboard,
            held,
            spots: BTreeMap::new(),
        };
        for (position, tab) in dashboard.tabs.iter().enumerate() {
            let held = layout.with_held(placed_in(tab));
            for (order, panel) in held.into_iter().enumerate() {
                let spot = Spot {
                    tab: position,
                    order,
                };
                layout.spots.entry(panel).or_insert(spot);
            }
        }
        layout
    }

    /// `panels`, each followed by those it holds, each once.
    fn with_held(&self, panels: Vec<Identifier>) -> Vec<Identifier> {
        let mut waiting = panels;
        waiting.reverse();
        let mut seen = BTreeSet::new();
        let mut every = Vec::new();
        while let Some(panel) = waiting.pop() {
            if seen.insert(panel.clone()) {
                let held = self.held.get(&panel).into_iter().flatten();
                waiting.extend(held.rev().cloned());
                every.push(panel);
            }
        }
        every
    }

    /// Where the panel `panel` is, `None` when no tab holds it.
    pub(super) fn spot(&self, panel: &Identifier) -> Option<Spot> {
        self.spots.get(panel).copied()
    }

    /// The `id` of the tab the panel `panel` is in.
    pub(super) fn tab_of(&self, panel: &Identifier) -> Option<Identifier> {
        let tab = self.dashboard.tabs.get(self.spot(panel)?.tab)?;
        Some(tab.id.clone())
    }

    /// Whether a tab or a container places the panel `panel` (CON-2.8).
    pub(super) fn is_placed(&self, panel: &Identifier) -> bool {
        self.spots.contains_key(panel) || self.held.values().flatten().any(|held| held == panel)
    }

    /// The panels of the tabs `tabs`, those of their containers too.
    fn panels_of(&self, tabs: &BTreeSet<Identifier>) -> BTreeSet<Identifier> {
        let tabs = self
            .dashboard
            .tabs
            .iter()
            .filter(|tab| tabs.contains(&tab.id));
        self.with_held(tabs.flat_map(placed_in).collect())
            .into_iter()
            .collect()
    }

    /// The panels a filter of scope `scope` reaches (CON-2.16).
    pub(super) fn reached(&self, scope: &DashboardFilterScope) -> BTreeSet<Identifier> {
        let target: BTreeSet<Identifier> = scope.target.iter().cloned().collect();
        let every = || self.dashboard.panels.iter().map(id_of);
        let mut panels: BTreeSet<Identifier> = match scope.level {
            DashboardFilterScopeLevel::Dashboard => every().cloned().collect(),
            DashboardFilterScopeLevel::Panel => {
                let own = every().filter(|panel| target.contains(*panel));
                self.with_held(own.cloned().collect()).into_iter().collect()
            }
            DashboardFilterScopeLevel::Tab => self.panels_of(&target),
            DashboardFilterScopeLevel::TabGroup => {
                let mut tabs = BTreeSet::new();
                tabs_in_groups(&self.dashboard.structure, &target, &mut tabs);
                self.panels_of(&tabs)
            }
        };
        panels.extend(scope.add.iter().flatten().cloned());
        for removed in scope.remove.iter().flatten() {
            panels.remove(removed);
        }
        panels
    }
}

/// The panel bodies of `dashboard`.
fn bodies(dashboard: &DashboardDocument) -> impl Iterator<Item = &PanelDocument> {
    dashboard.panels.iter().filter_map(|panel| match panel {
        DashboardPanel::CeyxPanel(panel) => Some(&**panel),
        DashboardPanel::LinkedPanel(_) => None,
    })
}

/// The tabs under the nodes `nodes`, the own tab of each group too.
pub(super) fn tabs_under(nodes: &[DashboardNode]) -> BTreeSet<Identifier> {
    let mut tabs = BTreeSet::new();
    for node in nodes {
        tabs.extend(node.tab.clone());
        if let Some(group) = &node.tab_group {
            tabs.extend(group.own_tab.clone());
            tabs.extend(tabs_under(&group.children));
        }
    }
    tabs
}

/// Adds to `tabs` those of the groups `groups`, wherever they are under `nodes`.
fn tabs_in_groups(
    nodes: &[DashboardNode],
    groups: &BTreeSet<Identifier>,
    tabs: &mut BTreeSet<Identifier>,
) {
    for group in nodes.iter().filter_map(|node| node.tab_group.as_ref()) {
        if groups.contains(&group.id) {
            tabs.extend(group.own_tab.clone());
            tabs.extend(tabs_under(&group.children));
        } else {
            tabs_in_groups(&group.children, groups, tabs);
        }
    }
}
