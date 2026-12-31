//! The targets of the drills and of the buttons (CON-2.18, CON-3.14, NAV-3): the part of the stage
//! `form` that reads `interactions`.

use ceyx_contracts::document::{Identifier, JsonPointer};
use ceyx_contracts::generated::{
    DashboardDocument, DashboardInteractionsButtonTargetsItem as ButtonTarget,
    DashboardInteractionsDrillTargetsItem as DrillTarget, PanelDocument, PanelType,
};

use super::found::{Found, Part};
use super::node::{at, member_at, text};
use super::rule;

/// The targets of the drills of `dashboard`.
fn drills(dashboard: &DashboardDocument) -> impl Iterator<Item = &DrillTarget> {
    let interactions = dashboard.interactions.iter();
    interactions.flat_map(|interactions| interactions.drill_targets.iter().flatten())
}

/// The targets of the buttons of `dashboard`.
fn buttons(dashboard: &DashboardDocument) -> impl Iterator<Item = &ButtonTarget> {
    let interactions = dashboard.interactions.iter();
    interactions.flat_map(|interactions| interactions.button_targets.iter().flatten())
}

/// Whether `dashboard` has the tab `tab`.
fn has_tab(dashboard: &DashboardDocument, tab: Option<&Identifier>) -> bool {
    tab.is_some_and(|tab| dashboard.tabs.iter().any(|held| held.id == *tab))
}

/// Whether `target` gives the action `action` of a button what it needs: a tab, a view or filters.
fn serves(dashboard: &DashboardDocument, target: &ButtonTarget, action: &str) -> bool {
    match action {
        "go_to_tab" | "open_detail_tab" => has_tab(dashboard, target.tab.as_ref()),
        "apply_view" => {
            let mut views = dashboard.views.iter().flatten();
            views.any(|view| Some(&view.id) == target.view.as_ref())
        }
        "set_filters" => target.set_filters.iter().flatten().next().is_some(),
        "clear_filters" => target.clear_filters.iter().flatten().next().is_some(),
        _ => true,
    }
}

/// Checks that the drill and the button of the panel `panel` of `dashboard`, `part` at `base`, have
/// the target they need.
pub(super) fn check_targets(
    dashboard: &DashboardDocument,
    panel: &PanelDocument,
    (part, base): (&Part, &JsonPointer),
    found: &mut Found,
) {
    let drill = ["behavior", "drill"];
    let opens = member_at(&panel.as_read, &drill).and_then(|drill| text(drill, "opens"));
    let mut targets = drills(dashboard).filter(|target| target.panel == panel.id);
    let is_served = match opens {
        Some("detail_tab") => targets.any(|target| has_tab(dashboard, target.tab.as_ref())),
        Some("dashboard") => targets.any(|target| target.dashboard.is_some()),
        _ => true,
    };
    if !is_served {
        found.add(rule::TARGET_MISSING, part, &at(base, &drill));
    }
    let action = text(&panel.as_read, "action").unwrap_or_default();
    let needs_one = matches!(
        action,
        "go_to_tab" | "open_detail_tab" | "apply_view" | "set_filters" | "clear_filters"
    );
    let is_served = buttons(dashboard)
        .any(|target| target.panel == panel.id && serves(dashboard, target, action));
    if panel.r#type == PanelType::Button && needs_one && !is_served {
        found.add(rule::TARGET_MISSING, part, &base.property("action"));
    }
}

/// Checks that a drill or a button reaches each detail tab of `dashboard` (NAV-3).
pub(super) fn check_detail_tabs(dashboard: &DashboardDocument, found: &mut Found) {
    for (index, tab) in dashboard.tabs.iter().enumerate() {
        let is_reached = drills(dashboard).any(|target| target.tab.as_ref() == Some(&tab.id))
            || buttons(dashboard).any(|target| target.tab.as_ref() == Some(&tab.id));
        if tab.detail.is_some() && !is_reached {
            let part = Part {
                tab: Some(tab.id.clone()),
                panel: None,
                item: Some(tab.id.clone()),
            };
            let pointer = JsonPointer::root().property("tabs").index(index);
            found.add(
                rule::DETAIL_TAB_UNREACHED,
                &part,
                &pointer.property("detail"),
            );
        }
    }
}
