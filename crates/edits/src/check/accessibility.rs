//! The stage `accessibility` (CON-36.5): what the definition shows to fail a person who does not see
//! the screen or its colors (PRI-21).

use std::collections::{BTreeMap, BTreeSet};

use ceyx_contracts::document::{JsonPointer, Node, canonical_bytes};
use ceyx_contracts::generated::{DashboardDocument, PanelDocument, PanelType, write_dashboard};

use super::form::own;
use super::found::{Found, Part};
use super::node::{at, has_text, items_at, member, text};
use super::rule;

/// The most members of one field with a color of their own (DSG-3.7).
const MOST_MEMBER_COLORS: usize = 8;

/// Whether a panel of `kind` shows data.
const fn shows_data(kind: PanelType) -> bool {
    !matches!(
        kind,
        PanelType::Text
            | PanelType::Image
            | PanelType::Button
            | PanelType::Controls
            | PanelType::Placeholder
            | PanelType::ContainerPlain
            | PanelType::ContainerSection
            | PanelType::ContainerTabs
            | PanelType::ContainerAccordion
    )
}

/// Whether a panel of `kind` is a chart, a map or a KPI card, which a sentence describes; a table is
/// read as it is.
const fn is_described(kind: PanelType) -> bool {
    shows_data(kind)
        && !matches!(
            kind,
            PanelType::Table | PanelType::Pivot | PanelType::BreakdownTree
        )
}

/// Checks the panel `panel`, `part` at `base`.
pub(super) fn check_panel(
    panel: &PanelDocument,
    (part, base): (&Part, &JsonPointer),
    found: &mut Found,
) {
    let node = &panel.as_read;
    let kind = panel.r#type;
    if shows_data(kind) && !has_text(node, "title") {
        found.add(rule::TITLE_MISSING, part, &base.property("title"));
    }
    let description = base.property("description");
    if is_described(kind) && !has_text(node, "description") {
        found.add(rule::DESCRIPTION_MISSING, part, &description);
    }
    let is_decorative = matches!(member(node, "decorative"), Some(Node::Boolean(true)));
    if kind == PanelType::Image && !is_decorative && !has_text(node, "description") {
        found.add(rule::IMAGE_DESCRIPTION, part, &description);
    }
    if kind == PanelType::Button && !has_text(node, "text") {
        found.add(rule::BUTTON_TEXT, part, &base.property("text"));
    }
    let rules = at(base, &["look", "format_rules"]);
    for (index, format) in items_at(node, &["look", "format_rules"]).iter().enumerate() {
        let has_sign = has_text(format, "icon") || has_text(format, "text");
        if member(format, "slot").is_some() && !has_sign {
            found.add(rule::COLOR_ONLY, part, &rules.index(index));
        }
    }
    check_headings(node, (part, base), found);
}

/// Checks that no heading of the text `node`, `part` at `base`, is more than one level under the one
/// before it (NAV-6.8).
fn check_headings(node: &Node, (part, base): (&Part, &JsonPointer), found: &mut Found) {
    let mut before = None;
    for (index, block) in items_at(node, &["blocks"]).iter().enumerate() {
        let Some(Node::Integer(level)) = member(block, "level") else {
            continue;
        };
        if before.is_some_and(|before| level.get() > before + 1) {
            let pointer = base.property("blocks").index(index).property("level");
            found.add(rule::HEADING_ORDER, part, &pointer);
        }
        before = Some(level.get());
    }
}

/// Checks the colors `dashboard` gives to the members of its fields: one finding for each field with
/// more than eight, at the first of them.
pub(super) fn check_dashboard(dashboard: &DashboardDocument, found: &mut Found) {
    let node = write_dashboard(dashboard);
    let mut fields: BTreeMap<&str, (usize, BTreeSet<Vec<u8>>)> = BTreeMap::new();
    let colors = ["look", "member_colors"];
    for (index, color) in items_at(&node, &colors).iter().enumerate() {
        let field = member(color, "field").and_then(|field| text(field, "reference"));
        if let (Some(field), Some(member)) = (field, member(color, "member")) {
            let (_, members) = fields.entry(field).or_insert((index, BTreeSet::new()));
            members.insert(canonical_bytes(member));
        }
    }
    for (first, members) in fields.values() {
        if members.len() > MOST_MEMBER_COLORS {
            let pointer = at(&JsonPointer::root(), &colors).index(*first);
            found.add(rule::MEMBER_COLORS, &own(None), &pointer);
        }
    }
}
