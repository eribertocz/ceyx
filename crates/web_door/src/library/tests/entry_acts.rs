//! The acts on entries through their route, each answered with the entry and its new identity
//! (CON-16.12, CON-62.4), and the import refused at its place in the file (EXP-7.10).

use super::{
    Server, administrator, asked, body_of, code_of, create_folder, import, member, zip_of,
};

/// The reply to the entry act `request` with the members `more` on `entry`, which succeeded.
async fn entry_act(server: &Server, entry: &str, request: &str, more: &str) -> String {
    let body = asked(request, more);
    let target = format!("/api/v1/entries/{entry}/acts");
    let reply = server.json(administrator(), "POST", &target, &body).await;
    assert!(code_of(&reply).is_none(), "{reply:?}");
    body_of(&reply)
}

#[tokio::test]
async fn con_16_12_tags_endorsement_and_the_trash_bin_through_the_route() {
    let server = Server::new().await;
    let (folder, _) = create_folder(&server, "Sales").await;
    let (entry, identity) = import(&server, &folder).await;
    let tagged = entry_act(
        &server,
        &entry,
        "set_tags",
        &format!(",\"on\":\"{identity}\",\"tags\":[\"margin\"]"),
    )
    .await;
    assert!(tagged.contains("\"margin\""), "{tagged}");
    let mut on = member(&tagged, "identity").unwrap();
    for request in ["endorse", "remove_endorsement", "delete", "recover"] {
        let after = entry_act(&server, &entry, request, &format!(",\"on\":\"{on}\"")).await;
        let next = member(&after, "identity").unwrap();
        assert_ne!(next, on, "{request}");
        on = next;
    }
    let read = body_of(
        &server
            .get(administrator(), &format!("/api/v1/entries/{entry}"))
            .await,
    );
    assert!(!read.contains("\"trash\":{"), "{read}");
}

#[tokio::test]
async fn con_16_5_search_by_kind_keeps_only_that_kind() {
    let server = Server::new().await;
    let (folder, _) = create_folder(&server, "Sales").await;
    let (entry, _) = import(&server, &folder).await;
    let body = asked("search", ",\"text\":\"sales\",\"kind\":\"dashboard\"");
    let found = body_of(
        &server
            .json(administrator(), "POST", "/api/v1/search", &body)
            .await,
    );
    assert!(found.contains(&entry));
    let body = asked("search", ",\"text\":\"sales\",\"kind\":\"pattern\"");
    let none = body_of(
        &server
            .json(administrator(), "POST", "/api/v1/search", &body)
            .await,
    );
    assert!(none.contains("\"items\":[]"));
    let listed = body_of(
        &server
            .get(administrator(), "/api/v1/entries?kind=library_panel")
            .await,
    );
    assert!(!listed.contains(&entry));
}

#[tokio::test]
async fn exp_7_10_an_import_refused_is_answered_at_its_place_in_the_file() {
    let server = Server::new().await;
    let (folder, _) = create_folder(&server, "Sales").await;
    let target = format!("/api/v1/entries?way=import&folder={folder}");
    let invalid = zip_of(&[("dashboard.json", b"{\"contract\":\"ceyx.dashboard\"}")]);
    let reply = server
        .ask(administrator(), "POST", &target, "application/zip", invalid)
        .await;
    assert!(code_of(&reply).is_some(), "{reply:?}");
    let reply = server
        .ask(
            administrator(),
            "POST",
            &target,
            "application/zip",
            b"not a zip".to_vec(),
        )
        .await;
    assert_eq!(code_of(&reply).as_deref(), Some("CYX_EXP_IMPORT_INVALID"));
}

#[tokio::test]
async fn exp_7_8_a_folder_without_import_is_a_parameter_invalid() {
    let server = Server::new().await;
    let (folder, _) = create_folder(&server, "Sales").await;
    let body = asked("create_dashboard", ",\"way\":\"empty\"");
    let target = format!("/api/v1/entries?folder={folder}");
    let reply = server.json(administrator(), "POST", &target, &body).await;
    assert_eq!(
        code_of(&reply).as_deref(),
        Some("CYX_HTTP_PARAMETER_INVALID")
    );
    let reply = server
        .json(administrator(), "POST", "/api/v1/entries?way=copy", &body)
        .await;
    assert_eq!(
        code_of(&reply).as_deref(),
        Some("CYX_HTTP_PARAMETER_INVALID")
    );
}
