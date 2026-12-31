//! The records of the refused acts of the library (CON-15.9, CON-15.18; test cases 33a to 33c of
//! `contracts/activity.md`).

use ceyx_contracts::document::{Node, SafeInteger};
use ceyx_contracts::generated::{ActivityRecordDocument, write_activity_record};
use ceyx_roles::Role;
use ceyx_storage::store::ObjectStore;

use super::super::LibraryPerson;
use super::{
    Server, administrator, asked, body_of, code_of, create_folder, dashboard_file, import, member,
    reader, someone,
};

/// The records of `server` with the outcome `refused`, the oldest first.
pub(super) async fn refused(server: &Server) -> Vec<ActivityRecordDocument> {
    server.recorder.close().await.unwrap();
    let filters = ceyx_activity_log::read::Filters {
        person: None,
        object: None,
        act: None,
        outcome: Some(ceyx_activity_log::read::Delivered::Refused),
        from: None,
        to: None,
        after: None,
    };
    let store: &dyn ObjectStore = server.store;
    let page = ceyx_activity_log::read::read_page(store, &filters, 200)
        .await
        .unwrap();
    let mut records = page.records;
    records.reverse();
    records
}

/// The member `name` of `record` as it is written, or `None`.
pub(super) fn written(record: &ActivityRecordDocument, name: &str) -> Option<Node> {
    let Node::Object(members) = write_activity_record(record) else {
        panic!("a record is an object");
    };
    members
        .into_iter()
        .find(|(member, _)| member == name)
        .map(|(_, value)| value)
}

/// The object `{"id": id, "kind": kind}` of a record.
pub(super) fn object(kind: &str, id: &str) -> Node {
    Node::Object(vec![
        ("id".to_owned(), Node::Text(id.to_owned())),
        ("kind".to_owned(), Node::Text(kind.to_owned())),
    ])
}

/// Shares `folder`, in its state `identity`, with the readers, who may then view it, and
/// answers its new identity.
pub(super) async fn shared_with_readers(server: &Server, folder: &str, identity: &str) -> String {
    let grants = ",\"grants\":[{\"group\":\"bi-readers\",\"level\":\"view\"}]";
    let body = asked("set_grants", &format!(",\"on\":\"{identity}\"{grants}"));
    let target = format!("/api/v1/folders/{folder}/acts");
    let reply = server.json(administrator(), "POST", &target, &body).await;
    member(&body_of(&reply), "identity").unwrap()
}

/// The code of the answer to the act `request` of `person` on `item`, with the members `more`.
async fn act(
    server: &Server,
    person: LibraryPerson,
    item: &str,
    request: &str,
    more: &str,
) -> Option<String> {
    let target = format!("/api/v1/{item}/acts");
    let body = asked(request, more);
    code_of(&server.json(person, "POST", &target, &body).await)
}

#[tokio::test]
async fn con_15_9_con_15_18_test_case_33a_the_refusals_of_a_minute_past_10_are_summed() {
    let server = Server::new().await;
    let (folder, identity) = create_folder(&server, "Sales").await;
    let identity = shared_with_readers(&server, &folder, &identity).await;
    let item = format!("folders/{folder}");
    let more = format!(",\"on\":\"{identity}\",\"name\":\"Mine\"");
    for _ in 0..14 {
        let code = act(&server, reader(), &item, "rename_folder", &more).await;
        assert_eq!(code.as_deref(), Some("CYX_LIB_NOT_ALLOWED"));
    }
    let records = refused(&server).await;
    let (summed, renames): (Vec<_>, Vec<_>) = records
        .iter()
        .partition(|record| record.act.as_str() == "refusals_summed");
    assert_eq!(renames.len(), 10);
    for record in renames {
        assert_eq!(record.act.as_str(), "rename_folder");
        assert_eq!(record.error.as_deref(), Some("CYX_LIB_NOT_ALLOWED"));
        assert_eq!(written(record, "object"), Some(object("folder", &folder)));
        assert_eq!((&record.before, &record.after), (&None, &None));
    }
    assert_eq!(summed.len(), 1);
    assert_eq!(summed[0].count.map(SafeInteger::get), Some(4));
}

#[tokio::test]
async fn con_15_18_pri_8_test_case_33b_a_hidden_item_is_recorded_as_one_that_does_not_exist() {
    let server = Server::new().await;
    let (folder, _) = create_folder(&server, "Board").await;
    let (entry, identity) = import(&server, &folder).await;
    let more = format!(",\"on\":\"{identity}\",\"name\":\"Mine\"");
    for id in [entry.as_str(), "e_nothing"] {
        let code = act(&server, reader(), &format!("entries/{id}"), "rename", &more).await;
        assert_eq!(code.as_deref(), Some("CYX_LIB_NOT_FOUND"));
    }
    let records = refused(&server).await;
    assert_eq!(records.len(), 2);
    assert_eq!(
        written(&records[0], "object"),
        Some(object("dashboard", &entry))
    );
    assert_eq!(
        written(&records[1], "object"),
        Some(object("dashboard", "e_nothing"))
    );
    let differing = ["record_id", "at", "request_id", "previous", "object"];
    let same = |record: &ActivityRecordDocument| {
        let Node::Object(mut members) = write_activity_record(record) else {
            panic!("a record is an object");
        };
        members.retain(|(name, _)| !differing.contains(&name.as_str()));
        members
    };
    assert_eq!(same(&records[0]), same(&records[1]));
}

#[tokio::test]
async fn con_15_18_test_case_33c_only_the_refusal_of_a_right_is_recorded() {
    let server = Server::new().await;
    let (folder, identity) = create_folder(&server, "Sales").await;
    shared_with_readers(&server, &folder, &identity).await;
    let (entry, before) = import(&server, &folder).await;
    let author = || someone("eva", Role::Author, &["bi-readers"]);
    let target = format!("/api/v1/entries?way=import&folder={folder}");
    let file = dashboard_file();
    let refusal = server
        .ask(author(), "POST", &target, "application/zip", file)
        .await;
    assert_eq!(code_of(&refusal).as_deref(), Some("CYX_LIB_NOT_ALLOWED"));
    let item = format!("entries/{entry}");
    let rename = |name: &str| format!(",\"on\":\"{before}\",\"name\":\"{name}\"");
    let first = act(&server, administrator(), &item, "rename", &rename("A")).await;
    assert_eq!(first, None);
    let old = act(&server, administrator(), &item, "rename", &rename("B")).await;
    assert_eq!(old.as_deref(), Some("CYX_LIB_STATE_CHANGED"));
    let taken = asked("create_folder", ",\"name\":\"Sales\"");
    let taken = server
        .json(administrator(), "POST", "/api/v1/folders", &taken)
        .await;
    assert_eq!(code_of(&taken).as_deref(), Some("CYX_LIB_NAME_TAKEN"));
    let records = refused(&server).await;
    assert_eq!(records.len(), 1, "{records:?}");
    assert_eq!(records[0].act.as_str(), "import");
    assert_eq!(
        written(&records[0], "object"),
        Some(object("folder", &folder))
    );
}

#[tokio::test]
async fn con_15_18_the_object_of_a_refused_act_and_what_is_never_recorded() {
    let server = Server::new().await;
    let (folder, identity) = create_folder(&server, "Sales").await;
    let identity = shared_with_readers(&server, &folder, &identity).await;
    let (entry, on) = import(&server, &folder).await;
    let top = asked("create_folder", ",\"name\":\"Mine\"");
    let top = server.json(reader(), "POST", "/api/v1/folders", &top).await;
    assert_eq!(code_of(&top).as_deref(), Some("CYX_LIB_NOT_ALLOWED"));
    let item = format!("entries/{entry}");
    let tags = format!(",\"on\":\"{on}\",\"tags\":[]");
    let code = act(&server, reader(), &item, "set_tags", &tags).await;
    assert_eq!(code.as_deref(), Some("CYX_LIB_NOT_ALLOWED"));
    // An act tried is no act, and what is no `id` names nothing.
    let tried = format!(",\"on\":\"{identity}\",\"try\":true");
    let code = act(
        &server,
        reader(),
        &format!("folders/{folder}"),
        "move_folder",
        &tried,
    )
    .await;
    assert_eq!(code.as_deref(), Some("CYX_LIB_NOT_ALLOWED"));
    let code = act(&server, reader(), "entries/no%20id", "set_tags", &tags).await;
    assert_eq!(code.as_deref(), Some("CYX_LIB_NOT_FOUND"));
    let records = refused(&server).await;
    let mut objects: Vec<_> = records
        .iter()
        .map(|record| (record.act.as_str(), written(record, "object")))
        .collect();
    objects.sort_by_key(|(act, _)| *act);
    assert_eq!(
        objects,
        [
            ("create_folder", None),
            ("set_tags", Some(object("dashboard", &entry))),
        ]
    );
}
