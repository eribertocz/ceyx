//! What the index searches of the first version of an imported draft: the catalog items it
//! uses and its tab names and panel titles, within 4 096 bytes of text (CON-48.4, STO-5.12).

use ceyx_contracts::document::Node;
use ceyx_contracts::generated::{
    DashboardDocument, DashboardPanel, EntryStateSearch, EntryStateSearchCatalogItem,
    write_dashboard,
};

/// The most catalog items and texts of `search` (CON-48.4).
const MOST_ITEMS: usize = 200;

/// The most UTF-8 bytes of the texts indexed of an entry (CON-48.4, STO-5.12).
const MOST_TEXT_BYTES: usize = 4_096;

/// The most code points of a catalog reference and of its `id` (CON-3.2).
const MOST_REFERENCE: usize = 500;

/// The most code points of an `id` of a catalog item (CON-3.2).
const MOST_ITEM_ID: usize = 200;

/// The text member `name` of the object `node`.
fn text_of<'a>(node: &'a Node, name: &str) -> Option<&'a str> {
    let Node::Object(members) = node else {
        return None;
    };
    members.iter().find_map(|(key, value)| match value {
        Node::Text(text) if key == name => Some(text.as_str()),
        _ => None,
    })
}

/// Every catalog item `node` names (CON-3.2): each object with a text `reference`, in document
/// order, each once. The `reference` of a link names a dashboard, not an item (CON-3.12).
fn catalog_of(node: &Node, found: &mut Vec<EntryStateSearchCatalogItem>) {
    if let Some(reference) = text_of(node, "reference")
        && reference.chars().count() <= MOST_REFERENCE
    {
        let item = EntryStateSearchCatalogItem {
            id: text_of(node, "id")
                .filter(|id| id.chars().count() <= MOST_ITEM_ID)
                .map(str::to_owned),
            reference: reference.to_owned(),
        };
        if !found.contains(&item) && found.len() < MOST_ITEMS {
            found.push(item);
        }
    }
    match node {
        Node::Object(members) => members
            .iter()
            .filter(|(name, _)| name != "link")
            .for_each(|(_, value)| catalog_of(value, found)),
        Node::List(items) => items.iter().for_each(|item| catalog_of(item, found)),
        _ => {}
    }
}

/// The names of the tabs, then the titles of the panels, of `dashboard`, in document order,
/// while their bytes and `used` stay within 4 096; from the first that does not fit, none
/// (CON-48.4).
fn texts_of(dashboard: &DashboardDocument, used: usize) -> Vec<String> {
    let tabs = dashboard.tabs.iter().map(|tab| tab.name.as_str());
    let titles = dashboard.panels.iter().filter_map(|panel| match panel {
        DashboardPanel::CeyxPanel(panel) => text_of(&panel.as_read, "title"),
        DashboardPanel::LinkedPanel(link) => link.title.as_deref(),
    });
    let mut bytes = used;
    let mut texts = Vec::new();
    for text in tabs.chain(titles) {
        bytes += text.len();
        if bytes > MOST_TEXT_BYTES || texts.len() >= MOST_ITEMS {
            break;
        }
        texts.push(text.to_owned());
    }
    texts
}

/// The `search` of the entry of `dashboard`, named `name` (CON-48.4): absent when both lists
/// are empty.
#[must_use]
pub(super) fn search_of(dashboard: &DashboardDocument, name: &str) -> Option<EntryStateSearch> {
    let mut catalog = Vec::new();
    catalog_of(&write_dashboard(dashboard), &mut catalog);
    let texts = texts_of(dashboard, name.len());
    (!catalog.is_empty() || !texts.is_empty()).then(|| EntryStateSearch {
        catalog: (!catalog.is_empty()).then_some(catalog),
        texts: (!texts.is_empty()).then_some(texts),
    })
}
