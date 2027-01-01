//! What planning a call looks at, read once for all its asks.

use std::collections::HashMap;

use ceyx_contracts::document::JsonPointer;
use ceyx_contracts::generated::{DashboardPanel, PanelDocument};

use crate::input::PlanInput;
use crate::layout::{Placed, placed};
use crate::model::Model;
use crate::periods::Today;

/// The input of a plan, with its lists by their names.
pub(crate) struct Context<'a> {
    /// The input.
    pub(crate) input: PlanInput<'a>,
    /// The catalog.
    pub(crate) model: Model<'a>,
    /// The calendar of the session.
    pub(crate) today: Today<'a>,
    /// Where each panel is.
    pub(crate) placed: HashMap<&'a str, Placed<'a>>,
    /// The panels of the definition, each with its position. One linked to the library has no body
    /// here.
    pub(crate) panels: HashMap<&'a str, (usize, &'a PanelDocument)>,
}

impl<'a> Context<'a> {
    /// The context of `input`, whose days are those of `today`.
    pub(crate) fn new(input: PlanInput<'a>, today: Today<'a>) -> Self {
        let panels = input.definition.panels.iter().enumerate();
        let with_body = panels.filter_map(|(position, panel)| match panel {
            DashboardPanel::CeyxPanel(panel) => Some((panel.id.as_str(), (position, &**panel))),
            DashboardPanel::LinkedPanel(_) => None,
        });
        Self {
            input,
            model: Model::new(input.catalog),
            today,
            placed: placed(input.definition, input.view, input.request.screen),
            panels: with_body.collect(),
        }
    }

    /// Where the panel `id` is. One placed nowhere is in the version all the same (CON-2.8).
    pub(crate) fn place_of(&self, id: &str) -> Placed<'a> {
        self.placed.get(id).cloned().unwrap_or_default()
    }

    /// The place in the definition of the panel at `position`.
    pub(crate) fn origin_of(position: usize) -> JsonPointer {
        JsonPointer::root().property("panels").index(position)
    }
}
