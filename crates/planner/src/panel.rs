//! A panel ready to be planned: its body with the choices and the changes of the reader in it, and
//! what filters it.

use ceyx_contracts::document::Node;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    DashboardChoiceKind, PanelType, ViewStateDirection, ViewStatePanelChange,
};

use crate::body::{Body, ItemReference, OrderKey, PlaceItem, level_of};
use crate::context::Context;
use crate::layout::option_of;
use crate::model::{Item, Named, Reach};
use crate::nodes::{boolean, count, items, member, text};
use crate::query::{ChosenPath, Selected, WideQuery};
use crate::scope::{Filtered, Scope};

/// The places whose items divide a panel: a selection of one of their fields never filters it
/// (SEL-2.4).
const DIVIDING: [&str; 2] = ["by", "split_by"];

/// A panel ready to be planned.
pub(crate) struct Panel<'a> {
    /// Its type.
    pub(crate) kind: PanelType,
    /// Its body.
    pub(crate) body: Body<'a>,
    /// What filters it.
    pub(crate) scope: Scope<'a>,
}

/// The refusal of a part that a panel does not have (CON-9.9).
pub(crate) const fn no_such_part() -> Failure {
    Failure::new(ErrorCode::VIEW_PART_INVALID)
}

impl<'a> Context<'a> {
    /// The panel `id`, whose metrics are in the places `of_values`.
    ///
    /// # Errors
    ///
    /// `CYX_VIEW_PART_INVALID` when it asks for nothing, as one the person may not see does not
    /// (ROL-4.2), and as [`Context::scope_of`].
    pub(crate) fn panel(&self, id: &'a str) -> Result<Panel<'a>, Failure> {
        let not_found = || Failure::new(ErrorCode::VIEW_PANEL_NOT_FOUND);
        let (position, panel) = *self.panels.get(id).ok_or_else(not_found)?;
        let origin = Self::origin_of(position);
        let mut body = Body::read(&panel.as_read, &origin).ok_or_else(no_such_part)?;
        let mut kind = panel.r#type;
        self.choose(id, &mut body, &mut kind);
        let changes = self.input.view.panels.as_ref();
        if let Some(change) = changes.and_then(|all| all.iter().find(|(of, _)| of.as_str() == id)) {
            apply(change.1, &mut body, &mut kind);
        }
        let place = self.place_of(id);
        let behavior = member(&panel.as_read, "behavior");
        let relation = behavior.and_then(|behavior| member(behavior, "cross_filter"));
        let in_places = |places: &[&str], is_metric| -> Vec<Item<'a>> {
            let of_places = body.items.iter().filter(|item| {
                item.is_metric == is_metric && (places.is_empty() || places.contains(&item.place))
            });
            of_places.filter_map(|item| self.item_of(item)).collect()
        };
        let filtered = Filtered {
            id,
            tab: place.tab,
            reach: Reach {
                metrics: in_places(&["value", "values"], true),
                fields: in_places(&[], false),
            },
            divided_by: in_places(&DIVIDING, false),
            receives: relation.and_then(|relation| boolean(relation, "receives")) != Some(false),
        };
        let scope = self.scope_of(&filtered, &body)?;
        Ok(Panel { kind, body, scope })
    }

    /// Puts in the panel `id` the options taken in the choices of the dashboard (CON-2.17).
    fn choose(&self, id: &str, body: &mut Body<'a>, kind: &mut PanelType) {
        let definition = self.input.definition;
        for choice in definition.choices.iter().flatten() {
            let node: &'a Node = &choice.as_read;
            let mut targets = items(node, "targets").iter();
            let Some(target) = targets.find(|target| text(target, "panel") == Some(id)) else {
                continue;
            };
            let taken = text(node, "id")
                .and_then(|choice| option_of(definition, self.input.view, choice))
                .and_then(|position| items(node, "options").get(position));
            let Some(option) = taken else {
                continue;
            };
            if choice.kind == DashboardChoiceKind::PanelType {
                let named = text(option, "panel_type").and_then(PanelType::from_text);
                *kind = named.unwrap_or(*kind);
                continue;
            }
            let position = count(target, "position").unwrap_or_default();
            let place = text(target, "place").unwrap_or_default();
            if let Some(item) = body.item_mut(place, position) {
                let name = member(option, "item").and_then(Named::read);
                item.name = name.unwrap_or(item.name);
                item.level = text(option, "date_level").and_then(level_of).or(item.level);
            }
        }
    }

    /// The item of the catalog that `item` names.
    pub(crate) fn item_of(&self, item: &PlaceItem<'a>) -> Option<Item<'a>> {
        if item.is_metric {
            self.model.metric(item.name)
        } else {
            self.model.field(item.name)
        }
    }

    /// The items of `place` as a query selects them, all of one kind.
    ///
    /// # Errors
    ///
    /// `CYX_VIEW_PART_INVALID` when the catalog lacks one of them: Delivery leaves such a panel
    /// without its data (ROL-4.2).
    pub(crate) fn selected(
        &self,
        body: &Body<'a>,
        place: &str,
        is_metric: bool,
    ) -> Result<Vec<Selected<'a>>, Failure> {
        let of_kind = body
            .of_place(place)
            .filter(|item| item.is_metric == is_metric);
        of_kind
            .map(|item| {
                let found = self.item_of(item).ok_or_else(no_such_part)?;
                Ok(Selected {
                    item: found,
                    grain: found.grain(item.level),
                    place: item.place,
                    position: item.position,
                    origin: item.origin.clone(),
                })
            })
            .collect()
    }
}

impl<'a> Body<'a> {
    /// The paths its author chose between two datasets.
    pub(crate) fn paths(&self) -> Vec<ChosenPath<'a>> {
        let read = |node| {
            Some(ChosenPath {
                from: text(node, "from")?,
                to: text(node, "to")?,
                path: text(node, "path")?,
            })
        };
        items(self.data, "paths").iter().filter_map(read).collect()
    }
}

/// Puts in `body` and `kind` what the reader changed (CON-8.13): the order, the level of its dates
/// and the type.
fn apply<'a>(change: &'a ViewStatePanelChange, body: &mut Body<'a>, kind: &mut PanelType) {
    if let Some(order) = &change.order {
        let position = order
            .by
            .position
            .and_then(|at| usize::try_from(at.get()).ok());
        if let Some(place) = order.by.place {
            body.order = vec![OrderKey {
                by: ItemReference::Place(place.as_str(), position.unwrap_or_default()),
                is_descending: order.direction == ViewStateDirection::Descending,
            }];
        }
    }
    if let Some(level) = change.date_level.and_then(|level| level_of(level.as_str())) {
        let dated = body.items.iter_mut().filter(|item| item.level.is_some());
        dated.for_each(|item| item.level = Some(level));
    }
    if let Some(changed) = change.r#type {
        *kind = PanelType::from_text(changed.as_str()).unwrap_or(*kind);
    }
}

/// The order of `query` by `keys`, those of the author or of the reader, or by its first metric, the
/// largest first (CHT-4.6). A calculated column orders nothing (CON-10.11).
pub(crate) fn order_of(
    query: &WideQuery<'_>,
    keys: &[OrderKey<'_>],
    of_limit: Option<OrderKey<'_>>,
) -> Vec<(usize, bool)> {
    let output_of = |key: &OrderKey<'_>| {
        let ItemReference::Place(place, position) = key.by else {
            return None;
        };
        let mut outputs = query.outputs();
        let is_named = |output: &Selected<'_>| output.place == place && output.position == position;
        let output = outputs.position(is_named)?;
        Some((output, key.is_descending))
    };
    let mut order: Vec<(usize, bool)> = Vec::new();
    for found in of_limit.iter().chain(keys).filter_map(output_of) {
        if order.iter().all(|(output, _)| *output != found.0) {
            order.push(found);
        }
    }
    if order.is_empty() && !query.metrics.is_empty() {
        order.push((query.fields.len(), true));
    }
    order
}
