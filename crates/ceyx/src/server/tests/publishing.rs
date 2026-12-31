//! A dashboard published through the state `ceyx serve` builds (CON-16.7, ROL-5.1, CON-27.1): whole,
//! from its import to whoever reads it, when the catalog of the person has what it names; and never
//! while the server has the catalog of nobody.

use std::io::Cursor;
use std::sync::Arc;

use ceyx_accipiter_client::{
    Catalog, CatalogIdentity, CatalogItem, CatalogItemKind, PermissionScope,
};
use ceyx_archive::{Entry, write_archive};
use ceyx_contracts::document::Node;
use ceyx_delivery::{CatalogFuture, CatalogOfPerson};
use ceyx_http_server::{Handler, InboundRequest, Reply, RequestBody, RequestHead};
use ceyx_roles::{Groups, Person, Role};
use ceyx_storage::tree::FolderOwner;
use ceyx_text::collation::InterfaceLanguage;
use ceyx_web_door::library::{LibraryPerson, LibrarySessions, OwnerFuture, PersonFuture};

use super::door::{get, json_body};
use super::folder;
use super::library::{
    ADMINISTRATORS, Running, asking, block_on, import_request, new_folder, post, server,
};
use crate::server::handlers::ServerPorts;
use crate::server::library_routes::library_reply_for;
use crate::server::rounds::follow_feeds;

/// The table that lets a folder be shared with the readers and the authors of the tests.
const SHAREABLE: &str = "shareable_groups = [{ group = \"bi-readers\", name = \"Readers\" }, \
                         { group = \"bi-writers\", name = \"Writers\" }]\n";

/// The person who asks, whose catalog holds the metric `SALES`.
struct Asker(LibraryPerson);

impl LibrarySessions for Asker {
    fn person_of<'r>(&'r self, _: &'r RequestHead) -> PersonFuture<'r> {
        Box::pin(std::future::ready(Ok(self.0.clone())))
    }

    fn new_owner<'r>(&'r self, _: &'r FolderOwner) -> OwnerFuture<'r> {
        Box::pin(std::future::ready(Ok(None)))
    }
}

impl CatalogOfPerson for Asker {
    fn catalog<'a>(&'a self, _: &'a Person, _: InterfaceLanguage) -> CatalogFuture<'a> {
        let metric = CatalogItem {
            kind: CatalogItemKind::Metric,
            reference: "SALES".to_owned(),
            id: None,
            label: None,
            unit: None,
            as_read: Node::Object(Vec::new()),
        };
        Box::pin(std::future::ready(Ok(Some(Arc::new(Catalog {
            identity: CatalogIdentity {
                version: "acc-cat1:4f2a".to_owned(),
                permissions: PermissionScope::PersonOnly,
            },
            items: vec![metric],
            as_read: Node::Object(Vec::new()),
        })))))
    }

    fn changed(&self, _: &Person) {}
}

/// The person `subject` of `role` and of the group `group`.
fn someone(subject: &str, role: Role, group: &str) -> &'static Asker {
    let groups = Node::List(vec![Node::Text(group.to_owned())]);
    Box::leak(Box::new(Asker(LibraryPerson {
        person: Person {
            issuer: "https://id.example.com".to_owned(),
            subject: subject.to_owned(),
        },
        role,
        groups: Groups::from_claim(Some(&groups)),
        screen: false,
        name: None,
        language: InterfaceLanguage::English,
    })))
}

/// The reply of `server` to `request`, asked by `who`.
async fn asked_by(server: &Running, who: &'static Asker, request: InboundRequest) -> Reply {
    let ports = Box::leak(Box::new(ServerPorts(server.shared)));
    let kept = server.shared.feed.read().await;
    let feed = (*kept).unwrap();
    library_reply_for(ports, feed, (who, who), request).await
}

/// The JSON of the answer to `request`, asked by `who`.
async fn json(server: &Running, who: &'static Asker, request: InboundRequest) -> String {
    let reply = format!("{:?}", asked_by(server, who, request).await);
    assert!(reply.contains("body: Json("), "{reply}");
    json_body(&reply)
}

/// The first text of the member `name` of the JSON `text`.
fn member<'a>(text: &'a str, name: &str) -> &'a str {
    let start = format!("\"{name}\":\"");
    let start = text.find(&start).unwrap() + start.len();
    text[start..].split('"').next().unwrap()
}

/// The identity of the state of the item of the document `text`, not that of its draft.
fn state(text: &str) -> &str {
    let start = text.find(member(text, "id")).unwrap();
    member(&text[start..], "identity")
}

/// Shares the folder of the document `folder` with the groups of [`SHAREABLE`].
async fn share(server: &Running, lead: &'static Asker, folder: &str) {
    let grants = "\"grants\":[{\"group\":\"bi-readers\",\"level\":\"view\"},\
                  {\"group\":\"bi-writers\",\"level\":\"edit\"}]";
    let body = body(
        "set_grants",
        &format!("\"on\":\"{}\",{grants}", state(folder)),
    );
    let target = format!("/api/v1/folders/{}/acts", member(folder, "id"));
    json(server, lead, post(&target, "", &body)).await;
}

/// A dashboard of two cards of `SALES`.
fn cards() -> String {
    let card = |id: &str| {
        format!(
            "{{\"contract\":\"ceyx.panel\",\"contract_version\":\"1.0.0\",\"id\":\"{id}\",\
             \"type\":\"kpi\",\"title\":\"Sales\",\"description\":\"The sales.\",\"data\":{{\
             \"places\":{{\"value\":[{{\"metric\":{{\"reference\":\"SALES\"}}}}]}}}}}}"
        )
    };
    let place = |id: &str, column: u8| {
        format!("{{\"panel\":\"{id}\",\"column\":{column},\"columns\":4,\"row\":1,\"rows\":4}}")
    };
    format!(
        "{{\"contract\":\"ceyx.dashboard\",\"contract_version\":\"1.0.0\",\"id\":\"d_cards\",\
         \"name\":\"Cards\",\"language\":\"en\",\"design_defaults\":1,\
         \"structure\":[{{\"tab\":\"t_1\"}}],\"tabs\":[{{\"id\":\"t_1\",\"name\":\"One\",\
         \"placements\":[{},{}]}}],\"panels\":[{},{}]}}",
        place("p_1", 1),
        place("p_2", 5),
        card("p_1"),
        card("p_2")
    )
}

/// The request that imports [`cards`] into `folder`.
fn import(cookie: &str, folder: &str) -> InboundRequest {
    let mut request = import_request(cookie, &format!("&folder={folder}"));
    let member = Entry {
        name: "dashboard.json".to_owned(),
        bytes: cards().into_bytes(),
    };
    let file = write_archive(Cursor::new(Vec::new()), &[member]).unwrap();
    request.body = RequestBody::from_bytes(file.into_inner());
    request
}

/// The body of the library request `request` with the members `more`.
fn body(request: &str, more: &str) -> String {
    format!(
        "{{\"contract\":\"ceyx.library_request\",\"contract_version\":\"1.0.0\",\
         \"request\":\"{request}\",{more}}}"
    )
}

/// The dashboard as `reply` answers it, without the `id` its entry gave it.
fn definition(text: &str) -> String {
    let id = member(text, "id").to_owned();
    text.replace(&id, "d_cards")
}

#[test]
fn con_16_7_rol_5_1_rol_4_1_a_dashboard_of_cards_goes_from_its_import_to_its_reader() {
    let tables = format!("{ADMINISTRATORS}{SHAREABLE}");
    let (server, _) = server(&folder("publishing-whole"), &tables, false);
    let lead = someone("ada", Role::Administrator, "bi-authors");
    let author = someone("ana", Role::Author, "bi-writers");
    let reader = someone("rui", Role::Reader, "bi-readers");
    block_on(async {
        tokio::spawn(follow_feeds(server.shared, false));
        server.round().await;
        let sales = json(&server, lead, new_folder("", "Sales")).await;
        share(&server, lead, &sales).await;
        let entry = json(&server, author, import("", member(&sales, "id"))).await;
        let at = format!("/api/v1/entries/{}", member(&entry, "id"));
        // Nothing is read before it is published.
        let unseen = json(&server, reader, get(&format!("{at}/versions"), &[])).await;
        assert!(unseen.contains("\"items\":[]"), "{unseen}");
        let draft = json(&server, author, get(&format!("{at}/draft"), &[])).await;
        let identity =
            ceyx_contracts::document::DocumentIdentity::of(draft.as_bytes(), &ceyx_crypto::sha256);
        let identity = identity.as_str();
        let checked = body("check", &format!("\"version\":\"{identity}\""));
        let checked = post(&format!("{at}/check"), "", &checked);
        let report = json(&server, author, checked).await;
        assert!(report.contains("\"publishable\":true"), "{report}");
        let publish = format!(
            "\"on\":\"{}\",\"draft\":\"{identity}\",\"note\":\"First\"",
            state(&entry)
        );
        let publish = post(&format!("{at}/acts"), "", &body("publish", &publish));
        let published = json(&server, author, publish).await;
        assert!(published.contains("\"published\":{"), "{published}");
        let history = json(&server, reader, get(&format!("{at}/versions"), &[])).await;
        assert!(history.contains(identity) && history.contains("\"note\":\"First\""));
        let version = get(&format!("{at}/versions/{identity}"), &[]);
        let read = json(&server, reader, version).await;
        assert_eq!(read, draft, "the reader has the version whole");
        assert_eq!(read.matches("\"reference\":\"SALES\"").count(), 2);
        assert_eq!(
            definition(&read).len(),
            cards().len(),
            "all that was imported"
        );
    });
}

#[test]
fn con_16_7_pri_6_the_server_publishes_nothing_that_names_the_model_while_nobody_has_a_catalog() {
    let (server, cookie) = server(&folder("publishing-none"), ADMINISTRATORS, true);
    block_on(async {
        tokio::spawn(follow_feeds(server.shared, false));
        server.round().await;
        let sales = server.json(new_folder(&cookie, "Sales")).await;
        let entry = server.json(import(&cookie, member(&sales, "id"))).await;
        let (id, on) = (member(&entry, "id"), state(&entry));
        let draft = member(&entry, "identity");
        let publish = body("publish", &format!("\"on\":\"{on}\",\"draft\":\"{draft}\""));
        let publish = post(&format!("/api/v1/entries/{id}/acts"), &cookie, &publish);
        let refused = format!("{:?}", server.door.handle(publish).await);
        assert!(refused.contains("CYX_LIB_NOT_PUBLISHABLE"), "{refused}");
        let check = body("check", &format!("\"version\":\"{draft}\""));
        let check = post(&format!("/api/v1/entries/{id}/check"), &cookie, &check);
        let report = server.json(check).await;
        assert!(report.contains("\"publishable\":false"), "{report}");
        assert!(!report.contains("SALES"), "{report}");
        let same = server
            .json(get(&format!("/api/v1/entries/{id}"), &asking(&cookie)))
            .await;
        assert_eq!(state(&same), on, "nothing changed");
    });
}
