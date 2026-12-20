//! The acts through their routes: made on a state named in the body, never in a header, and
//! answered with the item and its identity (CON-26.6, CON-62.3, CON-62.4, EXP-7.8; test cases 4
//! of library-requests and 37 of export).

use super::{Server, administrator, asked, body_of, code_of, create_folder, import, member};

#[tokio::test]
async fn con_62_4_case_4_create_folder_is_201_and_a_rename_200_with_the_new_identity() {
    let server = Server::new().await;
    let (folder, _) = create_folder(&server, "Sales").await;
    let (entry, identity) = import(&server, &folder).await;
    assert!(entry.starts_with("d_"));
    let body = asked(
        "rename",
        &format!(",\"on\":\"{identity}\",\"name\":\"Margin\""),
    );
    let target = format!("/api/v1/entries/{entry}/acts");
    let reply = server.json(administrator(), "POST", &target, &body).await;
    let text = format!("{reply:?}");
    assert!(text.contains("Ok") && text.contains("Identity"), "{text}");
    let renamed = body_of(&reply);
    assert_eq!(member(&renamed, "name").as_deref(), Some("Margin"));
    assert_ne!(member(&renamed, "identity"), Some(identity));
}

#[tokio::test]
async fn con_26_6_an_act_without_on_in_its_body_is_refused_whatever_its_headers() {
    let server = Server::new().await;
    let (folder, _) = create_folder(&server, "Sales").await;
    let (entry, _) = import(&server, &folder).await;
    let body = asked("rename", ",\"name\":\"Margin\"");
    let target = format!("/api/v1/entries/{entry}/acts");
    let reply = server.json(administrator(), "POST", &target, &body).await;
    assert_eq!(code_of(&reply).as_deref(), Some("CYX_CON_FIELD_MISSING"));
    assert!(format!("{reply:?}").contains("\"/on\""));
}

#[tokio::test]
async fn con_62_3_case_3_a_move_tried_changes_nothing_and_answers_an_access_preview() {
    let server = Server::new().await;
    let (folder, _) = create_folder(&server, "Sales").await;
    let (other, _) = create_folder(&server, "Finance").await;
    let (entry, identity) = import(&server, &folder).await;
    let body = asked(
        "move",
        &format!(",\"on\":\"{identity}\",\"folder\":\"{other}\",\"try\":true"),
    );
    let target = format!("/api/v1/entries/{entry}/acts");
    let reply = server.json(administrator(), "POST", &target, &body).await;
    assert!(body_of(&reply).contains("\"contract\":\"ceyx.access_preview\""));
    let read = server
        .get(administrator(), &format!("/api/v1/entries/{entry}"))
        .await;
    assert_eq!(member(&body_of(&read), "identity"), Some(identity));
}

#[tokio::test]
async fn exp_7_8_case_37_an_import_sent_as_json_is_not_an_import() {
    let server = Server::new().await;
    let reply = server
        .ask(
            administrator(),
            "POST",
            "/api/v1/entries?way=import",
            "application/json",
            b"{}".to_vec(),
        )
        .await;
    assert_eq!(code_of(&reply).as_deref(), Some("CYX_HTTP_BODY_INVALID"));
}

#[tokio::test]
async fn con_17_7_case_15_a_folder_deleted_through_its_route_answers_it_with_its_trash() {
    let server = Server::new().await;
    let (folder, identity) = create_folder(&server, "Sales").await;
    import(&server, &folder).await;
    let body = asked("delete_folder", &format!(",\"on\":\"{identity}\""));
    let target = format!("/api/v1/folders/{folder}/acts");
    let deleted = body_of(&server.json(administrator(), "POST", &target, &body).await);
    assert!(deleted.contains("\"trash\":{"), "{deleted}");
    let listed = body_of(
        &server
            .get(administrator(), "/api/v1/folders?trash=true")
            .await,
    );
    assert!(listed.contains(&folder));
    let entries = body_of(
        &server
            .get(
                administrator(),
                &format!("/api/v1/entries?trash=true&folder={folder}"),
            )
            .await,
    );
    assert!(entries.contains("\"with\""), "{entries}");
}
