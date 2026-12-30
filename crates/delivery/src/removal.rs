//! A dashboard without what a person does not receive of it: every mention goes with what it names
//! (ROL-4.1, CON-1.14).

use std::collections::BTreeSet;

use ceyx_contracts::document::{Identifier, Node};
use ceyx_contracts::generated::{
    DashboardConditionTest, DashboardDocument, DashboardFilterScope, DashboardInteractions,
    DashboardLook, DashboardNode, DashboardPanel, DashboardScreen, DashboardState, DashboardTab,
    PanelDocument,
};

use crate::conditions::Decided;
use crate::panel::{emptied, emptied_link, offered, remove_drill};
use crate::seen::Seen;
use crate::tree::{change, identifier_in, retain};
use crate::withheld::{Withheld, hides_in_change, images_gone};

/// Keeps of `list` what `keep` accepts, and leaves the list out when it loses its last item
/// (CON-2.2).
fn keep_in<T>(list: &mut Option<Vec<T>>, keep: impl Fn(&T) -> bool) {
    if let Some(items) = list {
        let before = items.len();
        items.retain(keep);
        if items.is_empty() && before > 0 {
            *list = None;
        }
    }
}

/// Takes from a dashboard what a person does not receive.
struct Removal<'a> {
    /// What they do not receive.
    withheld: &'a Withheld,
    /// What they may see.
    seen: &'a Seen,
    /// The conditions decided for them.
    decided: Decided<'a>,
}

/// `original` without `withheld`, for the person who sees `seen`.
pub(crate) fn without(
    original: &DashboardDocument,
    withheld: &Withheld,
    seen: &Seen,
) -> DashboardDocument {
    let removal = Removal {
        withheld,
        seen,
        decided: withheld.decided(original),
    };
    let mut dashboard = original.clone();
    removal.places(&mut dashboard);
    removal.panels(&mut dashboard);
    removal.controls(&mut dashboard);
    if let Some(interactions) = &mut dashboard.interactions {
        removal.interactions(interactions);
        if *interactions == nothing_joined() {
            dashboard.interactions = None;
        }
    }
    removal.views(&mut dashboard);
    if let Some(look) = &mut dashboard.look {
        removal.colors(look);
        if *look == no_look() {
            dashboard.look = None;
        }
    }
    let images = images_gone(original, &withheld.panels);
    keep_in(&mut dashboard.images, |image| !images.contains(&image.id));
    keep_in(&mut dashboard.accepted_findings, |finding| {
        let item = finding.item.as_ref();
        item.is_none_or(|item| !withheld.is_gone(item) && !withheld.emptied.contains(item))
    });
    dashboard
}

/// Interactions that join nothing.
const fn nothing_joined() -> DashboardInteractions {
    DashboardInteractions {
        apply_button: None,
        button_targets: None,
        cross_filter: None,
        cross_filter_mode: None,
        drill_sets: None,
        drill_targets: None,
        linked_scales: None,
    }
}

/// A look that changes no default.
const fn no_look() -> DashboardLook {
    DashboardLook {
        density: None,
        member_colors: None,
        palette: None,
        theme: None,
        typeface: None,
        width: None,
    }
}

impl Removal<'_> {
    /// The tabs, their placements and the navigation.
    fn places(&self, dashboard: &mut DashboardDocument) {
        let tabs = &self.withheld.tabs;
        dashboard.tabs.retain(|tab| !tabs.contains(&tab.id));
        for tab in &mut dashboard.tabs {
            self.tab(tab);
        }
        self.nodes(&mut dashboard.structure);
        if let Some(mode) = &mut dashboard.screen_mode {
            keep_in(&mut mode.tabs, |tab| !tabs.contains(tab));
            let is_empty =
                mode.tabs.is_none() && mode.refresh.is_none() && mode.seconds_per_tab.is_none();
            if is_empty {
                dashboard.screen_mode = None;
            }
        }
    }

    /// The nodes `nodes` of the navigation.
    fn nodes(&self, nodes: &mut Vec<DashboardNode>) {
        let gone = |tab: &Option<Identifier>| {
            let tab = tab.as_ref();
            tab.is_some_and(|tab| self.withheld.tabs.contains(tab))
        };
        nodes.retain(|node| {
            let group = node.tab_group.as_ref();
            !gone(&node.tab) && group.is_none_or(|group| !self.withheld.groups.contains(&group.id))
        });
        for group in nodes.iter_mut().filter_map(|node| node.tab_group.as_mut()) {
            if gone(&group.own_tab) {
                group.own_tab = None;
            }
            self.nodes(&mut group.children);
        }
    }

    /// The tab `tab`.
    fn tab(&self, tab: &mut DashboardTab) {
        let panels = &self.withheld.panels;
        if self.withheld.last_tab.as_ref() == Some(&tab.id) {
            (tab.placements, tab.screens, tab.visible_when) = (None, None, None);
        }
        keep_in(&mut tab.placements, |placement| {
            !panels.contains(&placement.panel)
        });
        for placement in tab.placements.iter_mut().flatten() {
            self.condition(&mut placement.visible_when);
        }
        self.condition(&mut tab.visible_when);
        if let Some(screens) = &mut tab.screens {
            self.screen(&mut screens.phone);
            self.screen(&mut screens.tablet);
            if screens.phone.is_none() && screens.tablet.is_none() {
                tab.screens = None;
            }
        }
        if let Some(detail) = &mut tab.detail {
            let seen = self.seen;
            detail
                .receives
                .retain(|item| seen.item(&item.reference, item.id.as_deref()));
        }
    }

    /// The condition `tests`, without the tests that always hold for the person.
    fn condition(&self, tests: &mut Option<Vec<DashboardConditionTest>>) {
        keep_in(tests, |test| self.decided.test(test).is_none());
    }

    /// What a tab changes on a screen.
    fn screen(&self, screen: &mut Option<DashboardScreen>) {
        let Some(changed) = screen else {
            return;
        };
        let panels = &self.withheld.panels;
        keep_in(&mut changed.order, |panel| !panels.contains(panel));
        keep_in(&mut changed.hidden, |panel| !panels.contains(panel));
        if changed.order.is_none() && changed.hidden.is_none() {
            *screen = None;
        }
    }

    /// The panels.
    fn panels(&self, dashboard: &mut DashboardDocument) {
        let panels = std::mem::take(&mut dashboard.panels);
        dashboard.panels = panels
            .into_iter()
            .filter(|panel| !self.withheld.panels.contains(crate::layout::id_of(panel)))
            .map(|panel| match panel {
                DashboardPanel::CeyxPanel(body) => {
                    DashboardPanel::CeyxPanel(Box::new(self.panel(&body)))
                }
                DashboardPanel::LinkedPanel(link) if self.withheld.emptied.contains(&link.id) => {
                    DashboardPanel::CeyxPanel(Box::new(emptied_link(&link)))
                }
                linked @ DashboardPanel::LinkedPanel(_) => linked,
            })
            .collect();
    }

    /// The panel `body`.
    fn panel(&self, body: &PanelDocument) -> PanelDocument {
        if self.withheld.emptied.contains(&body.id) {
            return emptied(body);
        }
        let (mut body, _) = offered(body, self.seen);
        if self.withheld.undrilled.contains(&body.id) {
            remove_drill(&mut body.as_read);
        }
        self.held(&mut body.as_read);
        change(&mut body.as_read, "parts", |parts| {
            let Node::List(mut parts) = parts else {
                return Some(parts);
            };
            for part in &mut parts {
                self.held(part);
            }
            Some(Node::List(parts))
        });
        body
    }

    /// The placements of the container, or of the part of one, `node`.
    fn held(&self, node: &mut Node) {
        let gone = |placement: &Node| {
            identifier_in(placement, "panel").is_some_and(|id| self.withheld.panels.contains(&id))
        };
        retain(node, "placements", |placement| !gone(placement));
        change(node, "placements", |placements| {
            let Node::List(mut placements) = placements else {
                return Some(placements);
            };
            for placement in &mut placements {
                retain(placement, "visible_when", |test| {
                    self.decided.test_node(test).is_none()
                });
            }
            Some(Node::List(placements))
        });
    }

    /// The filters and the choices.
    fn controls(&self, dashboard: &mut DashboardDocument) {
        let withheld = self.withheld;
        keep_in(&mut dashboard.filters, |filter| {
            !withheld.filters.contains(&filter.id)
        });
        for filter in dashboard.filters.iter_mut().flatten() {
            if filter
                .parent
                .as_ref()
                .is_some_and(|id| withheld.filters.contains(id))
            {
                filter.parent = None;
            }
            self.scope(&mut filter.scope);
            let sits_in = filter.sits.as_ref().and_then(|sits| sits.panel.as_ref());
            if sits_in.is_some_and(|panel| withheld.panels.contains(panel)) {
                filter.sits = None;
            }
        }
        keep_in(&mut dashboard.choices, |choice| {
            identifier_in(&choice.as_read, "id").is_none_or(|id| !withheld.choices.contains(&id))
        });
        for choice in dashboard.choices.iter_mut().flatten() {
            let of = |node: &Node| identifier_in(node, "panel");
            retain(&mut choice.as_read, "targets", |target| {
                of(target).is_none_or(|panel| !withheld.has_no_figures(&panel))
            });
            change(&mut choice.as_read, "sits", |sits| {
                let stays = of(&sits).is_none_or(|panel| !withheld.panels.contains(&panel));
                stays.then_some(sits)
            });
        }
    }

    /// The scope of a filter.
    fn scope(&self, scope: &mut DashboardFilterScope) {
        let panels = &self.withheld.panels;
        keep_in(&mut scope.add, |panel| !panels.contains(panel));
        keep_in(&mut scope.remove, |panel| !panels.contains(panel));
    }

    /// What joins the panels.
    fn interactions(&self, joined: &mut DashboardInteractions) {
        let withheld = self.withheld;
        let silent = |panel: &Identifier| withheld.has_no_figures(panel);
        let undrilled = |panel: &Identifier| silent(panel) || withheld.undrilled.contains(panel);
        keep_in(&mut joined.cross_filter, |relation| {
            !silent(&relation.from) && !silent(&relation.to)
        });
        keep_sets(&mut joined.drill_sets, &undrilled);
        keep_sets(&mut joined.linked_scales, &silent);
        keep_in(&mut joined.drill_targets, |target| {
            !undrilled(&target.panel)
        });
        keep_in(&mut joined.button_targets, |target| {
            !withheld.panels.contains(&target.panel)
        });
    }

    /// The named views and the default view.
    fn views(&self, dashboard: &mut DashboardDocument) {
        keep_in(&mut dashboard.views, |view| {
            !self.withheld.views.contains(&view.id)
        });
        for view in dashboard.views.iter_mut().flatten() {
            self.state(&mut view.state);
        }
        if let Some(state) = &mut dashboard.default_view {
            self.state(state);
            let is_empty = state.tab.is_none()
                && state.filters.is_none()
                && state.choices.is_none()
                && state.panels.is_none();
            if is_empty {
                dashboard.default_view = None;
            }
        }
    }

    /// The state `state` of a view.
    fn state(&self, state: &mut DashboardState) {
        let withheld = self.withheld;
        if state
            .tab
            .as_ref()
            .is_some_and(|tab| withheld.tabs.contains(&tab.id))
        {
            state.tab = None;
        }
        keep_entries(&mut state.filters, |id, _| !withheld.filters.contains(id));
        keep_entries(&mut state.choices, |id, _| !withheld.choices.contains(id));
        keep_entries(&mut state.panels, |id, change| {
            !withheld.has_no_figures(id) && !hides_in_change(change, self.seen)
        });
    }

    /// The colors of the members of a field.
    fn colors(&self, look: &mut DashboardLook) {
        let seen = self.seen;
        keep_in(&mut look.member_colors, |color| {
            seen.item(&color.field.reference, color.field.id.as_deref())
        });
    }
}

/// Keeps of the map `entries` what `keep` accepts, and leaves it out when it loses its last one.
fn keep_entries<T>(
    entries: &mut Option<std::collections::BTreeMap<Identifier, T>>,
    keep: impl Fn(&Identifier, &T) -> bool,
) {
    if let Some(held) = entries {
        let before = held.len();
        held.retain(|id, value| keep(id, value));
        if held.is_empty() && before > 0 {
            *entries = None;
        }
    }
}

/// Takes from each set of panels those that `leaves` names, and the sets left with fewer than two.
fn keep_sets(sets: &mut Option<Vec<Vec<Identifier>>>, leaves: &dyn Fn(&Identifier) -> bool) {
    for set in sets.iter_mut().flatten() {
        set.retain(|panel| !leaves(panel));
    }
    let distinct = |set: &Vec<Identifier>| set.iter().collect::<BTreeSet<_>>().len();
    keep_in(sets, |set| distinct(set) >= 2);
}
