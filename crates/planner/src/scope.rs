//! What filters the data of a panel: the filters of the dashboard that reach it, its own, the
//! selections of the reader and what its tab received (DSH-2, SEL-2, CON-2.16, CON-3.18).

use ceyx_contracts::document::{Identifier, JsonPointer, Node};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    DashboardFilter, DashboardFilterScopeLevel, Date, ViewStateDocument, ViewStateFilterValue,
    ViewStateFilterValueForm, ViewStateSelection, ViewStateSelectionKind,
    ViewStateTabReceivedPathItemMember,
};

use crate::body::Body;
use crate::clause::{Clause, Days, Operator, Test, unfit};
use crate::context::Context;
use crate::layout::{is_in_group, value_of};
use crate::model::{Item, Named, Reach};
use crate::nodes::{boolean, items, member, text};

/// A panel, as the filters see it.
pub(crate) struct Filtered<'a> {
    /// Its identifier.
    pub(crate) id: &'a str,
    /// Its tab.
    pub(crate) tab: Option<&'a Identifier>,
    /// What its data has.
    pub(crate) reach: Reach<'a>,
    /// The fields it is divided by, which a selection of one of them never filters (SEL-2.4).
    pub(crate) divided_by: Vec<Item<'a>>,
    /// Whether it takes the selections of the others (SEL-2.5).
    pub(crate) receives: bool,
}

/// What filters the data of a panel.
#[derive(Clone, Debug, Default)]
pub(crate) struct Scope<'a> {
    /// The conditions, in a fixed order.
    pub(crate) clauses: Vec<Clause<'a>>,
    /// The required filters that have no value: nothing is asked (DSH-2.16).
    pub(crate) waiting: Vec<Identifier>,
}

impl<'a> Context<'a> {
    /// What filters the panel `panel`, whose body is `body`.
    ///
    /// # Errors
    ///
    /// `CYX_CON_OPERATOR_TYPE` for a value that is not one of its field, and
    /// `CYX_CON_VALUE_INVALID` for a range out of the calendar.
    pub(crate) fn scope_of(
        &self,
        panel: &Filtered<'a>,
        body: &Body<'a>,
    ) -> Result<Scope<'a>, Failure> {
        let own_range = self.own_range(body)?;
        let mut scope = Scope::default();
        // The range of the panel takes the place of the date filter on its field (DSH-2.34).
        let is_replaced = |field: Item<'a>| own_range.iter().any(|own| own.field == field);
        scope.clauses.extend(own_range.iter().cloned());
        for (position, filter) in self.input.definition.filters.iter().flatten().enumerate() {
            let field = self.field_for(filter, &panel.reach);
            let Some(field) = field.filter(|_| self.is_in_scope(filter, panel)) else {
                continue;
            };
            if is_replaced(field) {
                continue;
            }
            let origin = JsonPointer::root().property("filters").index(position);
            match value_of(self.input.view, &filter.id) {
                Some(value) => scope.clauses.push(self.clause(field, value, origin)?),
                None if filter.required == Some(true) => scope.waiting.push(filter.id.clone()),
                None => {}
            }
        }
        self.add_own(body, &mut scope)?;
        self.add_received(panel, &mut scope)?;
        for selection in self.input.view.selections.iter().flatten() {
            self.add_selection(selection, panel, &mut scope);
        }
        Ok(scope)
    }

    /// The range of dates of the panel itself.
    fn own_range(&self, body: &Body<'a>) -> Result<Option<Clause<'a>>, Failure> {
        let Some(range) = member(body.data, "date_range") else {
            return Ok(None);
        };
        let field = member(range, "field").and_then(Named::read);
        let Some(field) = field.and_then(|name| self.model.field(name)) else {
            return Ok(None);
        };
        Ok(Some(Clause {
            field,
            test: Test::Days(self.today.range(range)?),
            origin: body.origin.property("date_range"),
        }))
    }

    /// Adds the filters of the panel itself.
    fn add_own(&self, body: &Body<'a>, scope: &mut Scope<'a>) -> Result<(), Failure> {
        for (position, filter) in items(body.data, "filters").iter().enumerate() {
            let field = member(filter, "field").and_then(Named::read);
            let Some(field) = field.and_then(|name| self.model.field(name)) else {
                continue;
            };
            let operator = text(filter, "operator").and_then(Operator::read);
            scope.clauses.push(Clause {
                field,
                test: Test::Values(
                    operator.ok_or_else(unfit)?,
                    items(filter, "values").to_vec(),
                ),
                origin: body.origin.property("filters").index(position),
            });
        }
        Ok(())
    }

    /// Adds what the drill or the button that opened the tab of `panel` passed to it (TBL-10.9).
    fn add_received(&self, panel: &Filtered<'a>, scope: &mut Scope<'a>) -> Result<(), Failure> {
        let view: &'a ViewStateDocument = self.input.view;
        let tab = view.tab.as_ref().filter(|tab| Some(&tab.id) == panel.tab);
        let Some(received) = tab.and_then(|tab| tab.received.as_ref()) else {
            return Ok(());
        };
        let field_of = |reference: &str, id: &Option<String>| {
            let name = Named {
                reference,
                id: id.as_deref(),
            };
            self.model
                .field(name)
                .filter(|field| panel.reach.has(*field))
        };
        for filter in received.filters.iter().flatten() {
            let has_value = filter.value.form != ViewStateFilterValueForm::All;
            let field = field_of(&filter.field.reference, &filter.field.id);
            if let Some(field) = field.filter(|_| has_value) {
                let clause = self.clause(field, &filter.value, JsonPointer::root())?;
                scope.clauses.push(clause);
            }
        }
        for step in received.path.iter().flatten() {
            if let Some(field) = field_of(&step.field.reference, &step.field.id) {
                let member = match &step.member {
                    ViewStateTabReceivedPathItemMember::Text(text) => Node::Text(text.clone()),
                    ViewStateTabReceivedPathItemMember::Boolean(value) => Node::Boolean(*value),
                };
                scope.clauses.push(Clause {
                    field,
                    test: Test::Values(Operator::Is, vec![member]),
                    origin: JsonPointer::root(),
                });
            }
        }
        Ok(())
    }

    /// Adds `selection`, when it filters `panel` (SEL-2).
    fn add_selection(
        &self,
        selection: &'a ViewStateSelection,
        panel: &Filtered<'a>,
        scope: &mut Scope<'a>,
    ) {
        let node = &selection.as_read;
        let source = text(node, "panel").unwrap_or_default();
        let filters = text(node, "mode") == Some("filter");
        if !filters || source == panel.id || !self.is_related(source, panel) {
            return;
        }
        let mut add = |of: &'a Node, test: Option<Test>| {
            let name = member(of, "field").and_then(Named::read);
            let field = name.and_then(|name| self.model.field(name));
            let is_reached =
                |field: &Item<'a>| panel.reach.has(*field) && !panel.divided_by.contains(field);
            if let Some((field, test)) = field.filter(is_reached).zip(test) {
                let origin = JsonPointer::root();
                scope.clauses.push(Clause {
                    field,
                    test,
                    origin,
                });
            }
        };
        match selection.kind {
            ViewStateSelectionKind::Members => {
                let of = |name, operator| {
                    let members = items(node, name);
                    (!members.is_empty()).then(|| Test::Values(operator, members.to_vec()))
                };
                let test = of("values", Operator::OneOf);
                add(node, test.or_else(|| of("all_except", Operator::NoneOf)));
            }
            ViewStateSelectionKind::Range => add(node, between(node)),
            ViewStateSelectionKind::Area => {
                for of_axis in items(node, "fields") {
                    add(of_axis, between(of_axis));
                }
            }
        }
    }

    /// Whether a selection made in the panel `source` reaches `panel`: by default every panel sends
    /// to those of its tab and receives from them (SEL-2.5).
    fn is_related(&self, source: &str, panel: &Filtered<'a>) -> bool {
        let interactions = self.input.definition.interactions.as_ref();
        let relations = interactions.and_then(|all| all.cross_filter.as_ref());
        let written = relations
            .into_iter()
            .flatten()
            .find(|relation| relation.from.as_str() == source && relation.to.as_str() == panel.id);
        written.map_or_else(
            || {
                let is_beside = self
                    .placed
                    .get(source)
                    .is_some_and(|placed| placed.tab.is_some() && placed.tab == panel.tab);
                is_beside && panel.receives && self.sends(source)
            },
            |relation| relation.on,
        )
    }

    /// Whether the panel `source` sends its selections.
    fn sends(&self, source: &str) -> bool {
        self.panels.get(source).is_none_or(|(_, panel)| {
            let behavior = member(&panel.as_read, "behavior");
            let relation = behavior.and_then(|behavior| member(behavior, "cross_filter"));
            relation.and_then(|relation| boolean(relation, "sends")) != Some(false)
        })
    }

    /// The field of `filter` that the data of a panel has: the first of its equivalents
    /// (CON-2.6). A parameter of the model filters nothing yet (DSH-2.6).
    pub(crate) fn field_for(
        &self,
        filter: &'a DashboardFilter,
        reach: &Reach<'a>,
    ) -> Option<Item<'a>> {
        let mut fields = filter.fields.iter().flatten().filter_map(|field| {
            self.model.field(Named {
                reference: &field.reference,
                id: field.id.as_deref(),
            })
        });
        fields.find(|field| reach.has(*field))
    }

    /// Whether `panel` is in the scope of `filter` (DSH-2.28).
    fn is_in_scope(&self, filter: &DashboardFilter, panel: &Filtered<'a>) -> bool {
        let names = |list: &Option<Vec<Identifier>>| {
            list.iter().flatten().any(|id| id.as_str() == panel.id)
        };
        let target = filter.scope.target.as_ref().map(Identifier::as_str);
        let tab = panel.tab.map(Identifier::as_str);
        let is_of_level = match filter.scope.level {
            DashboardFilterScopeLevel::Dashboard => true,
            DashboardFilterScopeLevel::TabGroup => target.zip(tab).is_some_and(|(group, tab)| {
                is_in_group(&self.input.definition.structure, group, tab)
            }),
            DashboardFilterScopeLevel::Tab => target.is_some() && target == tab,
            DashboardFilterScopeLevel::Panel => target == Some(panel.id),
        };
        (is_of_level || names(&filter.scope.add)) && !names(&filter.scope.remove)
    }

    /// The condition of `value` on `field` (CON-8.10).
    pub(crate) fn clause(
        &self,
        field: Item<'a>,
        value: &ViewStateFilterValue,
        origin: JsonPointer,
    ) -> Result<Clause<'a>, Failure> {
        use ViewStateFilterValueForm as Form;
        let node = &value.as_read;
        let one = |name| member(node, name).cloned().into_iter().collect::<Vec<_>>();
        let day = |name| text(node, name).map(|text| Date::parse(text).ok_or_else(unfit));
        let test = match value.form {
            Form::Values => Test::Values(Operator::OneOf, items(node, "values").to_vec()),
            Form::AllExcept => Test::Values(Operator::NoneOf, items(node, "values").to_vec()),
            Form::Value => Test::Values(Operator::Is, one("value")),
            Form::Relative if field.has_days() => Test::Days(self.today.relative(node)?),
            Form::Range | Form::AtLeast | Form::AtMost if field.has_days() => Test::Days(Days {
                from: day("from").transpose()?,
                to: day("to").transpose()?,
                length: None,
            }),
            Form::Range => Test::Values(Operator::Between, [one("from"), one("to")].concat()),
            Form::AtLeast => Test::Values(Operator::AtLeast, one("from")),
            Form::AtMost => Test::Values(Operator::AtMost, one("to")),
            Form::All | Form::Relative => return Err(unfit()),
        };
        Ok(Clause {
            field,
            test,
            origin,
        })
    }
}

/// The test of a range brushed on an axis, whose ends are in `node`.
fn between(node: &Node) -> Option<Test> {
    let ends = [member(node, "from")?.clone(), member(node, "to")?.clone()];
    Some(Test::Values(Operator::Between, ends.to_vec()))
}
