//! Search by the names of the model through its route: the catalog is the one of the person who asks,
//! in their language (CON-16.5, CON-16.15, DSG-9.4, PRI-18).

use std::sync::Arc;

use ceyx_accipiter_client::{CatalogIdentity, CatalogItem, CatalogItemKind, PermissionScope};
use ceyx_contracts::document::Node;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    EntryStateKind, EntryStatePublished, EntryStateSearch, EntryStateSearchCatalogItem,
};
use ceyx_delivery::{Catalog, CatalogFuture, CatalogOfPerson};
use ceyx_http_server::Handler;
use ceyx_roles::{Person, Role};
use ceyx_text::collation::InterfaceLanguage;

use super::panels::{seed, state};
use super::{LibraryRoutes, Server, asked, body_of, create_folder, kept, request, someone};
use crate::library::LibraryPerson;

/// The catalog of `eva` holds the metric `PAY`, labelled in each language; `ana` has an empty one,
/// and that of anyone else cannot be read.
struct Catalogs;

impl CatalogOfPerson for Catalogs {
    fn catalog<'a>(&'a self, person: &'a Person, language: InterfaceLanguage) -> CatalogFuture<'a> {
        let label = match language {
            InterfaceLanguage::Spanish => "Nómina",
            InterfaceLanguage::English => "Payroll",
        };
        let metric = CatalogItem {
            kind: CatalogItemKind::Metric,
            reference: "PAY".to_owned(),
            id: None,
            label: Some(label.to_owned()),
            unit: None,
            as_read: Node::Object(Vec::new()),
        };
        let items = match person.subject.as_str() {
            "eva" => Ok(vec![metric]),
            "ana" => Ok(Vec::new()),
            _ => Err(Failure::new(ErrorCode::INTERNAL)),
        };
        let catalog = items.map(|items| {
            Some(Arc::new(Catalog {
                identity: CatalogIdentity {
                    version: "acc-cat1:4f2a".to_owned(),
                    permissions: PermissionScope::PersonOnly,
                },
                items,
                as_read: Node::Object(Vec::new()),
            }))
        });
        Box::pin(std::future::ready(catalog))
    }

    fn changed(&self, _: &Person) {}
}

/// The answer to `person` who searches `text`.
async fn searched(server: &Server, person: LibraryPerson, text: &str) -> String {
    let (index, store, forms) = (server.index, server.store, server.forms);
    index.rebuild(store, forms).await.unwrap();
    let routes = LibraryRoutes {
        catalogs: kept(Catalogs),
        ..server.routes(person)
    };
    let body = asked("search", &format!(",\"text\":\"{text}\"")).into_bytes();
    let asked = request("POST", "/api/v1/search", "application/json", body);
    body_of(&routes.handle(asked).await)
}

#[tokio::test]
async fn con_16_15_con_16_5_a_label_finds_in_the_language_of_who_searches_and_only_for_them() {
    let server = Server::new().await;
    let (folder, _) = create_folder(&server, "Sales").await;
    let mut entry = state("d_pay", EntryStateKind::Dashboard, "Overview", &folder);
    entry.search = Some(EntryStateSearch {
        catalog: Some(vec![EntryStateSearchCatalogItem {
            id: None,
            reference: "PAY".to_owned(),
        }]),
        texts: None,
    });
    entry.published = Some(EntryStatePublished {
        at: entry.created.at.clone(),
        by: entry.created.by.clone(),
        content: entry.first_version.clone(),
        note: None,
    });
    seed(&server, &entry).await;
    let who = |subject: &str, language| LibraryPerson {
        language,
        ..someone(subject, Role::Administrator, &["bi-admins"])
    };
    let (english, spanish) = (InterfaceLanguage::English, InterfaceLanguage::Spanish);

    for (subject, language, text, finds) in [
        ("eva", english, "payroll", true),
        ("eva", english, "nomina", false),
        ("eva", spanish, "NOMINA", true),
        ("eva", english, "pay", true),
        ("ana", english, "pay", false),
        ("rui", english, "pay", false),
        ("rui", english, "overview", true),
    ] {
        let answer = searched(&server, who(subject, language), text).await;
        assert!(answer.contains("\"items\""), "{subject}, {text}: {answer}");
        assert_eq!(answer.contains("d_pay"), finds, "{subject}, {text}");
    }
    let without = searched(&server, who("ana", english), "pay").await;
    let unread = searched(&server, who("rui", english), "pay").await;
    assert_eq!(without, unread, "a catalog not read says nothing");
}
