//! The stage `form` (CON-36.2): what the definition alone shows to be unfinished or without effect.

use ceyx_contracts::document::{Identifier, JsonPointer, Node};
use ceyx_contracts::generated::{
    CheckReportNeedKind, DashboardDocument, DashboardFilter, DashboardFilterValueForm,
    DashboardPanelChangeType, PanelDocument, PanelType,
};

use super::found::{Found, Part};
use super::layout::{Layout, tabs_under};
use super::node::{at, identifier_in, items_at, member, member_at, text, walk};
use super::offered::Offered;
use super::rule;

/// The part of the dashboard that an acceptance names by `item`, without a tab or a panel.
pub(super) fn own(item: Option<&Identifier>) -> Part {
    Part {
        item: item.cloned(),
        ..Part::default()
    }
}

/// Whether the default view of `dashboard` gives the filter `filter` a value: "all" is none.
fn has_value(dashboard: &DashboardDocument, filter: &Identifier) -> bool {
    let view = dashboard.default_view.as_ref();
    let values = view.and_then(|view| view.filters.as_ref());
    values
        .and_then(|values| values.get(filter))
        .is_some_and(|value| value.form != DashboardFilterValueForm::All)
}

/// Checks the filter `filter` of `dashboard`, at `pointer`.
fn check_filter(
    (dashboard, layout): (&DashboardDocument, &Layout<'_>),
    filter: &DashboardFilter,
    pointer: &JsonPointer,
    found: &mut Found,
) {
    let part = own(Some(&filter.id));
    if layout.reached(&filter.scope).is_empty() {
        found.add(rule::FILTER_NO_EFFECT, &part, &pointer.property("scope"));
    }
    if filter.locked == Some(true) && !has_value(dashboard, &filter.id) {
        let locked = pointer.property("locked");
        found.add(rule::LOCKED_FILTER_EMPTY, &part, &locked);
    }
}

/// Adds the types of panel that the definition names besides those of its panels, and this Ceyx
/// does not have: an option of a choice, a change of a view.
fn check_types_named(
    dashboard: &DashboardDocument,
    offered: &Offered,
    root: &JsonPointer,
    found: &mut Found,
) {
    let lacks =
        |named: Option<PanelType>| named.is_some_and(|named| !offered.panel_types.contains(&named));
    let kind = CheckReportNeedKind::PanelType;
    let choices = at(root, &["choices"]);
    for (index, choice) in dashboard.choices.iter().flatten().enumerate() {
        let part = own(identifier_in(&choice.as_read, "id").as_ref());
        let options = at(&choices.index(index), &["options"]);
        for (option, node) in items_at(&choice.as_read, &["options"]).iter().enumerate() {
            if lacks(text(node, "panel_type").and_then(PanelType::from_text)) {
                let pointer = options.index(option).property("panel_type");
                found.lacks(rule::TYPE_NOT_AVAILABLE, kind, &part, &pointer);
            }
        }
    }
    let views = dashboard.views.iter().flatten().enumerate();
    let views = views.map(|(index, view)| {
        let pointer = at(&at(root, &["views"]).index(index), &["state", "panels"]);
        (own(Some(&view.id)), &view.state, pointer)
    });
    let default = dashboard.default_view.iter();
    let default = default.map(|state| (own(None), state, at(root, &["default_view", "panels"])));
    for (part, state, pointer) in default.chain(views) {
        for (panel, change) in state.panels.iter().flatten() {
            let named = change.r#type.map(DashboardPanelChangeType::as_str);
            if lacks(named.and_then(PanelType::from_text)) {
                let pointer = at(&pointer, &[panel.as_str(), "type"]);
                found.lacks(rule::TYPE_NOT_AVAILABLE, kind, &part, &pointer);
            }
        }
    }
}

/// Checks the design defaults and the look of `dashboard`.
fn check_look(
    dashboard: &DashboardDocument,
    offered: &Offered,
    root: &JsonPointer,
    found: &mut Found,
) {
    let part = own(None);
    let defaults = root.property("design_defaults");
    if dashboard.design_defaults.get() > offered.design_defaults {
        let kind = CheckReportNeedKind::DesignDefaults;
        found.lacks(rule::TYPE_NOT_AVAILABLE, kind, &part, &defaults);
    } else if dashboard.design_defaults.get() < offered.design_defaults {
        found.add(rule::DESIGN_DEFAULTS_OLD, &part, &defaults);
    }
    let Some(look) = &dashboard.look else {
        return;
    };
    let named = [
        (
            "palette",
            &look.palette,
            offered.palettes,
            CheckReportNeedKind::Palette,
        ),
        (
            "typeface",
            &look.typeface,
            offered.typefaces,
            CheckReportNeedKind::Typeface,
        ),
    ];
    for (name, value, available, kind) in named {
        if value
            .as_deref()
            .is_some_and(|value| !available.contains(&value))
        {
            let pointer = at(root, &["look", name]);
            found.lacks(rule::LOOK_NOT_AVAILABLE, kind, &part, &pointer);
        }
    }
}

/// Checks what the dashboard itself says, but for its panels and its targets.
pub(super) fn check_dashboard(
    (dashboard, layout): (&DashboardDocument, &Layout<'_>),
    offered: &Offered,
    found: &mut Found,
) {
    let root = JsonPointer::root();
    for (index, filter) in dashboard.filters.iter().flatten().enumerate() {
        let pointer = root.property("filters").index(index);
        check_filter((dashboard, layout), filter, &pointer, found);
    }
    for (index, choice) in dashboard.choices.iter().flatten().enumerate() {
        if items_at(&choice.as_read, &["targets"]).is_empty() {
            let part = own(identifier_in(&choice.as_read, "id").as_ref());
            let pointer = root.property("choices").index(index).property("targets");
            found.add(rule::CHOICE_NO_EFFECT, &part, &pointer);
        }
    }
    let navigated = tabs_under(&dashboard.structure);
    let is_sure = |tab: &Identifier| {
        let mut tabs = dashboard.tabs.iter();
        tabs.any(|held| held.id == *tab && held.visible_when.iter().flatten().next().is_none())
    };
    if !navigated.iter().any(is_sure) {
        let structure = root.property("structure");
        found.add(rule::NO_TAB_SHOWN, &own(None), &structure);
    }
    check_types_named(dashboard, offered, &root, found);
    check_look(dashboard, offered, &root, found);
}

/// Checks that the panel `panel`, `part` at `base`, lacks nothing (CON-5.8): `value` is the only
/// place a card needs, and the types that enter later bring their own (CON-36.8).
fn check_complete(
    (dashboard, panel): (&DashboardDocument, &PanelDocument),
    part: &Part,
    base: &JsonPointer,
    found: &mut Found,
) {
    let node = &panel.as_read;
    let mut lacking = Vec::new();
    match panel.r#type {
        PanelType::Placeholder => lacking.push(base.clone()),
        PanelType::Text if items_at(node, &["blocks"]).is_empty() => {
            lacking.push(base.property("blocks"));
        }
        PanelType::Image => {
            let named = identifier_in(node, "image");
            let mut images = dashboard.images.iter().flatten();
            if !images.any(|image| Some(&image.id) == named.as_ref()) {
                lacking.push(base.property("image"));
            }
        }
        PanelType::Kpi if items_at(node, &["data", "places", "value"]).is_empty() => {
            lacking.push(at(base, &["data", "places", "value"]));
        }
        _ => {}
    }
    for (index, layer) in items_at(node, &["data", "layers"]).iter().enumerate() {
        let is_of_regions = text(layer, "type") == Some("map_regions");
        if is_of_regions && member(layer, "boundary_set").is_none() {
            let pointer = at(base, &["data", "layers"]).index(index);
            lacking.push(pointer.property("boundary_set"));
        }
    }
    let layers = items_at(node, &["data", "layers"]).iter().enumerate();
    let layers = layers.map(|(index, layer)| {
        let layer_base = at(base, &["data", "layers"]).index(index);
        (member(layer, "places"), layer_base.property("places"))
    });
    let own = (
        member_at(node, &["data", "places"]),
        at(base, &["data", "places"]),
    );
    for (places, pointer) in std::iter::once(own).chain(layers) {
        let Some(places) = places else { continue };
        walk(places, &pointer, "places", &mut |node, pointer, _| {
            if member(node, "empty").is_some() {
                lacking.push(pointer.clone());
            }
        });
    }
    for pointer in lacking {
        found.add(rule::PANEL_INCOMPLETE, part, &pointer);
    }
}

/// Checks the types of panel, the boundary sets and the addresses that the panel `panel`, `part` at
/// `base`, uses. Until 0.10.0 the administrator's list of hosts is empty, so every address is off
/// it (ADM-2.2).
fn check_available(
    panel: &PanelDocument,
    offered: &Offered,
    (part, base): (&Part, &JsonPointer),
    found: &mut Found,
) {
    let is_available = |named: PanelType| offered.panel_types.contains(&named);
    let kind = CheckReportNeedKind::PanelType;
    if !is_available(panel.r#type) {
        let pointer = base.property("type");
        found.lacks(rule::TYPE_NOT_AVAILABLE, kind, part, &pointer);
    }
    let window = ["behavior", "detail_window", "panel"];
    let inside = member_at(&panel.as_read, &window).and_then(|inside| text(inside, "type"));
    if inside
        .and_then(PanelType::from_text)
        .is_some_and(|named| !is_available(named))
    {
        let pointer = at(base, &window).property("type");
        found.lacks(rule::TYPE_NOT_AVAILABLE, kind, part, &pointer);
    }
    walk(
        &panel.as_read,
        base,
        "",
        &mut |node: &Node, pointer, name| {
            if member(node, "boundary_set").is_some() {
                let pointer = pointer.property("boundary_set");
                found.need(CheckReportNeedKind::BoundarySet, part, &pointer);
            }
            if name == "link" && member(node, "address").is_some() {
                let pointer = pointer.property("address");
                found.lacks(
                    rule::LINK_HOST,
                    CheckReportNeedKind::LinkHost,
                    part,
                    &pointer,
                );
            }
        },
    );
}

/// Checks the panel `panel` of `dashboard`, `part` at `base`, but for its targets.
pub(super) fn check_panel(
    (dashboard, layout): (&DashboardDocument, &Layout<'_>),
    panel: &PanelDocument,
    offered: &Offered,
    (part, base): (&Part, &JsonPointer),
    found: &mut Found,
) {
    check_complete((dashboard, panel), part, base, found);
    check_placed(layout, &panel.id, (part, base), found);
    if !items_at(&panel.as_read, &["data", "unplaced"]).is_empty() {
        let pointer = at(base, &["data", "unplaced"]);
        found.add(rule::ITEMS_UNPLACED, part, &pointer);
    }
    check_available(panel, offered, (part, base), found);
}

/// Checks that the panel `id`, `part` at `base`, is placed somewhere (CON-2.8).
pub(super) fn check_placed(
    layout: &Layout<'_>,
    id: &Identifier,
    (part, base): (&Part, &JsonPointer),
    found: &mut Found,
) {
    if !layout.is_placed(id) {
        found.add(rule::PANEL_UNPLACED, part, base);
    }
}
