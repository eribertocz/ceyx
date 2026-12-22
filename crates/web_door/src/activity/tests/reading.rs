//! Who reads what, and the parameters of a read (CON-15.5, CON-15.15, CON-31.5; test case 20
//! of `contracts/activity.md`).

use ceyx_activity_log::record::RecordedAct;
use ceyx_contracts::error::ErrorCode;

use super::{Log, body_of, failed, not_signed_in, parameter_invalid_at, reader, reply_of};

/// The address of person `number`'s records, `<issuer> <subject>` encoded.
fn person_parameter(number: usize) -> String {
    format!("person=https%3A%2F%2Fid.example.test%2Frealms%2Fceyx%20person-{number}")
}

#[tokio::test]
async fn con_15_5_con_67_9_case_14_a_person_with_own_activity_reads_only_their_own_records() {
    let log = Log::new();
    log.record(RecordedAct::SignIn, 1).await;
    log.record(RecordedAct::SignIn, 2).await;
    log.record(RecordedAct::SignOut, 1).await;
    let handler = log.handler(Ok(reader(1, false)), log.now());

    for target in [
        "/api/v1/activity",
        &format!("/api/v1/activity?{}", person_parameter(1)),
    ] {
        let body = body_of(&reply_of(&handler, target).await);
        assert_eq!(
            body.matches("\"contract\":\"ceyx.activity_record\"")
                .count(),
            2
        );
        assert_eq!(body.matches("person-1").count(), 2);
        assert!(!body.contains("person-2"));
        assert!(body.starts_with("{\"contract\":\"ceyx.page\",\"contract_version\":\"1.0.0\""));
        assert!(body.find("sign_out").unwrap() < body.find("sign_in").unwrap());
        assert!(!body.contains("\"after\""));
    }
}

#[tokio::test]
async fn con_15_5_adm_3_11_someone_with_activity_reads_every_record_and_filters_by_person() {
    let log = Log::new();
    log.record(RecordedAct::SignIn, 1).await;
    log.record(RecordedAct::SignIn, 2).await;
    log.record(RecordedAct::SignOut, 2).await;
    let handler = log.handler(Ok(reader(9, true)), log.now());

    let every = body_of(&reply_of(&handler, "/api/v1/activity").await);
    assert!(every.contains("person-1") && every.contains("person-2"));
    assert!(every.contains("chain_opened"));

    let of_person = format!("/api/v1/activity?{}&act=sign_in", person_parameter(2));
    let body = body_of(&reply_of(&handler, &of_person).await);
    assert_eq!(
        body.matches("\"contract\":\"ceyx.activity_record\"")
            .count(),
        1
    );
    assert!(body.contains("person-2") && body.contains("sign_in"));

    let done = body_of(&reply_of(&handler, "/api/v1/activity?outcome=refused").await);
    assert!(!done.contains("ceyx.activity_record"));
}

#[tokio::test]
async fn con_15_15_con_67_8_case_20_a_person_without_activity_naming_someone_else_is_refused() {
    let log = Log::new();
    log.record(RecordedAct::SignIn, 2).await;
    let handler = log.handler(Ok(reader(1, false)), log.now());
    let target = format!("/api/v1/activity?{}", person_parameter(2));
    assert_eq!(
        reply_of(&handler, &target).await,
        failed(ErrorCode::ACT_NOT_ALLOWED)
    );
}

#[tokio::test]
async fn con_15_15_test_case_20_a_repeated_or_malformed_parameter_names_itself() {
    let log = Log::new();
    let handler = log.handler(Ok(reader(9, true)), log.now());
    for (query, name) in [
        ("act=import&act=move", "act"),
        ("from=yesterday", "from"),
        ("to=2026-06-30", "to"),
        ("act=publishing", "act"),
        ("outcome=attempted", "outcome"),
        ("object=dashboard", "object"),
        ("object=chart:d_sales", "object"),
        ("person=person-1", "person"),
        ("limit=0", "limit"),
        ("limit=201", "limit"),
        ("limit=07", "limit"),
        ("limit=", "limit"),
        ("order=name", "order"),
        ("act=sign_in&trash=true", "trash"),
        ("act=%FF", "act"),
    ] {
        let reply = reply_of(&handler, &format!("/api/v1/activity?{query}")).await;
        assert!(parameter_invalid_at(&reply, name), "{query}: {reply:?}");
    }
    let reply = reply_of(
        &handler,
        "/api/v1/activity?limit=200&from=2026-06-30T05:00:00Z",
    )
    .await;
    assert!(body_of(&reply).contains("ceyx.page"));
}

#[tokio::test]
async fn con_15_5_a_request_without_a_valid_session_reads_nothing() {
    let log = Log::new();
    let handler = log.handler(Err(not_signed_in()), log.now());
    assert_eq!(
        reply_of(&handler, "/api/v1/activity?act=import&act=move").await,
        ceyx_http_server::Reply::failure(not_signed_in())
    );
}

#[test]
fn rol_2_5_rol_2_6_only_an_administrator_not_on_a_screen_reads_every_record() {
    use ceyx_contracts::generated::SessionsSessionKind;
    use ceyx_index::session::SessionPerson;
    use ceyx_roles::Role;

    use super::super::Reader;

    let person = SessionPerson::new(super::ISSUER.to_owned(), "person-1".to_owned());
    for (role, kind, every) in [
        (Role::Administrator, SessionsSessionKind::Person, true),
        (Role::Administrator, SessionsSessionKind::Screen, false),
        (Role::Author, SessionsSessionKind::Person, false),
        (Role::Reader, SessionsSessionKind::Person, false),
    ] {
        let reader = Reader::of(&person, role, kind);
        assert_eq!(reader.person, super::person(1));
        assert_eq!(reader.reads_every_record, every, "{role:?} {kind:?}");
    }
}

#[tokio::test]
async fn con_15_15_object_and_every_delivered_outcome_filter_the_records() {
    let log = Log::new();
    log.record(RecordedAct::SignIn, 1).await;
    let handler = log.handler(Ok(reader(9, true)), log.now());
    for query in [
        "outcome=done",
        "outcome=not_done",
        "outcome=failed",
        "object=dashboard:d_sales",
        "object=person:https%3A%2F%2Fid.example.test%2Frealms%2Fceyx%20person-1",
        "person=https%3A%2F%2Fid.example.test%2Frealms%2Fceyx%20person-1&outcome=done",
    ] {
        let body = body_of(&reply_of(&handler, &format!("/api/v1/activity?{query}")).await);
        assert!(body.contains("ceyx.page"), "{query}");
        let records = body
            .matches("\"contract\":\"ceyx.activity_record\"")
            .count();
        assert_eq!(
            records > 0,
            query.contains("done") && !query.contains("not_done"),
            "{query}"
        );
    }
    for query in [
        "person=%20person-1",
        "person=issuer%20",
        "object=dashboard:",
    ] {
        let reply = reply_of(&handler, &format!("/api/v1/activity?{query}")).await;
        let name = query.split('=').next().unwrap();
        assert!(parameter_invalid_at(&reply, name), "{query}");
    }
}
