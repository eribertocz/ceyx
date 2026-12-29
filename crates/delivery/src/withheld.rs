//! What a person does not receive of a dashboard (ROL-4.1): a figure never changes its meaning in
//! silence, and what is only offered goes without a trace.

use std::collections::BTreeSet;

use ceyx_contracts::document::{Identifier, Node};
use ceyx_contracts::generated::{
    DashboardChoice, DashboardDocument, DashboardFilter, DashboardInteractionsButtonTargetsItem,
    DashboardNode, DashboardPanel, DashboardPanelChange, DashboardState, PanelDocument,
    write_dashboard,
};

use crate::conditions::{Decided, DefaultView, integer};
use crate::layout::{add_held, bodies, id_of, navigated, panels_of_tabs, placements_in, reached};
use crate::panel::{Panel, asks, offered};
use crate::seen::{Seen, same_item};
use crate::tree::{identifier, identifier_in, items, member, member_at, text};

/// What a person does not receive of a dashboard, by `id`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Withheld {
    /// The panels of which only what they are is received.
    pub(crate) emptied: BTreeSet<Identifier>,
    /// The panels received without their drill.
    pub(crate) undrilled: BTreeSet<Identifier>,
    /// The panels that go with their placement.
    pub(crate) panels: BTreeSet<Identifier>,
    /// The filters that go.
    pub(crate) filters: BTreeSet<Identifier>,
    /// The choices that go.
    pub(crate) choices: BTreeSet<Identifier>,
    /// The tabs that go.
    pub(crate) tabs: BTreeSet<Identifier>,
    /// The tab groups that go.
    pub(crate) groups: BTreeSet<Identifier>,
    /// The named views that go.
    pub(crate) views: BTreeSet<Identifier>,
    /// The tab that stays, empty, because no other would be left.
    pub(crate) last_tab: Option<Identifier>,
}

impl Withheld {
    /// What the person who sees `seen` does not receive of `dashboard`.
    pub(crate) fn of(dashboard: &DashboardDocument, seen: &Seen) -> Self {
        let mut withheld = Self::default();
        if !seen.hides_in(&write_dashboard(dashboard)) {
            return withheld;
        }
        for body in bodies(dashboard) {
            let (left, state) = offered(body, seen);
            if state == Panel::Emptied {
                withheld.emptied.insert(body.id.clone());
            } else if has_drill(body) && !has_drill(&left) {
                withheld.undrilled.insert(body.id.clone());
            }
        }
        withheld.empty_opened(dashboard, seen);
        // Each round takes away what names what the one before took: it only grows, so it ends.
        loop {
            let before = withheld.clone();
            withheld.withhold_filters(dashboard, seen);
            withheld.withhold_choices(dashboard, seen);
            withheld.withhold_places(dashboard);
            withheld.withhold_views(dashboard, seen);
            withheld.withhold_targets(dashboard);
            if withheld == before {
                break;
            }
        }
        withheld.keep_a_tab(dashboard);
        withheld
    }

    /// Whether the figures of the panel `id` are not received.
    pub(crate) fn has_no_figures(&self, id: &Identifier) -> bool {
        self.emptied.contains(id) || self.panels.contains(id)
    }

    /// Whether `id` is of something that goes.
    pub(crate) fn is_gone(&self, id: &Identifier) -> bool {
        [
            &self.panels,
            &self.filters,
            &self.choices,
            &self.tabs,
            &self.groups,
            &self.views,
        ]
        .iter()
        .any(|gone| gone.contains(id))
    }

    /// The conditions decided by what goes, in the default view of `dashboard`.
    pub(crate) const fn decided<'a>(&'a self, dashboard: &'a DashboardDocument) -> Decided<'a> {
        Decided {
            view: DefaultView(dashboard),
            filters: &self.filters,
            choices: &self.choices,
        }
    }

    /// Takes the figures of the panels `ids`, which would show others under the same title: of those
    /// that ask for some, and of those linked to the library, which may.
    fn empty(&mut self, dashboard: &DashboardDocument, ids: &BTreeSet<Identifier>) {
        let asking = dashboard.panels.iter().filter(|panel| match panel {
            DashboardPanel::LinkedPanel(_) => true,
            DashboardPanel::CeyxPanel(body) => asks(body),
        });
        let emptied = asking.map(id_of).filter(|id| ids.contains(*id)).cloned();
        self.emptied.extend(emptied);
    }

    /// Takes the figures of the panels that open changed by an item the person may not see: without
    /// it they would show others under the same title.
    fn empty_opened(&mut self, dashboard: &DashboardDocument, seen: &Seen) {
        let view = dashboard.default_view.as_ref();
        let changes = view.and_then(|view| view.panels.as_ref());
        let hidden = changes
            .into_iter()
            .flatten()
            .filter(|(_, change)| hides_in_change(change, seen))
            .map(|(panel, _)| panel.clone())
            .collect();
        self.empty(dashboard, &hidden);
    }

    /// Whether `filter` goes: it names something the person may not see, or what it reaches goes.
    fn withholds(&self, filter: &DashboardFilter, seen: &Seen) -> bool {
        let fields = filter.fields.iter().flatten().chain(&filter.parameter);
        let mut hidden = fields.map(|item| seen.item(&item.reference, item.id.as_deref()));
        let target = filter.scope.target.as_ref();
        hidden.any(|is_seen| !is_seen) || target.is_some_and(|target| self.is_gone(target))
    }

    /// Takes the filters, and the figures they decided: those of a filter that had to have a value or
    /// had one.
    fn withhold_filters(&mut self, dashboard: &DashboardDocument, seen: &Seen) {
        for filter in dashboard.filters.iter().flatten() {
            if self.filters.contains(&filter.id) || !self.withholds(filter, seen) {
                continue;
            }
            self.filters.insert(filter.id.clone());
            let has_value = DefaultView(dashboard).filter(&filter.id).is_some();
            if has_value || filter.required == Some(true) {
                self.empty(dashboard, &reached(dashboard, &filter.scope));
            }
        }
    }

    /// Takes the choices with an option the person may not see, and those that act on no panel any
    /// more.
    fn withhold_choices(&mut self, dashboard: &DashboardDocument, seen: &Seen) {
        for choice in dashboard.choices.iter().flatten() {
            let Some(id) = identifier_in(&choice.as_read, "id") else {
                continue;
            };
            if self.choices.contains(&id) {
                continue;
            }
            let targets = items(&choice.as_read, "targets");
            if seen.hides_in(&choice.as_read) {
                let changed = changed_targets(dashboard, choice, &id);
                self.empty(dashboard, &changed);
                self.choices.insert(id);
            } else if !targets.is_empty()
                && targets
                    .iter()
                    .filter_map(|target| identifier_in(target, "panel"))
                    .all(|panel| self.has_no_figures(&panel))
            {
                self.choices.insert(id);
            }
        }
    }

    /// Takes the tabs and the placements whose condition can never hold, with their panels, and the
    /// tab groups left without a tab.
    fn withhold_places(&mut self, dashboard: &DashboardDocument) {
        let decided = self.decided(dashboard);
        let never = |tests: Option<&Vec<_>>| decided.never(tests.map(Vec::as_slice));
        let tabs: BTreeSet<Identifier> = dashboard
            .tabs
            .iter()
            .filter(|tab| never(tab.visible_when.as_ref()))
            .map(|tab| tab.id.clone())
            .collect();
        let in_tabs = dashboard
            .tabs
            .iter()
            .flat_map(|tab| tab.placements.iter().flatten())
            .filter(|placement| never(placement.visible_when.as_ref()))
            .map(|placement| placement.panel.clone());
        let in_containers = bodies(dashboard)
            .flat_map(|body| placements_in(&body.as_read))
            .filter(|placement| decided.never_in(placement))
            .filter_map(|placement| identifier_in(placement, "panel"));
        let panels: BTreeSet<Identifier> = in_tabs.chain(in_containers).collect();
        self.tabs.extend(tabs);
        self.panels.extend(panels);
        self.panels.extend(panels_of_tabs(dashboard, &self.tabs));
        add_held(dashboard, &mut self.panels);
        for group in dashboard
            .structure
            .iter()
            .filter_map(|node| node.tab_group.as_ref())
        {
            if !group.children.is_empty() && group.children.iter().all(|node| self.has_gone(node)) {
                self.groups.insert(group.id.clone());
            }
        }
    }

    /// Whether the tab of `node` goes.
    fn has_gone(&self, node: &DashboardNode) -> bool {
        node.tab.as_ref().is_some_and(|tab| self.tabs.contains(tab))
    }

    /// Takes the named views that set something that goes or that the person may not see.
    fn withhold_views(&mut self, dashboard: &DashboardDocument, seen: &Seen) {
        for view in dashboard.views.iter().flatten() {
            if self.sets_withheld(&view.state, seen) {
                self.views.insert(view.id.clone());
            }
        }
    }

    /// Whether `state` sets something that goes, or an item the person may not see.
    fn sets_withheld(&self, state: &DashboardState, seen: &Seen) -> bool {
        let gone = |ids: &BTreeSet<Identifier>, id: &Identifier| ids.contains(id);
        state
            .tab
            .as_ref()
            .is_some_and(|tab| gone(&self.tabs, &tab.id))
            || state
                .filters
                .iter()
                .flatten()
                .any(|(id, _)| gone(&self.filters, id))
            || state
                .choices
                .iter()
                .flatten()
                .any(|(id, _)| gone(&self.choices, id))
            || state
                .panels
                .iter()
                .flatten()
                .any(|(_, change)| hides_in_change(change, seen))
    }

    /// Takes the buttons whose target goes, and the drill into a tab that goes.
    fn withhold_targets(&mut self, dashboard: &DashboardDocument) {
        let Some(interactions) = &dashboard.interactions else {
            return;
        };
        for target in interactions.button_targets.iter().flatten() {
            if self.names_gone(target) {
                self.panels.insert(target.panel.clone());
            }
        }
        for target in interactions.drill_targets.iter().flatten() {
            if target
                .tab
                .as_ref()
                .is_some_and(|tab| self.tabs.contains(tab))
            {
                self.undrilled.insert(target.panel.clone());
            }
        }
    }

    /// Whether the target `target` of a button names something that goes.
    fn names_gone(&self, target: &DashboardInteractionsButtonTargetsItem) -> bool {
        let filters = target.set_filters.iter().flatten().map(|(id, _)| id);
        let mut filters = filters.chain(target.clear_filters.iter().flatten());
        target
            .tab
            .as_ref()
            .is_some_and(|tab| self.tabs.contains(tab))
            || target
                .view
                .as_ref()
                .is_some_and(|view| self.views.contains(view))
            || filters.any(|filter| self.filters.contains(filter))
    }

    /// Keeps the first tab of the navigation, empty, when none would be left.
    fn keep_a_tab(&mut self, dashboard: &DashboardDocument) {
        let tabs = navigated(dashboard);
        if !tabs.iter().all(|tab| self.tabs.contains(tab)) {
            return;
        }
        let first = dashboard.structure.iter().find_map(first_tab);
        if let Some(first) = first {
            self.tabs.remove(&first);
            self.groups
                .retain(|group| !holds_tab(dashboard, group, &first));
            self.last_tab = Some(first);
        }
    }
}

/// The first tab under `node`.
fn first_tab(node: &DashboardNode) -> Option<Identifier> {
    let group = node.tab_group.as_ref();
    node.tab
        .clone()
        .or_else(|| group?.children.iter().find_map(first_tab))
}

/// Whether the tab group `group` of `dashboard` holds the tab `tab`.
fn holds_tab(dashboard: &DashboardDocument, group: &Identifier, tab: &Identifier) -> bool {
    let groups = dashboard
        .structure
        .iter()
        .filter_map(|node| node.tab_group.as_ref());
    let mut children = groups
        .filter(|each| each.id == *group)
        .flat_map(|each| &each.children);
    children.any(|child| child.tab.as_ref() == Some(tab))
}

/// Whether `panel` has a drill.
fn has_drill(panel: &PanelDocument) -> bool {
    member_at(&panel.as_read, &["behavior", "drill"]).is_some()
}

/// Whether `change`, what a view changes in a panel, names an item the person may not see.
pub(crate) fn hides_in_change(change: &DashboardPanelChange, seen: &Seen) -> bool {
    let areas = change.areas.iter();
    let in_areas =
        areas.flat_map(|areas| areas.rows.iter().chain(&areas.columns).chain(&areas.values));
    let mut named = in_areas.chain(&change.breakdown);
    named.any(|item| !seen.item(&item.reference, item.id.as_deref()))
}

/// The panels of `dashboard` that show, on opening, another item than their own because of `choice`,
/// of the `id` `id`: without it they would show other figures.
fn changed_targets(
    dashboard: &DashboardDocument,
    choice: &DashboardChoice,
    id: &Identifier,
) -> BTreeSet<Identifier> {
    let options = items(&choice.as_read, "options");
    let in_force = DefaultView(dashboard)
        .option(id)
        .and_then(|position| usize::try_from(position).ok())
        .and_then(|position| options.get(position))
        .and_then(|option| member(option, "item"));
    items(&choice.as_read, "targets")
        .iter()
        .filter_map(|target| {
            let panel = identifier_in(target, "panel")?;
            (!same_item(own_item(dashboard, &panel, target), in_force)).then_some(panel)
        })
        .collect()
}

/// The item the panel `panel` of `dashboard` has at the place `target` names.
fn own_item<'a>(
    dashboard: &'a DashboardDocument,
    panel: &Identifier,
    target: &Node,
) -> Option<&'a Node> {
    let body = bodies(dashboard).find(|body| body.id == *panel)?;
    let position = usize::try_from(integer(member(target, "position"))?).ok()?;
    let places = member_at(&body.as_read, &["data", "places"])?;
    let item = items(places, text(target, "place")?).get(position)?;
    member(item, "metric").or_else(|| member(item, "field"))
}

/// The images only panels that go name.
pub(crate) fn images_gone(
    dashboard: &DashboardDocument,
    gone: &BTreeSet<Identifier>,
) -> BTreeSet<Identifier> {
    let named = |is_gone: bool| -> BTreeSet<Identifier> {
        bodies(dashboard)
            .filter(|body| gone.contains(&body.id) == is_gone)
            .filter_map(|body| member(&body.as_read, "image").and_then(identifier))
            .collect()
    };
    named(true).difference(&named(false)).cloned().collect()
}
