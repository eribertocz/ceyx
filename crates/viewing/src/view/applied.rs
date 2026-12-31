//! The view state that applies to a version, whole (CON-8.2): what is asked over what the author
//! left, without what the version does not have.

use std::collections::BTreeSet;

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, Identifier, MaxDepth, MaxDocumentBytes, Node,
    canonical_bytes, read_document,
};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    DashboardDocument, Identity, OpeningDroppedItem, OpeningDroppedItemKind, ViewStateAsOf,
    ViewStateDocument, read_view_state, write_dashboard, write_view_state,
};
use ceyx_text::normalization::is_nfc;

use super::node::{identifier, integer, items, member, members};

/// The version of `ceyx.view_state` written.
const VIEW_VERSION: &str = "1.0.0";

/// The most bytes and the greatest depth of a view read back: more than any that is written.
const MOST_VIEW: (u64, u32) = (4 << 20, 32);

/// A view state applied to a version.
#[derive(Clone, Debug)]
pub(crate) struct AppliedView {
    /// The state, in `complete` form.
    pub(crate) view: ViewStateDocument,
    /// What was asked and this version does not have (CON-8.4).
    pub(crate) dropped: Vec<OpeningDroppedItem>,
}

/// The parts of a dashboard a view state names.
struct Parts<'a> {
    /// The dashboard, as a tree.
    dashboard: &'a Node,
    /// Its filters.
    filters: BTreeSet<Identifier>,
    /// Its choices.
    choices: BTreeSet<Identifier>,
    /// Its panels.
    panels: BTreeSet<Identifier>,
    /// Its tabs.
    tabs: BTreeSet<Identifier>,
}

impl<'a> Parts<'a> {
    /// Those of `dashboard`.
    fn of(dashboard: &'a Node) -> Self {
        let named = |name: &str| {
            let items = items(dashboard, name).iter();
            items.filter_map(|item| identifier(item, "id")).collect()
        };
        Self {
            dashboard,
            filters: named("filters"),
            choices: named("choices"),
            panels: named("panels"),
            tabs: named("tabs"),
        }
    }
}

/// What the view asked names that the version does not have, each once, in the order of the
/// canonical form of the state (CON-9.12).
#[derive(Default)]
struct Dropped(Vec<OpeningDroppedItem>);

impl Dropped {
    /// Notes `id`, a `kind` of the state.
    fn note(&mut self, kind: OpeningDroppedItemKind, id: Identifier) {
        let item = OpeningDroppedItem { id, kind };
        if !self.0.contains(&item) {
            self.0.push(item);
        }
    }

    /// The entries of the map `name` of `state` whose name is in `known`; the others are noted as
    /// `kind`.
    fn known_of<'a>(
        &mut self,
        state: &'a Node,
        name: &str,
        (kind, known): (OpeningDroppedItemKind, &BTreeSet<Identifier>),
    ) -> Vec<(&'a str, &'a Node)> {
        let mut kept = Vec::new();
        for (id, value) in member(state, name).map(members).unwrap_or_default() {
            match Identifier::parse(id) {
                Some(id) if !known.contains(&id) => self.note(kind, id),
                _ => kept.push((id.as_str(), value)),
            }
        }
        kept
    }
}

/// The state `asked` applied to `definition`, whose version is `version`; `None` is the empty state,
/// the dashboard as its author left it. `as_of` is the moment of the opening.
///
/// # Errors
///
/// `CYX_VIEW_NOT_ALLOWED` when it is the state of another dashboard, sets another value for a locked
/// filter or clears a required one (CON-8.17).
pub(crate) fn applied(
    definition: &DashboardDocument,
    version: &Identity,
    asked: Option<&ViewStateDocument>,
    as_of: Option<&ViewStateAsOf>,
) -> Result<AppliedView, Failure> {
    if asked.is_some_and(|asked| asked.dashboard != definition.id) {
        return Err(not_allowed());
    }
    let dashboard = write_dashboard(definition);
    let parts = Parts::of(&dashboard);
    let default = member(&dashboard, "default_view").cloned();
    let default = default.unwrap_or_else(|| Node::Object(Vec::new()));
    let asked = asked.map_or_else(|| Node::Object(Vec::new()), write_view_state);
    let mut dropped = Dropped::default();
    // In the order of the canonical form of the state, which is that of `dropped`.
    let choices = choices(&parts, &default, &asked, &mut dropped);
    let drill = of_panels(&parts, &asked, "drill", &mut dropped);
    let filters = filters(&parts, &default, &asked, &mut dropped)?;
    let full_screen = full_screen(&parts, &asked, &mut dropped);
    let panels = panels(&parts, &default, &asked, &mut dropped);
    let selections = selections(&parts, &asked, &mut dropped);
    let tab = tab(&parts, &default, &asked, &mut dropped);
    let text = |name: &str, text: &str| (name.to_owned(), Node::Text(text.to_owned()));
    let mut written = vec![
        text("contract", ContractName::ViewState.as_str()),
        text("contract_version", VIEW_VERSION),
        text("dashboard", definition.id.as_str()),
        text("form", "complete"),
        text("made_on", version.as_str()),
        ("choices".to_owned(), Node::Object(choices)),
        ("filters".to_owned(), Node::Object(filters)),
    ];
    let optional = [
        ("drill", drill),
        ("panels", panels),
        ("full_screen", full_screen),
        ("selections", selections),
        ("tab", tab),
    ];
    let present = optional
        .into_iter()
        .filter_map(|(name, node)| Some((name.to_owned(), node?)));
    written.extend(present);
    let mut view = read_back(&Node::Object(written)).ok_or_else(Failure::internal)?;
    view.as_of = as_of.cloned();
    Ok(AppliedView {
        view,
        dropped: dropped.0,
    })
}

/// `CYX_VIEW_NOT_ALLOWED` (CON-8.17).
const fn not_allowed() -> Failure {
    Failure::new(ErrorCode::VIEW_NOT_ALLOWED)
}

/// The view state `node` is, read as any other.
fn read_back(node: &Node) -> Option<ViewStateDocument> {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(MOST_VIEW.0)?,
        depth: MaxDepth::new(MOST_VIEW.1)?,
    };
    let versions = [ContractVersion::parse(VIEW_VERSION)?];
    let bytes = canonical_bytes(node);
    let read = read_document(&bytes, ContractName::ViewState, &versions, limits, &is_nfc).ok()?;
    read_view_state(&read).ok()
}

/// The value `all`: no condition (CON-8.10).
fn all() -> Node {
    Node::Object(vec![("form".to_owned(), Node::Text("all".to_owned()))])
}

/// The value of every filter: the one asked, else that of the default view, else `all`.
///
/// # Errors
///
/// `CYX_VIEW_NOT_ALLOWED` for a locked filter with another value than its own, and for a required one
/// that is cleared.
fn filters(
    parts: &Parts<'_>,
    default: &Node,
    asked: &Node,
    dropped: &mut Dropped,
) -> Result<Vec<(String, Node)>, Failure> {
    let kept = (OpeningDroppedItemKind::Filter, &parts.filters);
    let asked = dropped.known_of(asked, "filters", kept);
    let own = member(default, "filters");
    let mut values = Vec::new();
    for filter in items(parts.dashboard, "filters") {
        let Some(id) = identifier(filter, "id") else {
            continue;
        };
        let is_set = |name: &str| member(filter, name) == Some(&Node::Boolean(true));
        let own = own.and_then(|own| member(own, id.as_str())).cloned();
        let own = own.unwrap_or_else(all);
        let set = asked.iter().find(|(name, _)| *name == id.as_str());
        let value = set.map_or_else(|| own.clone(), |(_, value)| (*value).clone());
        let is_changed = value != own;
        if is_changed && (is_set("locked") || (is_set("required") && value == all())) {
            return Err(not_allowed());
        }
        values.push((id.as_str().to_owned(), value));
    }
    Ok(values)
}

/// The option of every choice: the one asked, else that of the default view, else its `default`. An
/// option the choice does not have is as one that was not asked.
fn choices(
    parts: &Parts<'_>,
    default: &Node,
    asked: &Node,
    dropped: &mut Dropped,
) -> Vec<(String, Node)> {
    let kept = (OpeningDroppedItemKind::Choice, &parts.choices);
    let asked = dropped.known_of(asked, "choices", kept);
    let mut options = Vec::new();
    for choice in items(parts.dashboard, "choices") {
        let Some(id) = identifier(choice, "id") else {
            continue;
        };
        let count = i64::try_from(items(choice, "options").len()).unwrap_or(i64::MAX);
        let has = |node: &&Node| matches!(node, Node::Integer(option) if option.get() < count);
        let set = asked.iter().find(|(name, _)| *name == id.as_str());
        let set = set.map(|(_, value)| *value);
        if set.is_some_and(|set| !has(&set)) {
            dropped.note(OpeningDroppedItemKind::Choice, id.clone());
        }
        let own = member(default, "choices").and_then(|own| member(own, id.as_str()));
        let option = set
            .filter(has)
            .or(own)
            .or_else(|| member(choice, "default"));
        if let Some(option) = option {
            options.push((id.as_str().to_owned(), option.clone()));
        }
    }
    options
}

/// The map `name` of `asked` over the panels of the version.
fn of_panels(parts: &Parts<'_>, asked: &Node, name: &str, dropped: &mut Dropped) -> Option<Node> {
    let kept = (OpeningDroppedItemKind::Panel, &parts.panels);
    let kept = dropped.known_of(asked, name, kept).into_iter();
    let kept: Vec<_> = kept
        .map(|(id, value)| (id.to_owned(), value.clone()))
        .collect();
    (!kept.is_empty()).then_some(Node::Object(kept))
}

/// What is changed in each panel: each field asked over that of the default view.
fn panels(parts: &Parts<'_>, default: &Node, asked: &Node, dropped: &mut Dropped) -> Option<Node> {
    let own = member(default, "panels").cloned();
    let mut changed = members(&own.unwrap_or_else(|| Node::Object(Vec::new()))).to_vec();
    let asked = of_panels(parts, asked, "panels", dropped);
    for (id, change) in asked.as_ref().map(members).unwrap_or_default() {
        let Some((_, Node::Object(fields))) = changed.iter_mut().find(|(name, _)| name == id)
        else {
            changed.push((id.clone(), change.clone()));
            continue;
        };
        for (name, value) in members(change) {
            fields.retain(|(field, _)| field != name);
            fields.push((name.clone(), value.clone()));
        }
    }
    (!changed.is_empty()).then_some(Node::Object(changed))
}

/// The panel shown full screen, when the version has it.
fn full_screen(parts: &Parts<'_>, asked: &Node, dropped: &mut Dropped) -> Option<Node> {
    let panel = identifier(asked, "full_screen")?;
    if !parts.panels.contains(&panel) {
        dropped.note(OpeningDroppedItemKind::Panel, panel);
        return None;
    }
    Some(Node::Text(panel.as_str().to_owned()))
}

/// The selections made on the panels of the version.
fn selections(parts: &Parts<'_>, asked: &Node, dropped: &mut Dropped) -> Option<Node> {
    let mut kept = Vec::new();
    for selection in items(asked, "selections") {
        match identifier(selection, "panel") {
            Some(panel) if !parts.panels.contains(&panel) => {
                dropped.note(OpeningDroppedItemKind::Panel, panel);
            }
            _ => kept.push(selection.clone()),
        }
    }
    (!kept.is_empty()).then_some(Node::List(kept))
}

/// The open tab: the one asked, else that of the default view, else the first of the navigation.
fn tab(parts: &Parts<'_>, default: &Node, asked: &Node, dropped: &mut Dropped) -> Option<Node> {
    let asked = member(asked, "tab");
    if let Some(tab) = asked
        && let Some(id) = identifier(tab, "id")
    {
        if parts.tabs.contains(&id) {
            return Some(tab.clone());
        }
        dropped.note(OpeningDroppedItemKind::Tab, id);
    }
    member(default, "tab").cloned().or_else(|| {
        let first = first_tab(items(parts.dashboard, "structure"))?;
        let id = ("id".to_owned(), Node::Text(first.as_str().to_owned()));
        Some(Node::Object(vec![id]))
    })
}

/// The first tab of the nodes `structure`.
fn first_tab(structure: &[Node]) -> Option<Identifier> {
    structure.iter().find_map(|node| {
        let group = member(node, "tab_group");
        identifier(node, "tab").or_else(|| first_tab(items(group?, "children")))
    })
}

/// The position of the option in force of the choice `choice` in `view`.
pub(super) fn option_of(view: &Node, choice: &Identifier) -> Option<i64> {
    integer(member(view, "choices")?, choice.as_str())
}
