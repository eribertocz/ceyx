//! The sessions of another person, ending one, and forgetting a person (CON-67.1, CON-67.8,
//! CON-19.3, STO-9.4).

use ceyx_contracts::generated::{ActivityRecordAct, ActivityRecordOutcome};
use ceyx_roles::Role;
use ceyx_storage::person::read_person;
use ceyx_storage::sequence::SequenceName;

use super::{Server, administrator, body_of, code_of, hex, is_no_content, members};

#[tokio::test]
async fn con_67_1_case_5_an_administrator_ends_the_phone_session_of_another_person() {
    let server = Server::new(administrator()).await;
    let ana = server.person("ana", Some("Ana"), "2026-12-17").await;
    server.session("ana", 0x31, Role::Author, &["sales"], 0);
    let listed = body_of(
        &server
            .ask("GET", &format!("/api/v1/admin/people/{ana}/sessions"))
            .await,
    );
    assert_eq!(members(&listed, "handle"), [hex(0x31)]);
    assert_eq!(members(&listed, "device"), ["phone"]);
    assert!(listed.contains("\"current\":false"));
    let target = format!("/api/v1/admin/people/{ana}/sessions/{}", hex(0x31));
    assert!(is_no_content(&server.ask("DELETE", &target).await));
    let ended = SequenceName::new(&format!("sessions/{}", hex(0x31))).unwrap();
    assert_eq!(*server.sessions.ended.lock().unwrap(), [ended]);
    let recorded = server.recorded().await;
    assert!(recorded.contains(&(
        ActivityRecordAct::SessionsEnded,
        ActivityRecordOutcome::Done,
        None
    )));
}

#[tokio::test]
async fn con_67_8_case_7_a_person_that_does_not_exist_and_a_session_of_someone_else_are_404() {
    let server = Server::new(administrator()).await;
    let ana = server.person("ana", Some("Ana"), "2026-12-17").await;
    server.person("rui", Some("Rui"), "2026-12-17").await;
    server.session("rui", 0x41, Role::Reader, &["bi-readers"], 0);
    let nobody = "ab".repeat(32);
    for (method, target) in [
        ("GET", format!("/api/v1/admin/people/{nobody}/sessions")),
        (
            "GET",
            "/api/v1/admin/people/NOT-A-PERSON/sessions".to_owned(),
        ),
        ("POST", format!("/api/v1/admin/people/{nobody}/forget")),
        (
            "DELETE",
            format!("/api/v1/admin/people/{ana}/sessions/{}", hex(0x41)),
        ),
        ("DELETE", format!("/api/v1/admin/people/{ana}/sessions/abc")),
    ] {
        let reply = server.ask(method, &target).await;
        assert_eq!(
            code_of(&reply).as_deref(),
            Some("CYX_HTTP_ROUTE_NOT_FOUND"),
            "{target}"
        );
    }
    assert!(server.sessions.ended.lock().unwrap().is_empty());
}

#[tokio::test]
async fn con_67_1_con_19_3_sto_9_4_case_6_forgetting_a_person_ends_their_sessions_and_hides_them() {
    let server = Server::new(administrator()).await;
    let ana = server.person("ana", Some("Ana"), "2026-12-17").await;
    server.session("ana", 0x51, Role::Author, &["sales"], 0);
    server.session("ana", 0x52, Role::Author, &["sales"], 10);
    super::health::personal_folder(&server, "ana", 3).await;
    let listed = body_of(
        &server
            .ask("GET", &format!("/api/v1/admin/people/{ana}/sessions"))
            .await,
    );
    assert_eq!(members(&listed, "handle"), [hex(0x51), hex(0x52)]);
    let target = format!("/api/v1/admin/people/{ana}/forget");
    assert!(is_no_content(&server.ask("POST", &target).await));
    let sequence = SequenceName::new(&format!("people/{ana}")).unwrap();
    assert!(
        read_person(server.store, &sequence)
            .await
            .unwrap()
            .is_gone()
    );
    assert_eq!(server.sessions.ended.lock().unwrap().len(), 2);
    let recorded = server.recorded().await;
    assert!(
        recorded
            .iter()
            .any(|(act, ..)| *act == ActivityRecordAct::ForgetPerson)
    );
    let listed = body_of(&server.ask("GET", "/api/v1/admin/people").await);
    assert!(!members(&listed, "person").contains(&ana));
    let folders = body_of(&server.ask("GET", "/api/v1/admin/personal_folders").await);
    assert!(!folders.contains("\"name\":\"ana\""));
    let again = server.ask("POST", &target).await;
    assert_eq!(code_of(&again).as_deref(), Some("CYX_HTTP_ROUTE_NOT_FOUND"));
}
