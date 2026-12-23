//! The documents of the library between the night and the servers: the request of an act, and
//! the item an answer holds (CON-16, CON-17, CON-62).

use std::io::Cursor;

use ceyx_archive::{Entry, write_archive};
use ceyx_contracts::document::Node;
use ceyx_http_client::Method;

use crate::installation::json::{library_request, member, text, texts, with_text, with_texts};
use crate::ledger::{Item, ItemKind, Shape};
use crate::world::{Act, Change};

/// The example of a dashboard the contracts publish (TST-1.5).
const EXAMPLE: &str =
    include_str!("../../../../contracts/examples/ceyx.dashboard/sales_2026_shortened.json");

/// The media type of a request.
const JSON: &str = "application/json";

/// The media type of an import (EXP-7.1).
const ZIP: &str = "application/zip";

/// A request to a route of the web door.
pub(crate) struct Asked {
    /// The method.
    pub(crate) method: Method,
    /// The path after `/api/v1`.
    pub(crate) path: String,
    /// The media type of the body.
    pub(crate) media_type: &'static str,
    /// The body.
    pub(crate) body: Vec<u8>,
}

impl Asked {
    /// A `POST` of `body` to `path`.
    fn post(path: String, media_type: &'static str, body: Vec<u8>) -> Self {
        Self {
            method: Method::Post,
            path,
            media_type,
            body,
        }
    }
}

/// The request of `act`, or `None` for an act the library does not have.
pub(crate) fn asked(act: &Act) -> Option<Asked> {
    match act {
        Act::Create { kind, name, place } => match kind {
            ItemKind::Folder => {
                let mut members = vec![with_text("name", name)];
                members.extend(place.iter().map(|place| with_text("parent", place)));
                let body = library_request("create_folder", members);
                Some(Asked::post("/folders".to_owned(), JSON, body))
            }
            ItemKind::Entry => {
                let path = format!("/entries?way=import&folder={}", place.as_ref()?);
                Some(Asked::post(path, ZIP, dashboard_file(name)?))
            }
        },
        Act::Change { item, change } => changed(item, change),
        Act::Share { folder, teams } => {
            let grants = teams
                .iter()
                .map(|team| {
                    Node::Object(vec![with_text("group", team), with_text("level", "manage")])
                })
                .collect();
            let members = vec![
                with_text("on", &folder.identity),
                ("grants".to_owned(), Node::List(grants)),
            ];
            Some(act_on(folder, "set_grants", members))
        }
    }
}

/// The request that makes `change` on `item`.
fn changed(item: &Item, change: &Change) -> Option<Asked> {
    let is_folder = item.shape.kind == ItemKind::Folder;
    let of_kind = |entry, folder| if is_folder { folder } else { entry };
    let mut members = vec![with_text("on", &item.identity)];
    let request = match change {
        Change::Rename(name) => {
            members.push(with_text("name", name));
            of_kind("rename", "rename_folder")
        }
        Change::SetTags(_) if is_folder => return None,
        Change::SetTags(tags) => {
            members.push(with_texts("tags", tags));
            "set_tags"
        }
        Change::Move(place) => {
            members.push(with_text(of_kind("folder", "parent"), place));
            of_kind("move", "move_folder")
        }
        Change::Delete => of_kind("delete", "delete_folder"),
        Change::Recover => of_kind("recover", "recover_folder"),
    };
    Some(act_on(item, request, members))
}

/// The request `request` of the acts of `item`.
fn act_on(item: &Item, request: &str, members: Vec<(String, Node)>) -> Asked {
    let route = match item.shape.kind {
        ItemKind::Folder => "folders",
        ItemKind::Entry => "entries",
    };
    let path = format!("/{route}/{}/acts", item.id);
    Asked::post(path, JSON, library_request(request, members))
}

/// The file of the example dashboard with the name `name` (EXP-7.1).
fn dashboard_file(name: &str) -> Option<Vec<u8>> {
    let mut dashboard = crate::installation::json::read(EXAMPLE.as_bytes())?;
    if let Node::Object(members) = &mut dashboard {
        for (found, value) in members {
            if found == "name" {
                *value = Node::Text(name.to_owned());
            }
        }
    }
    let entry = Entry {
        name: "dashboard.json".to_owned(),
        bytes: ceyx_contracts::document::canonical_bytes(&dashboard),
    };
    write_archive(Cursor::new(Vec::new()), &[entry])
        .map(Cursor::into_inner)
        .ok()
}

/// The item of the document `document`, a `ceyx.folder` or a `ceyx.entry`; `None` for another, and
/// for a personal folder, which nobody of the night makes (ROL-10.1).
pub(crate) fn item_of(document: &Node) -> Option<Item> {
    if text(document, "kind") == Some("personal") {
        return None;
    }
    let (kind, place) = match text(document, "contract")? {
        "ceyx.folder" => (ItemKind::Folder, "parent"),
        "ceyx.entry" => (ItemKind::Entry, "folder"),
        _ => return None,
    };
    let trash = member(document, "trash");
    let place = trash
        .and_then(|trash| text(trash, "from"))
        .or_else(|| text(document, place));
    Some(Item {
        id: text(document, "id")?.to_owned(),
        identity: text(document, "identity")?.to_owned(),
        shape: Shape {
            kind,
            name: text(document, "name")?.to_owned(),
            place: place.map(str::to_owned),
            tags: texts(document, "tags"),
            in_trash: trash.is_some(),
        },
    })
}
