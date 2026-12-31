//! What a panel asks for, read from its body (CON-3.9), with the choices and the changes of the
//! reader already in it.

use ceyx_contracts::document::{JsonPointer, Node};
use ceyx_dates::CalendarUnit;

use crate::model::Named;
use crate::nodes::{boolean, count, items, member, text};

/// An item of a place.
#[derive(Clone, Debug)]
pub(crate) struct PlaceItem<'a> {
    /// The name of its place.
    pub(crate) place: &'a str,
    /// Its position in the place.
    pub(crate) position: usize,
    /// Whether it is a metric; otherwise a field.
    pub(crate) is_metric: bool,
    /// Its name in the model.
    pub(crate) name: Named<'a>,
    /// Its level of dates.
    pub(crate) level: Option<CalendarUnit>,
    /// The place of the definition it is written at.
    pub(crate) origin: JsonPointer,
}

/// What a calculation or an order names: an item of a place, or a comparison or a reference value by
/// its identifier (CON-3.9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ItemReference<'a> {
    /// An item.
    Place(&'a str, usize),
    /// What has an identifier.
    Identifier(&'a str),
}

impl<'a> ItemReference<'a> {
    /// The reference the object `node` is.
    pub(crate) fn read(node: &'a Node) -> Option<Self> {
        text(node, "id").map(Self::Identifier).or_else(|| {
            let position = count(node, "position").unwrap_or_default();
            Some(Self::Place(text(node, "place")?, position))
        })
    }
}

/// An order of the author or of the reader.
#[derive(Clone, Copy, Debug)]
pub(crate) struct OrderKey<'a> {
    /// What it orders by.
    pub(crate) by: ItemReference<'a>,
    /// Whether the largest is the first.
    pub(crate) is_descending: bool,
}

impl<'a> OrderKey<'a> {
    /// The order the object `node` is.
    fn read(node: &'a Node) -> Option<Self> {
        Some(Self {
            by: ItemReference::read(member(node, "by")?)?,
            is_descending: text(node, "direction")? == "descending",
        })
    }
}

/// The level of dates named `name` (CON-3.16).
pub(crate) fn level_of(name: &str) -> Option<CalendarUnit> {
    Some(match name {
        "day" => CalendarUnit::Day,
        "week" => CalendarUnit::Week,
        "month" => CalendarUnit::Month,
        "quarter" => CalendarUnit::Quarter,
        "year" => CalendarUnit::Year,
        _ => return None,
    })
}

/// A panel as its body and the state of the view make it.
#[derive(Clone, Debug)]
pub(crate) struct Body<'a> {
    /// The part `data` of the body.
    pub(crate) data: &'a Node,
    /// The options of its type.
    options: Option<&'a Node>,
    /// The place of `data` in the definition.
    pub(crate) origin: JsonPointer,
    /// Its items, place by place, but the empty ones.
    pub(crate) items: Vec<PlaceItem<'a>>,
    /// Its order.
    pub(crate) order: Vec<OrderKey<'a>>,
}

impl<'a> Body<'a> {
    /// The body of the panel `panel`, written at `origin`; `None` when it asks for nothing.
    pub(crate) fn read(panel: &'a Node, origin: &JsonPointer) -> Option<Self> {
        let data = member(panel, "data")?;
        let origin = origin.property("data");
        let mut placed = Vec::new();
        if let Some(Node::Object(places)) = member(data, "places") {
            for (place, _) in places {
                let of_place = origin.property("places").property(place);
                let written = items(member(data, "places")?, place).iter().enumerate();
                placed.extend(written.filter_map(|(position, item)| {
                    read_item(place, position, item, of_place.index(position))
                }));
            }
        }
        Some(Self {
            data,
            options: member(panel, "look").and_then(|look| member(look, "options")),
            origin,
            items: placed,
            order: items(data, "order")
                .iter()
                .filter_map(OrderKey::read)
                .collect(),
        })
    }

    /// The items of the place `place`, in their order.
    pub(crate) fn of_place(&self, place: &str) -> impl Iterator<Item = &PlaceItem<'a>> {
        self.items.iter().filter(move |item| item.place == place)
    }

    /// The item at `position` of `place`.
    pub(crate) fn item_mut(&mut self, place: &str, position: usize) -> Option<&mut PlaceItem<'a>> {
        self.items
            .iter_mut()
            .find(|item| item.place == place && item.position == position)
    }

    /// The number `name` of its options.
    pub(crate) fn option(&self, name: &str) -> Option<usize> {
        count(self.options?, name)
    }

    /// Its top N, when its author set one.
    pub(crate) fn limit(&self) -> Option<usize> {
        count(member(self.data, "limit")?, "count")
    }

    /// What its author ordered the top N by.
    pub(crate) fn limit_order(&self) -> Option<OrderKey<'a>> {
        let by = ItemReference::read(member(member(self.data, "limit")?, "by")?)?;
        Some(OrderKey {
            by,
            is_descending: true,
        })
    }

    /// Whether its values add up to a whole, as the author says (CON-3.19).
    pub(crate) fn has_parts_of_whole(&self) -> bool {
        boolean(self.data, "parts_of_whole") == Some(true)
    }
}

/// The item `node` of `place`; `None` for one its author left empty.
fn read_item<'a>(
    place: &'a str,
    position: usize,
    node: &'a Node,
    origin: JsonPointer,
) -> Option<PlaceItem<'a>> {
    let metric = member(node, "metric");
    Some(PlaceItem {
        place,
        position,
        is_metric: metric.is_some(),
        name: Named::read(metric.or_else(|| member(node, "field"))?)?,
        level: text(node, "date_level").and_then(level_of),
        origin,
    })
}
