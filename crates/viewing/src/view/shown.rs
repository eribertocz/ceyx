//! Which panels a view state shows on a screen (CON-2.7, CON-9.6).

use std::collections::{BTreeMap, BTreeSet};

use ceyx_contracts::document::{Identifier, Node};
use ceyx_contracts::generated::{
    DashboardDocument, PanelRequestScreen, ViewStateDocument, write_dashboard, write_view_state,
};

use super::applied::option_of;
use super::node::{identifier, integer, items, member, text};

/// The panels and the filters an ask may name.
#[derive(Debug)]
pub(crate) struct ShownPanels {
    /// The panels of the version that no condition hides, each with its type.
    panels: BTreeMap<Identifier, String>,
    /// The filters of the version.
    filters: BTreeSet<Identifier>,
}

/// What a condition looks at: never at data.
struct Conditions<'a> {
    /// The view state that applies.
    view: &'a Node,
    /// The screen.
    screen: PanelRequestScreen,
}

impl Conditions<'_> {
    /// Whether every test of `visible_when` of `node`, a tab or a placement, holds.
    fn show(&self, node: &Node) -> bool {
        items(node, "visible_when")
            .iter()
            .all(|test| self.holds(test))
    }

    /// Whether `test` holds; a test nobody knows does not (PRI-6).
    fn holds(&self, test: &Node) -> bool {
        let value = |name: &str| {
            let filter = identifier(test, name)?;
            Some(member(self.view, "filters").and_then(|filters| member(filters, filter.as_str())))
        };
        if let Some(value) = value("filter_has_value") {
            return has_value(value);
        }
        if let Some(value) = value("filter_has_no_value") {
            return !has_value(value);
        }
        if let Some(value) = value("filter_has_one_value") {
            return has_one_value(value);
        }
        if let Some(choice) = member(test, "choice_is") {
            let option = integer(choice, "option");
            let chosen = identifier(choice, "choice").and_then(|id| option_of(self.view, &id));
            return option.is_some() && option == chosen;
        }
        text(test, "screen_is") == Some(self.screen.as_str())
    }
}

/// Whether the filter value `value` is one: "all" is none.
fn has_value(value: Option<&Node>) -> bool {
    value
        .and_then(|value| text(value, "form"))
        .is_some_and(|form| form != "all")
}

/// Whether the filter value `value` is exactly one member.
fn has_one_value(value: Option<&Node>) -> bool {
    value.is_some_and(|value| match text(value, "form") {
        Some("value") => true,
        Some("values") => items(value, "values").len() == 1,
        _ => false,
    })
}

impl ShownPanels {
    /// Those of `definition` in the state `view`, on `screen`. A panel is hidden when every place it
    /// has is: its own condition does not hold, or that of the tab or of the container that holds it.
    pub(crate) fn of(
        definition: &DashboardDocument,
        view: &ViewStateDocument,
        screen: PanelRequestScreen,
    ) -> Self {
        let dashboard = write_dashboard(definition);
        let view = write_view_state(view);
        let conditions = Conditions {
            view: &view,
            screen,
        };
        let typed = items(&dashboard, "panels").iter().filter_map(|panel| {
            let r#type = text(panel, "type").unwrap_or_default();
            Some((identifier(panel, "id")?, r#type.to_owned()))
        });
        let mut panels: BTreeMap<Identifier, String> = typed.collect();
        let mut hidden = BTreeSet::new();
        for tab in items(&dashboard, "tabs") {
            let is_shown = conditions.show(tab);
            for placement in items(tab, "placements") {
                if let Some(panel) = identifier(placement, "panel")
                    && !(is_shown && conditions.show(placement))
                {
                    hidden.insert(panel);
                }
            }
        }
        for container in items(&dashboard, "panels") {
            let is_hidden =
                identifier(container, "id").is_some_and(|container| hidden.contains(&container));
            let parts = items(container, "parts").iter();
            let placements = items(container, "placements")
                .iter()
                .chain(parts.flat_map(|part| items(part, "placements")));
            for placement in placements {
                if let Some(panel) = identifier(placement, "panel")
                    && (is_hidden || !conditions.show(placement))
                {
                    hidden.insert(panel);
                }
            }
        }
        panels.retain(|panel, _| !hidden.contains(panel));
        Self {
            panels,
            filters: items(&dashboard, "filters")
                .iter()
                .filter_map(|filter| identifier(filter, "id"))
                .collect(),
        }
    }

    /// Whether the panel `panel` is of the version, and shown.
    pub(crate) fn has_panel(&self, panel: &Identifier) -> bool {
        self.panels.contains_key(panel)
    }

    /// The type of the panel `panel` of the version.
    pub(crate) fn type_of(&self, panel: &Identifier) -> Option<&str> {
        self.panels.get(panel).map(String::as_str)
    }

    /// Whether the filter `filter` is of the version.
    pub(crate) fn has_filter(&self, filter: &Identifier) -> bool {
        self.filters.contains(filter)
    }
}
