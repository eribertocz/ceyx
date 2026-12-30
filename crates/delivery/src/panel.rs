//! A panel as a person may receive it (ROL-4.1): whole, without what it only offers, or emptied.

use ceyx_contracts::document::Node;
use ceyx_contracts::generated::{DashboardLinkedPanel, PanelContract, PanelDocument, PanelType};

use crate::seen::Seen;
use crate::tree::{change, is_empty_object, items, member, member_at, remove, retain, text};

/// The version of `ceyx.panel` this server writes.
const PANEL_VERSION: &str = "1.0.0";

/// The members an emptied panel keeps: what it is, and the texts of its author (ROL-4.2).
const KEPT: [&str; 7] = [
    "contract",
    "contract_version",
    "id",
    "type",
    "title",
    "subtitle",
    "description",
];

/// What a person receives of a panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Panel {
    /// Its figures.
    Shown,
    /// Only what it is: its figures use something the person may not see.
    Emptied,
}

/// `panel` without what it only offers or keeps aside and the person may not see, and whether its
/// figures can be shown to them: then the panel is not emptied here.
pub(crate) fn offered(panel: &PanelDocument, seen: &Seen) -> (PanelDocument, Panel) {
    let mut panel = panel.clone();
    let node = &mut panel.as_read;
    let hides = |node: &Node| seen.hides_in(node);
    change(node, "data", |mut data| {
        if member(&data, "reader_may").is_some_and(hides) {
            remove(&mut data, "reader_may");
        }
        retain(&mut data, "unplaced", |item| !hides(item));
        Some(data)
    });
    if member_at(node, &["behavior", "drill"]).is_some_and(hides) {
        remove_drill(node);
    }
    if member_at(node, &["behavior", "detail_window"]).is_some_and(hides) {
        remove_behavior(node, "detail_window");
    }
    retain(node, "notes", |note| !hides(note));
    let state = if hides(node) {
        Panel::Emptied
    } else {
        Panel::Shown
    };
    (panel, state)
}

/// Leaves out the behavior `name` of the panel `node`, and the whole of `behavior` when nothing else
/// is in it.
fn remove_behavior(node: &mut Node, name: &str) {
    change(node, "behavior", |mut behavior| {
        remove(&mut behavior, name);
        (!is_empty_object(&behavior)).then_some(behavior)
    });
}

/// Leaves out the drill of the panel `node`, and the option that a click drills: it would tell that
/// there was one.
pub(crate) fn remove_drill(node: &mut Node) {
    remove_behavior(node, "drill");
    change(node, "look", |mut look| {
        change(&mut look, "options", |mut options| {
            if text(&options, "on_click") == Some("drill") {
                remove(&mut options, "on_click");
            }
            (!is_empty_object(&options)).then_some(options)
        });
        (!is_empty_object(&look)).then_some(look)
    });
}

/// `panel` with only what it is and the texts of its author. A panel of data without `data` is what
/// the browser shows as "Not available with your permissions".
pub(crate) fn emptied(panel: &PanelDocument) -> PanelDocument {
    let mut panel = panel.clone();
    if let Node::Object(members) = &mut panel.as_read {
        for (name, value) in members.iter_mut() {
            if name == "blocks" {
                *value = Node::List(Vec::new());
            }
        }
        members.retain(|(name, _)| KEPT.contains(&name.as_str()) || name == "blocks");
    }
    panel
}

/// What stands in place of `link`, a panel linked to the library whose figures cannot be shown: a
/// text without blocks, which is how a text not available is received. The link tells neither the
/// type nor the texts of the library panel.
pub(crate) fn emptied_link(link: &DashboardLinkedPanel) -> PanelDocument {
    let title = link.title.iter();
    let title = title.map(|title| ("title".to_owned(), Node::Text(title.clone())));
    let blocks = ("blocks".to_owned(), Node::List(Vec::new()));
    PanelDocument {
        contract: PanelContract::CeyxPanel,
        contract_version: PANEL_VERSION.to_owned(),
        id: link.id.clone(),
        r#type: PanelType::Text,
        as_read: Node::Object(title.chain([blocks]).collect()),
    }
}

/// Whether `panel` asks for figures: only such a panel can be emptied by a filter that goes.
pub(crate) fn asks(panel: &PanelDocument) -> bool {
    let node = &panel.as_read;
    member(node, "data").is_some() || items(node, "blocks").iter().any(holds_live_value)
}

/// Whether `node`, a part of a text panel, holds a live value (CON-3.11).
fn holds_live_value(node: &Node) -> bool {
    match node {
        Node::Object(members) => members
            .iter()
            .any(|(name, value)| name == "metric" || holds_live_value(value)),
        Node::List(list) => list.iter().any(holds_live_value),
        _ => false,
    }
}
