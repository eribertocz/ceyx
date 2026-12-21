//! The acts on folders through their route: each answered with the folder and its new identity,
//! or, tried, with an access preview that changes nothing (CON-17.10, CON-62.3, CON-62.4).

use super::{Server, administrator, asked, body_of, code_of, create_folder, import, member};

/// The reply to the folder act `request` with the members `more` on `folder`.
async fn folder_act(server: &Server, folder: &str, request: &str, more: &str) -> String {
    let body = asked(request, more);
    let target = format!("/api/v1/folders/{folder}/acts");
    let reply = server.json(administrator(), "POST", &target, &body).await;
    assert!(code_of(&reply).is_none(), "{reply:?}");
    body_of(&reply)
}

#[tokio::test]
async fn con_62_4_a_folder_renamed_then_moved_answers_each_time_its_new_identity() {
    let server = Server::new().await;
    let (folder, identity) = create_folder(&server, "Sales").await;
    let (other, _) = create_folder(&server, "Finance").await;
    let renamed = folder_act(
        &server,
        &folder,
        "rename_folder",
        &format!(",\"on\":\"{identity}\",\"name\":\"Margin\""),
    )
    .await;
    assert_eq!(member(&renamed, "name").as_deref(), Some("Margin"));
    let after_rename = member(&renamed, "identity").unwrap();
    assert_ne!(after_rename, identity);
    let moved = folder_act(
        &server,
        &folder,
        "move_folder",
        &format!(",\"on\":\"{after_rename}\",\"parent\":\"{other}\""),
    )
    .await;
    assert_eq!(member(&moved, "parent"), Some(other));
}

#[tokio::test]
async fn con_62_3_a_folder_move_and_grants_tried_change_nothing() {
    let server = Server::new().await;
    let (folder, identity) = create_folder(&server, "Sales").await;
    let (other, _) = create_folder(&server, "Finance").await;
    import(&server, &folder).await;
    let moved = folder_act(
        &server,
        &folder,
        "move_folder",
        &format!(",\"on\":\"{identity}\",\"parent\":\"{other}\",\"try\":true"),
    )
    .await;
    assert!(
        moved.contains("\"contract\":\"ceyx.access_preview\""),
        "{moved}"
    );
    let granted = folder_act(
        &server,
        &folder,
        "set_grants",
        &format!(
            ",\"on\":\"{identity}\",\"grants\":[{{\"group\":\"sales\",\"level\":\"view\"}}],\
             \"try\":true"
        ),
    )
    .await;
    assert!(
        granted.contains("\"contract\":\"ceyx.access_preview\""),
        "{granted}"
    );
    let read = body_of(
        &server
            .get(administrator(), &format!("/api/v1/folders/{folder}"))
            .await,
    );
    assert_eq!(member(&read, "identity"), Some(identity));
}

#[tokio::test]
async fn con_62_4_grants_set_on_a_folder_are_in_the_folder_it_answers() {
    let server = Server::new().await;
    let (folder, identity) = create_folder(&server, "Sales").await;
    let granted = folder_act(
        &server,
        &folder,
        "set_grants",
        &format!(",\"on\":\"{identity}\",\"grants\":[{{\"group\":\"sales\",\"level\":\"edit\"}}]"),
    )
    .await;
    assert!(granted.contains("\"group\":\"sales\""), "{granted}");
    assert_ne!(member(&granted, "identity"), Some(identity));
}

#[tokio::test]
async fn con_17_7_a_folder_deleted_then_recovered_leaves_the_trash_bin() {
    let server = Server::new().await;
    let (folder, identity) = create_folder(&server, "Sales").await;
    let deleted = folder_act(
        &server,
        &folder,
        "delete_folder",
        &format!(",\"on\":\"{identity}\""),
    )
    .await;
    let in_trash = member(&deleted, "identity").unwrap();
    let recovered = folder_act(
        &server,
        &folder,
        "recover_folder",
        &format!(",\"on\":\"{in_trash}\""),
    )
    .await;
    assert!(!recovered.contains("\"trash\":{"), "{recovered}");
    let listed = body_of(
        &server
            .get(administrator(), "/api/v1/folders?trash=true")
            .await,
    );
    assert!(!listed.contains(&folder));
}

#[tokio::test]
async fn con_17_10_a_folder_reassigned_to_no_known_person_is_not_allowed() {
    let server = Server::new().await;
    let (folder, identity) = create_folder(&server, "Sales").await;
    let body = asked(
        "reassign_personal_folder",
        &format!(
            ",\"on\":\"{identity}\",\"owner\":{{\"issuer\":\"https://id.example.test\",\
             \"subject\":\"nobody\"}}"
        ),
    );
    let target = format!("/api/v1/folders/{folder}/acts");
    let reply = server.json(administrator(), "POST", &target, &body).await;
    assert_eq!(code_of(&reply).as_deref(), Some("CYX_LIB_NOT_ALLOWED"));
}
