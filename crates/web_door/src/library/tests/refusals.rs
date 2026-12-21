//! What the routes refuse before any item is read, and what comes in a later version
//! (CON-62.1, CON-62.2, CON-62.5, CON-64.3; test cases 1, 2, 5 and 10 of library-requests).

use ceyx_http_server::{ReleaseVersion, Reply};

use super::{Server, administrator, asked, code_of, create_folder, import};

#[tokio::test]
async fn con_16_22_con_64_3_case_10_a_parameter_outside_its_form_is_refused() {
    let server = Server::new().await;
    for target in [
        "/api/v1/entries?kind=report",
        "/api/v1/entries?limit=201",
        "/api/v1/entries?trash=false",
        "/api/v1/entries?folder=a&folder=b",
        "/api/v1/entries?colour=red",
        "/api/v1/folders?parent=no%20id",
    ] {
        let reply = server.get(administrator(), target).await;
        assert_eq!(
            code_of(&reply).as_deref(),
            Some("CYX_HTTP_PARAMETER_INVALID"),
            "{target}"
        );
    }
}

#[tokio::test]
async fn con_62_1_case_1_a_request_a_route_does_not_take_is_a_body_invalid() {
    let server = Server::new().await;
    let (folder, identity) = create_folder(&server, "Sales").await;
    let body = asked(
        "rename",
        &format!(",\"on\":\"{identity}\",\"name\":\"Other\""),
    );
    let target = format!("/api/v1/folders/{folder}/acts");
    let reply = server.json(administrator(), "POST", &target, &body).await;
    assert_eq!(code_of(&reply).as_deref(), Some("CYX_HTTP_BODY_INVALID"));
    let body = asked("delete", &format!(",\"on\":\"{identity}\""));
    let reply = server
        .json(administrator(), "POST", "/api/v1/search", &body)
        .await;
    assert_eq!(code_of(&reply).as_deref(), Some("CYX_HTTP_BODY_INVALID"));
}

#[tokio::test]
async fn con_62_2_case_2_try_only_where_it_is_taken_and_at_most_20_tags() {
    let server = Server::new().await;
    let (folder, _) = create_folder(&server, "Sales").await;
    let (entry, identity) = import(&server, &folder).await;
    let target = format!("/api/v1/entries/{entry}/acts");
    let body = asked(
        "rename",
        &format!(",\"on\":\"{identity}\",\"name\":\"A\",\"try\":true"),
    );
    let reply = server.json(administrator(), "POST", &target, &body).await;
    assert_eq!(code_of(&reply).as_deref(), Some("CYX_CON_UNKNOWN_FIELD"));
    let tags: Vec<String> = (0..21).map(|index| format!("\"t{index}\"")).collect();
    let body = asked(
        "set_tags",
        &format!(",\"on\":\"{identity}\",\"tags\":[{}]", tags.join(",")),
    );
    let reply = server.json(administrator(), "POST", &target, &body).await;
    assert_eq!(code_of(&reply).as_deref(), Some("CYX_CON_LIMIT"));
}

#[tokio::test]
async fn con_62_5_case_5_a_request_of_a_later_version_is_not_yet_available() {
    let server = Server::new().await;
    let (folder, _) = create_folder(&server, "Sales").await;
    let (entry, identity) = import(&server, &folder).await;
    let target = format!("/api/v1/entries/{entry}/acts");
    let publish = asked("publish", &format!(",\"on\":\"{identity}\""));
    let records = server.store.count("activity/");
    let create = asked("create_dashboard", ",\"way\":\"empty\"");
    let save = asked("save_library_panel", "");
    for (reply, version) in [
        (
            server
                .json(administrator(), "POST", &target, &publish)
                .await,
            (0, 5),
        ),
        (
            server
                .json(administrator(), "POST", "/api/v1/entries", &create)
                .await,
            (0, 10),
        ),
        (
            server
                .json(administrator(), "POST", "/api/v1/entries", &save)
                .await,
            (0, 15),
        ),
        (
            server
                .get(administrator(), "/api/v1/entries?broken=true")
                .await,
            (0, 10),
        ),
        (
            server
                .get(administrator(), "/api/v1/entries?order=opened")
                .await,
            (0, 5),
        ),
    ] {
        let expected = Reply::not_yet_available(ReleaseVersion::new(version.0, version.1, 0));
        assert_eq!(reply, expected);
    }
    assert_eq!(server.store.count("activity/"), records);
}
