//! What every route answers before its item is read: a path that names no item, a request with
//! no session, and the list of the top with the person's own personal folder (CON-13.4,
//! ERR-1.5, CON-64.4, ROL-10.1).

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_http_server::{Handler, RequestHead};
use ceyx_roles::Role;
use ceyx_storage::tree::FolderOwner;

use super::{
    LibraryRoutes, OwnerFuture, PersonFuture, Server, administrator, asked, body_of, code_of, kept,
    request, someone,
};
use crate::library::LibrarySessions;

/// The sessions of a request without one.
struct NoSession;

impl LibrarySessions for NoSession {
    fn person_of<'r>(&'r self, _: &'r RequestHead) -> PersonFuture<'r> {
        Box::pin(std::future::ready(Err(Failure::new(
            ErrorCode::SIGN_REQUIRED,
        ))))
    }

    fn new_owner<'r>(&'r self, _: &'r FolderOwner) -> OwnerFuture<'r> {
        Box::pin(std::future::ready(Ok(None)))
    }
}

#[tokio::test]
async fn con_13_4_err_1_5_a_path_that_has_not_the_form_of_an_id_names_nothing() {
    let server = Server::new().await;
    let body = asked("delete", ",\"on\":\"sha256:00\"");
    for (method, target) in [
        ("GET", "/api/v1/folders/Not-an-id"),
        ("GET", "/api/v1/entries/Not-an-id"),
        ("POST", "/api/v1/folders/Not-an-id/acts"),
        ("POST", "/api/v1/entries/Not-an-id/acts"),
    ] {
        let reply = server.json(administrator(), method, target, &body).await;
        assert_eq!(
            code_of(&reply).as_deref(),
            Some("CYX_LIB_NOT_FOUND"),
            "{target}"
        );
    }
}

#[tokio::test]
async fn sgn_4_5_a_request_without_a_session_is_refused() {
    let server = Server::new().await;
    let routes = LibraryRoutes {
        sessions: kept(NoSession),
        ..server.routes(administrator())
    };
    let reply = routes
        .handle(request(
            "GET",
            "/api/v1/folders",
            "application/json",
            Vec::new(),
        ))
        .await;
    assert_eq!(code_of(&reply).as_deref(), Some("CYX_SIGN_REQUIRED"));
}

#[tokio::test]
async fn con_64_4_the_top_lists_the_own_personal_folder_before_it_is_stored() {
    let server = Server::new().await;
    let author = someone("ana", Role::Author, &["sales"]);
    let listed = body_of(&server.get(author, "/api/v1/folders").await);
    assert!(listed.contains("\"personal\""), "{listed}");
    let mut screen = someone("ana", Role::Author, &["sales"]);
    screen.screen = true;
    let entries = server.get(screen, "/api/v1/entries").await;
    assert!(code_of(&entries).is_none(), "{entries:?}");
    let reply = server
        .get(administrator(), "/api/v1/entries?limit=1000")
        .await;
    assert_eq!(
        code_of(&reply).as_deref(),
        Some("CYX_HTTP_PARAMETER_INVALID")
    );
}

#[tokio::test]
async fn con_62_1_a_creation_with_an_unknown_parameter_or_body_is_refused() {
    let server = Server::new().await;
    let reply = server
        .json(administrator(), "POST", "/api/v1/entries?colour=red", "{}")
        .await;
    assert_eq!(
        code_of(&reply).as_deref(),
        Some("CYX_HTTP_PARAMETER_INVALID")
    );
    for target in ["/api/v1/entries", "/api/v1/folders"] {
        let reply = server.json(administrator(), "POST", target, "[]").await;
        assert!(code_of(&reply).is_some(), "{target}");
    }
    let body = asked("create_folder", ",\"name\":\"Sales\"");
    server
        .json(administrator(), "POST", "/api/v1/folders", &body)
        .await;
    let again = server
        .json(administrator(), "POST", "/api/v1/folders", &body)
        .await;
    assert!(code_of(&again).is_some(), "{again:?}");
}
