//! `publish`, `restore` and `download_definition` through their route (CON-16.7, CON-62.2, CON-62.4,
//! CON-62.7, CON-15.18; test cases 22 to 24 of library-requests and 30a of activity).

use std::sync::Arc;

use ceyx_accipiter_client::{CatalogIdentity, CatalogItem, CatalogItemKind, PermissionScope};
use ceyx_contracts::document::{Identifier, Node, SafeInteger};
use ceyx_contracts::generated::{EntryStateContentName, EntryStateDraft};
use ceyx_delivery::{Catalog, CatalogFuture, CatalogOfPerson};
use ceyx_http_server::{Handler, Reply};
use ceyx_library::entry::{entry_body, entry_sequence, read_entry};
use ceyx_library::version::DefinitionFile;
use ceyx_roles::{Person, Role};
use ceyx_storage::sequence::{NewStep, StepHolding, WriteOutcome, write_content};
use ceyx_text::collation::InterfaceLanguage;

use super::refused::{object, refused, shared_with_readers, written};
use super::{
    LibraryRoutes, Server, administrator, asked, body_of, code_of, create_folder, kept, member,
    reader, request, someone, zip_of,
};
use crate::library::LibraryPerson;
use crate::library::publishing::download_of;

/// Everyone's catalog holds the metrics of the list.
struct Holds(&'static [&'static str]);

impl CatalogOfPerson for Holds {
    fn catalog<'a>(&'a self, _: &'a Person, _: InterfaceLanguage) -> CatalogFuture<'a> {
        let item = |reference: &&str| CatalogItem {
            kind: CatalogItemKind::Metric,
            reference: (*reference).to_owned(),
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
            items: self.0.iter().map(item).collect(),
            as_read: Node::Object(Vec::new()),
        })))))
    }

    fn changed(&self, _: &Person) {}
}

/// The dashboard `id` named `name` whose tab `t_1` holds a card `p_1` of `SALES` and a card `p_2` of
/// `PAY`: published by whoever has both.
pub(super) fn cards(id: &str, name: &str) -> String {
    let card = |panel: &str, metric: &str| {
        format!(
            "{{\"contract\":\"ceyx.panel\",\"contract_version\":\"1.0.0\",\"id\":\"{panel}\",\
             \"type\":\"kpi\",\"title\":\"Card\",\"description\":\"A figure.\",\"data\":{{\
             \"places\":{{\"value\":[{{\"metric\":{{\"reference\":\"{metric}\"}}}}]}}}}}}"
        )
    };
    let place = |panel: &str, row: u8| {
        format!("{{\"panel\":\"{panel}\",\"column\":1,\"columns\":4,\"row\":{row},\"rows\":1}}")
    };
    format!(
        "{{\"contract\":\"ceyx.dashboard\",\"contract_version\":\"1.0.0\",\"id\":\"{id}\",\
         \"name\":\"{name}\",\"language\":\"en\",\"design_defaults\":1,\
         \"structure\":[{{\"tab\":\"t_1\"}}],\"tabs\":[{{\"id\":\"t_1\",\"name\":\"One\",\
         \"placements\":[{},{}]}}],\"panels\":[{},{}]}}",
        place("p_1", 1),
        place("p_2", 2),
        card("p_1", "SALES"),
        card("p_2", "PAY")
    )
}

/// The reply to `method target` with the JSON `body`, asked by `person`, when everyone's catalog holds
/// `metrics`.
pub(super) async fn ask(
    server: &Server,
    person: LibraryPerson,
    metrics: &'static [&'static str],
    (method, target, body): (&str, &str, &str),
) -> Reply {
    let (index, store, forms) = (server.index, server.store, server.forms);
    index.rebuild(store, forms).await.unwrap();
    let routes = LibraryRoutes {
        catalogs: kept(Holds(metrics)),
        ..server.routes(person)
    };
    let body = body.as_bytes().to_vec();
    let asked = request(method, target, "application/json", body);
    routes.handle(asked).await
}

/// Both metrics of [`cards`].
pub(super) const BOTH: &[&str] = &["SALES", "PAY"];

/// The dashboard of [`cards`] imported into `folder`: the `id` of its entry.
pub(super) async fn imported(server: &Server, folder: &str) -> String {
    let file = zip_of(&[("dashboard.json", cards("d_1", "Sales").as_bytes())]);
    let target = format!("/api/v1/entries?way=import&folder={folder}");
    let reply = server
        .ask(administrator(), "POST", &target, "application/zip", file)
        .await;
    member(&body_of(&reply), "id").unwrap()
}

/// The member `name` of the entry `entry` as the administrator receives it, and of its `draft` or its
/// `published` when `inside` names one.
pub(super) async fn held(server: &Server, entry: &str, inside: Option<&str>) -> String {
    let id = Identifier::parse(entry).unwrap();
    let stored = read_entry(server.store, &id).await.unwrap().unwrap();
    let identity = match inside {
        None => return stored.identity.as_str().to_owned(),
        Some("published") => stored.state.published.unwrap().content.sha256,
        Some(_) => {
            let first = stored.state.first_version;
            stored
                .state
                .draft
                .map_or(first, |draft| draft.content)
                .sha256
        }
    };
    format!("sha256:{identity}")
}

/// Makes the draft of `entry` the cards named `name`, as 0.10.0 will by an edit.
pub(super) async fn redraft(server: &Server, entry: &str, name: &str) {
    let id = Identifier::parse(entry).unwrap();
    let mut stored = read_entry(server.store, &id).await.unwrap().unwrap();
    let limits = ceyx_contracts::document::DocumentLimits {
        bytes: ceyx_contracts::document::MaxDocumentBytes::new(65_536).unwrap(),
        depth: ceyx_contracts::document::MaxDepth::new(24).unwrap(),
    };
    let text = cards(entry, name);
    let node = ceyx_contracts::document::read_open_json_object(text.as_bytes(), limits).unwrap();
    let bytes = ceyx_contracts::document::canonical_bytes(&node);
    let sha256 = ceyx_contracts::document::DocumentIdentity::of(&bytes, &ceyx_crypto::sha256);
    let sha256 = sha256.as_str().strip_prefix("sha256:").unwrap().to_owned();
    write_content(server.store, bytes, 0).await.unwrap();
    stored.state.draft = Some(EntryStateDraft {
        after: SafeInteger::new(0).unwrap(),
        at: stored.state.changed.clone(),
        by: stored.state.created.by.clone(),
        content: EntryStateContentName {
            generation: SafeInteger::new(0).unwrap(),
            sha256,
        },
    });
    let step = NewStep {
        holding: StepHolding::State(entry_body(&stored.state).unwrap()),
        record_id: None,
        claim: None,
    };
    let sequence = entry_sequence(&id).unwrap();
    let done = server
        .writer
        .write(&sequence, Some(&stored.last), step)
        .await;
    assert!(matches!(done.unwrap(), WriteOutcome::Written(_)));
}

/// The reply to the act `act` of `person` on the current state of `entry`, with the members `more`.
pub(super) async fn act(
    server: &Server,
    (person, metrics): (LibraryPerson, &'static [&'static str]),
    entry: &str,
    (act, more): (&str, &str),
) -> Reply {
    let on = held(server, entry, None).await;
    let body = asked(act, &format!(",\"on\":\"{on}\"{more}"));
    let target = format!("/api/v1/entries/{entry}/acts");
    ask(server, person, metrics, ("POST", &target, &body)).await
}

/// Publishes the draft of `entry` as the administrator, who has both metrics.
pub(super) async fn publish(server: &Server, entry: &str) -> Reply {
    let draft = held(server, entry, Some("draft")).await;
    let more = format!(",\"draft\":\"{draft}\"");
    act(server, (administrator(), BOTH), entry, ("publish", &more)).await
}

#[tokio::test]
async fn con_62_4_con_62_7_case_23_publish_and_restore_answer_the_entry_after_them() {
    let server = Server::new().await;
    let (folder, _) = create_folder(&server, "Sales").await;
    let entry = imported(&server, &folder).await;
    server.acted.lock().unwrap().clear();
    let first = held(&server, &entry, Some("draft")).await;
    let reply = publish(&server, &entry).await;
    let text = body_of(&reply);
    assert!(text.contains("\"published\""), "{text}");
    let identity = member(&text, "identity").unwrap();
    assert_eq!(identity, held(&server, &entry, None).await);
    let digest = identity.strip_prefix("sha256:").unwrap();
    assert!(format!("{reply:?}").contains(digest), "its ETag: {reply:?}");
    assert_eq!(
        server.acted.lock().unwrap().len(),
        1,
        "its streams are told"
    );
    let admin = || (administrator(), BOTH);
    let again = publish(&server, &entry).await;
    assert_eq!(code_of(&again).as_deref(), Some("CYX_LIB_WRONG_STATE"));
    let own = format!(",\"version\":\"{first}\"");
    let same = act(&server, admin(), &entry, ("restore", &own)).await;
    assert_eq!(code_of(&same).as_deref(), Some("CYX_LIB_WRONG_STATE"));
    redraft(&server, &entry, "Sales 2027").await;
    let seen = held(&server, &entry, Some("draft")).await;
    let restored = act(&server, admin(), &entry, ("restore", &own)).await;
    assert_eq!(code_of(&restored), None);
    assert_eq!(held(&server, &entry, Some("draft")).await, first);
    let before = held(&server, &entry, None).await;
    let more = format!(",\"draft\":\"{seen}\"");
    let moved = act(&server, admin(), &entry, ("publish", &more)).await;
    assert_eq!(code_of(&moved).as_deref(), Some("CYX_LIB_STATE_CHANGED"));
    assert_eq!(held(&server, &entry, None).await, before, "nothing changed");
}

#[tokio::test]
async fn con_62_7_case_22_a_version_of_another_entry_and_one_of_nowhere_answer_the_same() {
    let server = Server::new().await;
    let (folder, _) = create_folder(&server, "Sales").await;
    let entry = imported(&server, &folder).await;
    publish(&server, &entry).await;
    let other = imported(&server, &folder).await;
    publish(&server, &other).await;
    let elsewhere = held(&server, &other, Some("published")).await;
    let nowhere = format!("sha256:{}", "00".repeat(32));
    let mut replies = Vec::new();
    for version in [&elsewhere, &nowhere] {
        let more = format!(",\"version\":\"{version}\"");
        for name in ["restore", "download_definition"] {
            replies.push(act(&server, (administrator(), BOTH), &entry, (name, &more)).await);
        }
        let target = format!("/api/v1/entries/{entry}/versions/{version}");
        replies.push(ask(&server, administrator(), BOTH, ("GET", &target, "")).await);
    }
    assert_eq!(code_of(&replies[0]).as_deref(), Some("CYX_LIB_NOT_FOUND"));
    assert!(
        replies.windows(2).all(|pair| pair[0] == pair[1]),
        "{replies:?}"
    );
}

#[tokio::test]
async fn con_62_2_case_24_an_empty_note_is_refused_at_its_place() {
    let server = Server::new().await;
    let (folder, _) = create_folder(&server, "Sales").await;
    let entry = imported(&server, &folder).await;
    let draft = held(&server, &entry, Some("draft")).await;
    let more = format!(",\"draft\":\"{draft}\",\"note\":\"\"");
    let reply = act(&server, (administrator(), BOTH), &entry, ("publish", &more)).await;
    assert_eq!(code_of(&reply).as_deref(), Some("CYX_CON_VALUE_INVALID"));
    assert!(
        format!("{reply:?}").contains("text: \"/note\""),
        "{reply:?}"
    );
}

#[tokio::test]
async fn con_16_7_con_6_10_publish_decides_by_the_report_the_check_answers() {
    let server = Server::new().await;
    let (folder, _) = create_folder(&server, "Sales").await;
    let entry = imported(&server, &folder).await;
    let draft = held(&server, &entry, Some("draft")).await;
    let check = asked("check", &format!(",\"version\":\"{draft}\""));
    let target = format!("/api/v1/entries/{entry}/check");
    let more = format!(",\"draft\":\"{draft}\"");
    let none: &[&str] = &[];
    // Without what the definition names, or with nobody's catalog on the server, nothing is
    // published.
    for metrics in [none, &["SALES"], BOTH] {
        let report = ask(&server, administrator(), metrics, ("POST", &target, &check)).await;
        let report = body_of(&report);
        let publishable = metrics == BOTH;
        assert!(
            report.contains(&format!("\"publishable\":{publishable}")),
            "{report}"
        );
        assert!(!report.contains("PAY"), "{report}");
        let who = (administrator(), metrics);
        let reply = act(&server, who, &entry, ("publish", &more)).await;
        let refusal = (!publishable).then_some("CYX_LIB_NOT_PUBLISHABLE");
        assert_eq!(code_of(&reply).as_deref(), refusal, "{metrics:?}");
    }
    let without = imported(&server, &folder).await;
    let draft = held(&server, &without, Some("draft")).await;
    let on = held(&server, &without, None).await;
    let body = asked(
        "publish",
        &format!(",\"on\":\"{on}\",\"draft\":\"{draft}\""),
    );
    let target = format!("/api/v1/entries/{without}/acts");
    let reply = server.json(administrator(), "POST", &target, &body).await;
    assert_eq!(code_of(&reply).as_deref(), Some("CYX_LIB_NOT_PUBLISHABLE"));
}

#[tokio::test]
async fn con_15_18_case_30a_the_refusal_of_each_act_on_a_version_is_recorded() {
    let server = Server::new().await;
    let (folder, identity) = create_folder(&server, "Sales").await;
    shared_with_readers(&server, &folder, &identity).await;
    let entry = imported(&server, &folder).await;
    let draft = held(&server, &entry, Some("draft")).await;
    let (publish, restore) = (
        format!(",\"draft\":\"{draft}\""),
        format!(",\"version\":\"{draft}\""),
    );
    for (name, more) in [
        ("publish", publish.as_str()),
        ("restore", &restore),
        ("download_definition", ""),
    ] {
        let reply = act(&server, (reader(), BOTH), &entry, (name, more)).await;
        assert_eq!(
            code_of(&reply).as_deref(),
            Some("CYX_LIB_NOT_ALLOWED"),
            "{name}"
        );
        // To someone who may not see it, it does not exist.
        let stranger = someone("zoe", Role::Author, &["elsewhere"]);
        let reply = act(&server, (stranger, BOTH), &entry, (name, more)).await;
        assert_eq!(
            code_of(&reply).as_deref(),
            Some("CYX_LIB_NOT_FOUND"),
            "{name}"
        );
    }
    let records = refused(&server).await;
    let mut acts: Vec<&str> = records.iter().map(|record| record.act.as_str()).collect();
    acts.sort_unstable();
    let expected = ["download_definition", "publish", "restore"];
    assert_eq!(acts, expected.map(|act| [act; 2]).concat());
    for record in &records {
        assert_eq!(written(record, "object"), Some(object("dashboard", &entry)));
    }
}

#[tokio::test]
async fn con_62_4_exp_7_11_download_definition_answers_a_file_to_save() {
    let server = Server::new().await;
    let (folder, _) = create_folder(&server, "Sales").await;
    let entry = imported(&server, &folder).await;
    let who = (administrator(), BOTH);
    let reply = act(&server, who, &entry, ("download_definition", "")).await;
    assert_eq!(code_of(&reply), None);
    let reply = format!("{reply:?}");
    assert!(reply.contains("application/zip"), "{reply}");
    assert!(reply.contains("filename*=UTF-8''Sales.zip"), "{reply}");
}

#[tokio::test]
async fn exp_7_11_a_file_is_given_whole_piece_by_piece_and_stops_when_its_answer_closes() {
    let bytes: Vec<u8> = (0..200_000_u32)
        .map(|index| index.to_le_bytes()[0])
        .collect();
    let file = || DefinitionFile {
        name: "Sales 2026.zip".to_owned(),
        bytes: bytes.clone(),
    };
    let (mut stream, work) = download_of(file()).unwrap().into_course();
    let work = tokio::spawn(work.run());
    let mut received = Vec::new();
    while let Some(piece) = stream.next().await {
        assert!(piece.len() <= 65_536);
        received.extend(piece);
    }
    work.await.unwrap();
    assert_eq!(received, bytes);
    let (stream, work) = download_of(file()).unwrap().into_course();
    drop(stream);
    work.run().await;
}
