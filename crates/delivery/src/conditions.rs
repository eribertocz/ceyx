//! The conditions of tabs and placements (CON-2.7) that name a filter or a choice a person does not
//! receive: each is decided with the default view (ROL-4.1).

use std::collections::BTreeSet;

use ceyx_contracts::document::{Identifier, Node};
use ceyx_contracts::generated::{
    DashboardConditionTest, DashboardDocument, DashboardFilterValue, DashboardFilterValueForm,
};

use crate::tree::{identifier_in, items, member};

/// The values the default view gives the filters and the choices.
pub(crate) struct DefaultView<'a>(pub(crate) &'a DashboardDocument);

impl DefaultView<'_> {
    /// The value of the filter `filter`; `None` without one: "all" is no value.
    pub(crate) fn filter(&self, filter: &Identifier) -> Option<&DashboardFilterValue> {
        let values = self.0.default_view.as_ref()?.filters.as_ref()?;
        values
            .get(filter)
            .filter(|value| value.form != DashboardFilterValueForm::All)
    }

    /// The position of the option in force of the choice `choice`: that of the default view, else its
    /// `default`.
    pub(crate) fn option(&self, choice: &Identifier) -> Option<i64> {
        let view = self.0.default_view.as_ref();
        let chosen = view
            .and_then(|view| view.choices.as_ref())
            .and_then(|choices| choices.get(choice))
            .map(|position| position.get());
        chosen.or_else(|| {
            let choices = self.0.choices.as_ref()?;
            let choice = choices
                .iter()
                .find(|each| identifier_in(&each.as_read, "id").as_ref() == Some(choice))?;
            integer(member(&choice.as_read, "default"))
        })
    }

    /// Whether the filter `filter` has exactly one value.
    fn has_one_value(&self, filter: &Identifier) -> bool {
        self.filter(filter).is_some_and(|value| match value.form {
            DashboardFilterValueForm::Value => true,
            DashboardFilterValueForm::Values => items(&value.as_read, "values").len() == 1,
            _ => false,
        })
    }
}

/// The integer `node` is.
pub(crate) const fn integer(node: Option<&Node>) -> Option<i64> {
    match node {
        Some(Node::Integer(integer)) => Some(integer.get()),
        _ => None,
    }
}

/// One test of a condition.
enum Test {
    /// The filter has a value.
    HasValue(Identifier),
    /// The filter has no value.
    HasNoValue(Identifier),
    /// The filter has one value.
    HasOneValue(Identifier),
    /// The choice has the option at this position.
    ChoiceIs(Identifier, i64),
    /// What the person receives does not change it.
    Other,
}

impl Test {
    /// The test `test`.
    fn of(test: &DashboardConditionTest) -> Self {
        if let Some(filter) = &test.filter_has_value {
            Self::HasValue(filter.clone())
        } else if let Some(filter) = &test.filter_has_no_value {
            Self::HasNoValue(filter.clone())
        } else if let Some(filter) = &test.filter_has_one_value {
            Self::HasOneValue(filter.clone())
        } else if let Some(choice) = &test.choice_is {
            Self::ChoiceIs(choice.choice.clone(), choice.option.get())
        } else {
            Self::Other
        }
    }

    /// The test `node`, in a container (CON-3.15).
    fn of_node(node: &Node) -> Self {
        let choice = || {
            let choice = member(node, "choice_is")?;
            let option = integer(member(choice, "option"))?;
            Some(Self::ChoiceIs(identifier_in(choice, "choice")?, option))
        };
        let filter = |name: &str| identifier_in(node, name);
        filter("filter_has_value")
            .map(Self::HasValue)
            .or_else(|| filter("filter_has_no_value").map(Self::HasNoValue))
            .or_else(|| filter("filter_has_one_value").map(Self::HasOneValue))
            .or_else(choice)
            .unwrap_or(Self::Other)
    }

    /// Whether the test holds in the default view, when it names a filter of `filters` or a choice
    /// of `choices`, which the person does not receive; `None` when it names none.
    fn decided(
        &self,
        view: &DefaultView<'_>,
        filters: &BTreeSet<Identifier>,
        choices: &BTreeSet<Identifier>,
    ) -> Option<bool> {
        match self {
            Self::HasValue(id) if filters.contains(id) => Some(view.filter(id).is_some()),
            Self::HasNoValue(id) if filters.contains(id) => Some(view.filter(id).is_none()),
            Self::HasOneValue(id) if filters.contains(id) => Some(view.has_one_value(id)),
            Self::ChoiceIs(id, option) if choices.contains(id) => {
                Some(view.option(id) == Some(*option))
            }
            _ => None,
        }
    }
}

/// The filters and the choices a person does not receive, and the view that decides for them.
pub(crate) struct Decided<'a> {
    /// The view.
    pub(crate) view: DefaultView<'a>,
    /// The filters.
    pub(crate) filters: &'a BTreeSet<Identifier>,
    /// The choices.
    pub(crate) choices: &'a BTreeSet<Identifier>,
}

impl Decided<'_> {
    /// Whether the test `test` holds, if it is decided.
    pub(crate) fn test(&self, test: &DashboardConditionTest) -> Option<bool> {
        Test::of(test).decided(&self.view, self.filters, self.choices)
    }

    /// Whether the test `test` of a container holds, if it is decided.
    pub(crate) fn test_node(&self, test: &Node) -> Option<bool> {
        Test::of_node(test).decided(&self.view, self.filters, self.choices)
    }

    /// Whether the condition `tests` can never hold for the person.
    pub(crate) fn never(&self, tests: Option<&[DashboardConditionTest]>) -> bool {
        let mut tests = tests.unwrap_or_default().iter();
        tests.any(|test| self.test(test) == Some(false))
    }

    /// Whether the condition of the placement `placement` of a container can never hold.
    pub(crate) fn never_in(&self, placement: &Node) -> bool {
        items(placement, "visible_when")
            .iter()
            .any(|test| self.test_node(test) == Some(false))
    }
}
