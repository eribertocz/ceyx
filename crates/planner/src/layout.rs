//! Where each panel of a dashboard is, and whether its conditions show it (CON-2.7, CON-2.14).

use std::collections::HashMap;

use ceyx_contracts::document::{Identifier, Node};
use ceyx_contracts::generated::{
    DashboardConditionTest, DashboardConditionTestScreenIs, DashboardDocument, DashboardNode,
    DashboardPanel, DashboardTab, PanelRequestScreen, ViewStateDocument, ViewStateFilterValue,
    ViewStateFilterValueForm,
};

use crate::nodes::{count, items, member, text};

/// The place of a panel among the others: its tab, its row and its column, then those inside its
/// container. The order of these is the reading order (CON-9.3).
pub(crate) type ReadingPlace = Vec<usize>;

/// Where a panel is.
#[derive(Clone, Debug, Default)]
pub(crate) struct Placed<'a> {
    /// Its place in the reading order.
    pub(crate) place: ReadingPlace,
    /// Its tab.
    pub(crate) tab: Option<&'a Identifier>,
    /// Whether a condition hides it, or what it is in.
    pub(crate) is_hidden: bool,
}

/// The state the conditions of a dashboard look at.
struct Shown<'a> {
    /// The definition.
    definition: &'a DashboardDocument,
    /// The state.
    view: &'a ViewStateDocument,
    /// The screen.
    screen: PanelRequestScreen,
}

/// The position of the option taken in the choice `id`: that of `view`, or its default.
pub(crate) fn option_of(
    definition: &DashboardDocument,
    view: &ViewStateDocument,
    id: &str,
) -> Option<usize> {
    let of_view = view.choices.iter().flatten();
    let taken = of_view
        .filter(|(choice, _)| choice.as_str() == id)
        .find_map(|(_, position)| usize::try_from(position.get()).ok());
    taken.or_else(|| {
        let mut choices = definition.choices.iter().flatten();
        let choice = choices.find(|choice| text(&choice.as_read, "id") == Some(id))?;
        count(&choice.as_read, "default")
    })
}

/// The value of the filter `id`, when it has one: "All" is none (CON-8.10).
pub(crate) fn value_of<'a>(
    view: &'a ViewStateDocument,
    id: &Identifier,
) -> Option<&'a ViewStateFilterValue> {
    let value = view.filters.as_ref()?.get(id)?;
    (value.form != ViewStateFilterValueForm::All).then_some(value)
}

/// Where each panel of `definition` is.
pub(crate) fn placed<'a>(
    definition: &'a DashboardDocument,
    view: &'a ViewStateDocument,
    screen: PanelRequestScreen,
) -> HashMap<&'a str, Placed<'a>> {
    let shown = Shown {
        definition,
        view,
        screen,
    };
    let containers: HashMap<&str, &Node> = definition
        .panels
        .iter()
        .filter_map(|panel| match panel {
            DashboardPanel::CeyxPanel(panel) => Some((panel.id.as_str(), &panel.as_read)),
            DashboardPanel::LinkedPanel(_) => None,
        })
        .collect();
    let mut found = HashMap::new();
    for (position, tab) in definition.tabs.iter().enumerate() {
        shown.add_tab(position, tab, &containers, &mut found);
    }
    found
}

impl<'a> Shown<'a> {
    /// Adds the panels of `tab`, the one at `position`, and those of its containers.
    fn add_tab(
        &self,
        position: usize,
        tab: &'a DashboardTab,
        containers: &HashMap<&'a str, &'a Node>,
        found: &mut HashMap<&'a str, Placed<'a>>,
    ) {
        let is_tab_hidden = !self.all_hold(tab.visible_when.as_deref());
        for placement in tab.placements.iter().flatten() {
            let cell = |value: ceyx_contracts::document::SafeInteger| {
                usize::try_from(value.get()).unwrap_or_default()
            };
            let place = vec![position, cell(placement.row), cell(placement.column)];
            let is_hidden = is_tab_hidden || !self.all_hold(placement.visible_when.as_deref());
            if let Some(container) = containers.get(placement.panel.as_str()) {
                self.add_inside(container, &place, &tab.id, is_hidden, found);
            }
            let placed = Placed {
                place,
                tab: Some(&tab.id),
                is_hidden,
            };
            found.insert(placement.panel.as_str(), placed);
        }
    }

    /// Adds the panels that the container `node`, at `place`, holds itself or in its parts.
    fn add_inside(
        &self,
        node: &'a Node,
        place: &[usize],
        tab: &'a Identifier,
        is_hidden: bool,
        found: &mut HashMap<&'a str, Placed<'a>>,
    ) {
        let parts = std::iter::once(node).chain(items(node, "parts"));
        for (part, holder) in parts.enumerate() {
            for placement in items(holder, "placements") {
                let Some(panel) = text(placement, "panel") else {
                    continue;
                };
                let cell = |name| count(placement, name).unwrap_or_default();
                let inside = [part, cell("row"), cell("column")];
                let tests = items(placement, "visible_when");
                let placed = Placed {
                    place: place.iter().copied().chain(inside).collect(),
                    tab: Some(tab),
                    is_hidden: is_hidden || !tests.iter().all(|test| self.node_holds(test)),
                };
                found.insert(panel, placed);
            }
        }
    }

    /// Whether every one of `tests` holds.
    fn all_hold(&self, tests: Option<&[DashboardConditionTest]>) -> bool {
        tests
            .unwrap_or_default()
            .iter()
            .all(|test| self.holds(test))
    }

    /// Whether `test` holds: it has one member (CON-2.7).
    fn holds(&self, test: &DashboardConditionTest) -> bool {
        let filter = |id: &Option<Identifier>, holds: fn(usize) -> bool| {
            id.as_ref()
                .is_none_or(|id| holds(self.values_of(id.as_str())))
        };
        let screen = test.screen_is.is_none_or(|screen| {
            self.screen
                == match screen {
                    DashboardConditionTestScreenIs::Computer => PanelRequestScreen::Computer,
                    DashboardConditionTestScreenIs::Tablet => PanelRequestScreen::Tablet,
                    DashboardConditionTestScreenIs::Phone => PanelRequestScreen::Phone,
                }
        });
        let choice = test.choice_is.as_ref().is_none_or(|test| {
            self.has_option(
                test.choice.as_str(),
                usize::try_from(test.option.get()).ok(),
            )
        });
        screen
            && choice
            && filter(&test.filter_has_value, |values| values > 0)
            && filter(&test.filter_has_no_value, |values| values == 0)
            && filter(&test.filter_has_one_value, |values| values == 1)
    }

    /// Whether the test `node`, of a placement inside a container, holds.
    fn node_holds(&self, node: &Node) -> bool {
        let filter = |name, holds: fn(usize) -> bool| {
            text(node, name).is_none_or(|id| holds(self.values_of(id)))
        };
        let screen = text(node, "screen_is").is_none_or(|name| name == self.screen.as_str());
        let choice = member(node, "choice_is").is_none_or(|test| {
            text(test, "choice").is_some_and(|id| self.has_option(id, count(test, "option")))
        });
        screen
            && choice
            && filter("filter_has_value", |values| values > 0)
            && filter("filter_has_no_value", |values| values == 0)
            && filter("filter_has_one_value", |values| values == 1)
    }

    /// Whether the choice `id` has its option at `position`.
    fn has_option(&self, id: &str, position: Option<usize>) -> bool {
        option_of(self.definition, self.view, id) == position
    }

    /// How many values the filter `id` has: none, one, or more, as a range has.
    fn values_of(&self, id: &str) -> usize {
        let value = Identifier::parse(id).and_then(|id| value_of(self.view, &id));
        value.map_or(0, |value| match value.form {
            ViewStateFilterValueForm::All => 0,
            ViewStateFilterValueForm::Value => 1,
            ViewStateFilterValueForm::Values => items(&value.as_read, "values").len(),
            _ => usize::MAX,
        })
    }
}

/// Whether `tab` is in the tab group `group` of `structure`.
pub(crate) fn is_in_group(structure: &[DashboardNode], group: &str, tab: &str) -> bool {
    let holds = |node: &DashboardNode| holds_tab(node, tab);
    structure.iter().any(|node| {
        node.tab_group.as_ref().is_some_and(|found| {
            if found.id.as_str() == group {
                let own = found.own_tab.as_ref().map(Identifier::as_str);
                own == Some(tab) || found.children.iter().any(holds)
            } else {
                is_in_group(&found.children, group, tab)
            }
        })
    })
}

/// Whether `node` is `tab` or a tab group that holds it.
fn holds_tab(node: &DashboardNode, tab: &str) -> bool {
    node.tab.as_ref().is_some_and(|found| found.as_str() == tab)
        || node.tab_group.as_ref().is_some_and(|group| {
            group
                .own_tab
                .as_ref()
                .is_some_and(|own| own.as_str() == tab)
                || group.children.iter().any(|node| holds_tab(node, tab))
        })
}
