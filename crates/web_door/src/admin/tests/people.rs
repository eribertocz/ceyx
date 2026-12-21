//! The refusals of Administration (CON-67.1, CON-67.8, ADM-3.1, ADM-1.2) and the people
//! (CON-67.3, ADM-3.7).

use ceyx_contracts::generated::{ActivityRecordAct, ActivityRecordOutcome};
use ceyx_roles::Role;
use ceyx_text::collation::InterfaceLanguage;

use super::{Server, administrator, body_of, code_of, hex, members, reader};

/// Every route of CON-67.1, as `(method, target)`.
fn every_route(person: &str) -> [(&'static str, String); 8] {
    [
        ("GET", "/api/v1/admin/people".to_owned()),
        ("GET", format!("/api/v1/admin/people/{person}/sessions")),
        (
            "DELETE",
            format!("/api/v1/admin/people/{person}/sessions/{}", hex(0x11)),
        ),
        ("POST", format!("/api/v1/admin/people/{person}/forget")),
        ("GET", "/api/v1/admin/personal_folders".to_owned()),
        ("GET", "/api/v1/admin/health".to_owned()),
        (
            "POST",
            "/api/v1/admin/activity/verify?from=2026-12-01&to=2026-12-07".to_owned(),
        ),
        (
            "GET",
            "/api/v1/admin/activity/download?from=2026-12-01&to=2026-12-07".to_owned(),
        ),
    ]
}

#[tokio::test]
async fn con_67_1_con_67_8_adm_3_1_adm_1_2_case_1_a_reader_is_refused_every_route() {
    let server = Server::new(reader()).await;
    let person = server.person("ana", Some("Ana"), "2026-12-17").await;
    for (method, target) in every_route(&person) {
        let reply = server.ask(method, &target).await;
        assert_eq!(
            code_of(&reply).as_deref(),
            Some("CYX_ADM_NOT_ADMINISTRATOR"),
            "{method} {target}"
        );
    }
    let refused = (
        ActivityRecordOutcome::Refused,
        Some("CYX_ADM_NOT_ADMINISTRATOR".to_owned()),
    );
    let recorded: Vec<_> = server
        .recorded()
        .await
        .into_iter()
        .filter(|(act, ..)| *act != ActivityRecordAct::ChainOpened)
        .collect();
    assert_eq!(
        recorded,
        [
            (
                ActivityRecordAct::ForgetPerson,
                refused.0,
                refused.1.clone()
            ),
            (ActivityRecordAct::SessionsEnded, refused.0, refused.1),
        ]
    );
}

#[tokio::test]
async fn con_67_8_a_route_under_admin_of_no_row_answers_route_not_found() {
    let server = Server::new(administrator()).await;
    for (method, target) in [
        ("GET", "/api/v1/admin/resources"),
        ("POST", "/api/v1/admin/people"),
        ("DELETE", "/api/v1/admin/health"),
    ] {
        let reply = server.ask(method, target).await;
        assert_eq!(
            code_of(&reply).as_deref(),
            Some("CYX_HTTP_ROUTE_NOT_FOUND"),
            "{target}"
        );
    }
}

#[tokio::test]
async fn con_67_3_case_2_people_by_last_sign_in_come_in_pages_of_50_a_forgotten_one_absent() {
    let server = Server::new(administrator()).await;
    for index in 0..120_u32 {
        let day = format!("2026-{:02}-{:02}", 1 + index % 12, 1 + index % 28);
        server
            .person(
                &format!("p{index:03}"),
                Some(&format!("P {index:03}")),
                &day,
            )
            .await;
    }
    let forgotten = server.person("gone", Some("Gone"), "2026-12-28").await;
    let forget = format!("/api/v1/admin/people/{forgotten}/forget");
    assert_eq!(code_of(&server.ask("POST", &forget).await), None);
    let mut sizes = Vec::new();
    let mut days = Vec::new();
    let mut after: Option<String> = None;
    loop {
        let target = match &after {
            None => "/api/v1/admin/people?order=last_sign_in".to_owned(),
            Some(cursor) => format!("/api/v1/admin/people?order=last_sign_in&after={cursor}"),
        };
        let body = body_of(&server.ask("GET", &target).await);
        let page_days = members(&body, "last_sign_in");
        sizes.push(page_days.len());
        days.extend(page_days);
        assert!(!members(&body, "person").contains(&forgotten));
        after = members(&body, "after").into_iter().next();
        if after.is_none() {
            break;
        }
    }
    assert_eq!(sizes, [50, 50, 20]);
    let mut sorted = days.clone();
    sorted.sort_by(|left, right| right.cmp(left));
    assert_eq!(days, sorted);
}

#[tokio::test]
async fn con_67_3_by_name_a_person_without_a_name_comes_after_every_named_one() {
    let server = Server::new(administrator()).await;
    server.person("b", Some("Beto"), "2026-12-01").await;
    let nameless = server.person("n", None, "2026-12-02").await;
    server.person("a", Some("Ana"), "2026-12-03").await;
    let body = body_of(&server.ask("GET", "/api/v1/admin/people").await);
    assert_eq!(members(&body, "name"), ["Ana", "Beto"]);
    assert_eq!(members(&body, "person").last(), Some(&nameless));
    let invalid = server.ask("GET", "/api/v1/admin/people?order=age").await;
    assert_eq!(
        code_of(&invalid).as_deref(),
        Some("CYX_HTTP_PARAMETER_INVALID")
    );
}

#[tokio::test]
async fn con_67_3_adm_3_7_cases_3_and_4_role_and_groups_of_the_newest_session_only_named_groups() {
    let server = Server::new(administrator()).await;
    server.person("ana", Some("Ana"), "2026-12-17").await;
    server.person("rui", Some("Rui"), "2026-12-17").await;
    server.session("ana", 0x21, Role::Reader, &["bi-readers"], 0);
    server.session(
        "ana",
        0x22,
        Role::Author,
        &["sales", "unknown", "bi-readers"],
        60,
    );
    let body = body_of(&server.ask("GET", "/api/v1/admin/people").await);
    let ana = &body[..body.find("\"name\":\"Rui\"").unwrap()];
    assert!(ana.contains("\"role\":\"author\""));
    assert!(ana.contains("\"groups\":[\"sales\",\"bi-readers\"]"));
    assert!(ana.contains("\"sessions_alive\":2"));
    let rui = &body[body.find("\"name\":\"Rui\"").unwrap()..];
    assert!(!rui.contains("\"role\"") && !rui.contains("\"groups\""));
    assert!(rui.contains("\"sessions_alive\":0"));
}

#[tokio::test]
async fn con_67_3_rol_10_4_the_personal_folder_and_role_of_a_person_in_spanish() {
    let mut spanish = administrator();
    spanish.language = InterfaceLanguage::Spanish;
    let server = Server::new(spanish).await;
    server.person("ana", Some("Ana"), "2026-12-17").await;
    server.person("eva", Some("Eva"), "2026-12-16").await;
    super::health::personal_folder(&server, "ana", 3).await;
    server.session("ana", 0x41, Role::Reader, &["bi-readers"], 0);
    server.session("eva", 0x42, Role::Administrator, &["bi-admins"], 0);
    let body = body_of(&server.ask("GET", "/api/v1/admin/people").await);
    let ana = &body[..body.find("\"name\":\"Eva\"").unwrap()];
    assert!(ana.contains("\"personal_folder\":{"));
    assert!(ana.contains("\"role\":\"reader\""));
    let eva = &body[body.find("\"name\":\"Eva\"").unwrap()..];
    assert!(!eva.contains("\"personal_folder\""));
    assert!(eva.contains("\"role\":\"administrator\""));
    let unknown = server.ask("GET", "/api/v1/admin/people?size=3").await;
    assert_eq!(
        code_of(&unknown).as_deref(),
        Some("CYX_HTTP_PARAMETER_INVALID")
    );
}
