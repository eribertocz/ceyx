//! What the acts done tell the event streams of their server at once (CON-14.13), and the
//! trash bin of everyone an administrator lists (CON-67.2).

use super::{
    Server, administrator, asked, body_of, create_folder, dashboard_file, import, member, reader,
};
use crate::library::ActedOn;

#[tokio::test]
async fn con_14_13_each_act_done_tells_the_streams_of_its_server_what_it_acted_on() {
    let server = Server::new().await;
    let (folder, identity) = create_folder(&server, "Sales").await;
    let (entry, entry_identity) = import(&server, &folder).await;
    let body = asked(
        "rename",
        &format!(",\"on\":\"{entry_identity}\",\"name\":\"Margin\""),
    );
    let target = format!("/api/v1/entries/{entry}/acts");
    server.json(administrator(), "POST", &target, &body).await;
    let grants = asked(
        "set_grants",
        &format!(",\"on\":\"{identity}\",\"grants\":[{{\"group\":\"sales\",\"level\":\"view\"}}]"),
    );
    let target = format!("/api/v1/folders/{folder}/acts");
    server.json(administrator(), "POST", &target, &grants).await;
    let folder_id = ceyx_contracts::document::Identifier::parse(&folder).unwrap();
    let entry_id = ceyx_contracts::document::Identifier::parse(&entry).unwrap();
    assert_eq!(
        *server.acted.lock().unwrap(),
        [
            ActedOn::Folders,
            ActedOn::Entry(entry_id.clone()),
            ActedOn::Entry(entry_id),
            ActedOn::Grants(folder_id),
        ]
    );
}

#[tokio::test]
async fn con_67_2_adm_3_8_case_13_an_administrator_lists_the_trash_bin_that_a_reader_does_not_see()
{
    let server = Server::new().await;
    let (folder, _) = create_folder(&server, "Sales").await;
    let (entry, identity) = import(&server, &folder).await;
    let body = asked("delete", &format!(",\"on\":\"{identity}\""));
    let target = format!("/api/v1/entries/{entry}/acts");
    server.json(administrator(), "POST", &target, &body).await;
    let listed = body_of(
        &server
            .get(administrator(), "/api/v1/entries?trash=true")
            .await,
    );
    assert_eq!(member(&listed, "id").as_deref(), Some(entry.as_str()));
    let seen = body_of(&server.get(reader(), "/api/v1/entries?trash=true").await);
    assert!(!seen.contains(&entry));
}

#[tokio::test]
async fn sto_5_2_rol_10_1_an_act_that_stores_a_personal_folder_tells_the_folder_first() {
    let server = Server::new().await;
    let import_own = || {
        server.ask(
            administrator(),
            "POST",
            "/api/v1/entries?way=import",
            "application/zip",
            dashboard_file(),
        )
    };
    let first = body_of(&import_own().await);
    let entry = |body: &str| {
        let id = member(body, "id").unwrap();
        ActedOn::Entry(ceyx_contracts::document::Identifier::parse(&id).unwrap())
    };
    let told = || std::mem::take(&mut *server.acted.lock().unwrap());
    assert_eq!(told(), [ActedOn::Folders, entry(&first)]);
    let second = body_of(&import_own().await);
    assert_eq!(told(), [entry(&second)], "the index knows the folder");
}
