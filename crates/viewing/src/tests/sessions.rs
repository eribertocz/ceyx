//! The session of Accipiter behind an opening, when it ends, and the token of the person, when it is
//! refused (CON-9.15, CON-10.9, CON-10.13, ERR-3.4).

use std::sync::atomic::Ordering;

use ceyx_accipiter_client::ResultFormat;
use ceyx_contracts::frames::FrameKind;
use ceyx_contracts::generated::PanelResultReceiptRole;

use super::planner::{Asks, comparison, months, one, value};
use super::sink::{Browser, code};
use super::world::{World, ana, asks};
use crate::view::node::{items, member, text};

/// A failure that refuses `times` requests of `operation` with `code`.
fn refusal(code: &str) -> String {
    format!(r#"{{"refusal":{{"code":"{code}"}}}}"#)
}

/// What a browser receives of a call on `open` that asks `panels`.
async fn answered(world: &World, open: &str, panels: &[&str]) -> Browser {
    let call = world.call("c", open, &asks(panels)).await.unwrap();
    let browser = Browser::default();
    call.run(&browser).await;
    browser
}

#[tokio::test]
async fn con_9_15_case_24_a_session_that_ended_is_opened_again_on_the_same_publication() {
    let ended = [
        "ACC_SES_EXPIRED",
        "ACC_SES_MODEL_WITHDRAWN",
        "ACC_SES_PINNED_STATE_GONE",
        "ACC_SES_PUBLICATION_WITHDRAWN",
        "ACC_SES_TICKET_INVALID",
    ];
    for code in ended {
        let world = World::new();
        world.planner.tell("p_2", one(value(2)));
        world.planner.tell("p_3", one(value(3)));
        let opening = world.opened(&ana()).await;
        let before = world.sessions.opening_now(&ana().session, &opening.open);
        let before = before.unwrap();
        let figures = answered(&world, &opening.open, &["p_1"]).await.answer(0);
        // Each query of the call finds it ended once, and all of them before it is open again: what the
        // first one opened is kept only once the three ended, after that of the figures.
        world.sessions.ends_awaited.store(4, Ordering::SeqCst);
        let refusal = refusal(code);
        let failures = [
            ("query:p_kpi_01/value", 1, &*refusal),
            ("query:p_kpi_02/value", 1, &*refusal),
            ("query:p_kpi_03/value", 1, &*refusal),
        ];
        world.laboratory.fails(&failures).await;
        let panels = ["p_1", "p_2", "p_3"];
        let browser = answered(&world, &opening.open, &panels).await;
        assert!(browser.states().values().all(|state| state == "ready"));
        let again = browser.answer(0);
        assert_eq!(items(&again, "rows"), items(&figures, "rows"));
        let after = world.sessions.opening_now(&ana().session, &opening.open);
        let after = after.unwrap();
        assert_ne!(after.ticket, before.ticket);
        assert_eq!(
            after.description.publication,
            before.description.publication
        );
        assert_eq!(
            after.description.reference_time,
            before.description.reference_time
        );
        // One query opened it, and the others used what it found.
        assert_eq!(world.laboratory.count("requests", "openSession").await, 2);
    }
}

#[tokio::test]
async fn con_9_15_con_10_9_case_25_an_opening_that_cannot_go_on_is_not_current() {
    let expired = refusal("ACC_SES_EXPIRED");
    let reasons = [
        ("ACC_SES_PUBLICATION_NOT_AVAILABLE", "publication_gone"),
        ("ACC_SES_PUBLICATION_WITHDRAWN", "publication_gone"),
        ("ACC_SES_MODEL_INCOMPATIBLE", "model_changed"),
    ];
    for (code, reason) in reasons {
        let world = World::new();
        let opening = world.opened(&ana()).await;
        let refused = refusal(code);
        let failures = [("query", 0, &*expired), ("openSession", 0, &*refused)];
        world.laboratory.fails(&failures).await;
        for _ in 0..2 {
            let answer = answered(&world, &opening.open, &["p_1"]).await.answer(0);
            assert_eq!(text(&answer, "state"), Some("not_current"), "{code}");
            let not_current = member(&answer, "not_current").unwrap();
            assert_eq!(text(not_current, "reason"), Some(reason));
            assert!(member(&answer, "rows").is_none());
        }
    }
}

#[tokio::test]
async fn con_9_15_never_answers_with_data_of_another_moment_or_another_model() {
    let expired = refusal("ACC_SES_EXPIRED");
    let failure = format!(r#""failures":[{{"operation":"query","times":1,"fault":{expired}}}]"#);
    let cases = [
        (r#""manifest_id":"m-2099-01-01-01""#, "past_only"),
        (r#""model":"v99""#, "model_changed"),
    ];
    for (changed, reason) in cases {
        let world = World::new();
        let opening = world.opened(&ana()).await;
        world
            .laboratory
            .case(&format!("{{{changed},{failure}}}"))
            .await;
        let answer = answered(&world, &opening.open, &["p_1"]).await.answer(0);
        let not_current = member(&answer, "not_current").unwrap();
        assert_eq!(text(not_current, "reason"), Some(reason));
        assert_eq!(world.laboratory.count("requests", "query").await, 1);
    }
}

#[tokio::test]
async fn err_3_4_a_token_refused_in_use_is_renewed_once_and_the_query_sent_again() {
    let world = World::new();
    let opening = world.opened(&ana()).await;
    // The laboratory expects the token of the second generation from now on.
    let people = r#"{"people":{"ana":{"token":"any.eyJzdWIiOiJhbmEifQ.2"}}}"#;
    world.laboratory.case(people).await;
    let browser = answered(&world, &opening.open, &["p_1"]).await;
    assert_eq!(browser.states()[&0], "ready");
    assert_eq!(world.sessions.renewed.load(Ordering::SeqCst), 1);
    let people = r#"{"people":{"ana":{"token":"none"}}}"#;
    world.laboratory.case(people).await;
    let answer = answered(&world, &opening.open, &["p_1"]).await.answer(0);
    let error = member(&answer, "error").unwrap();
    assert_eq!(text(error, "class"), Some("not_signed_in"));
    assert_eq!(world.sessions.renewed.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn err_3_4_the_token_refused_while_a_session_opens_or_a_receipt_is_read_is_renewed_once() {
    let refused = r#"{"refusal":{"code":"ACC_IDN_TOKEN_INVALID"}}"#;
    let expired = refusal("ACC_SES_EXPIRED");
    let cases = [
        vec![("query", 1, &*expired), ("openSession", 1, refused)],
        vec![("getReceipt", 1, refused)],
    ];
    for failures in cases {
        let world = World::new();
        world
            .planner
            .tell("l_1", one(months(5, ResultFormat::Arrow)));
        let opening = world.opened(&ana()).await;
        world.laboratory.fails(&failures).await;
        let browser = answered(&world, &opening.open, &["l_1"]).await;
        assert_eq!(browser.states()[&0], "ready", "{failures:?}");
        assert_eq!(world.sessions.renewed.load(Ordering::SeqCst), 1);
        // Refused again after the renewal, it is told, and no other renewal is asked.
        let always = failures
            .iter()
            .map(|(operation, _, fault)| (*operation, 0, *fault));
        world.laboratory.fails(&always.collect::<Vec<_>>()).await;
        let browser = answered(&world, &opening.open, &["l_1"]).await;
        assert_ne!(browser.states()[&0], "ready");
        assert_eq!(world.sessions.renewed.load(Ordering::SeqCst), 2);
    }
}

#[tokio::test]
async fn con_9_15_a_stream_whose_session_ended_starts_once_in_the_new_one() {
    let world = World::new();
    world
        .planner
        .tell("l_1", one(months(5, ResultFormat::Arrow)));
    let opening = world.opened(&ana()).await;
    let expired = refusal("ACC_SES_EXPIRED");
    world.laboratory.fails(&[("query", 1, &expired)]).await;
    let browser = answered(&world, &opening.open, &["l_1"]).await;
    let heads = browser.kinds(0).into_iter();
    assert_eq!(heads.filter(|kind| *kind == FrameKind::Head).count(), 1);
    assert_eq!(browser.states()[&0], "ready");
}

#[tokio::test]
async fn con_9_15_a_stream_whose_head_was_sent_ends_failed_with_the_code_of_accipiter() {
    let world = World::new();
    let queries = vec![
        (
            PanelResultReceiptRole::Values,
            months(5, ResultFormat::Arrow),
        ),
        (PanelResultReceiptRole::Comparison, comparison(1)),
    ];
    world.planner.tell("l_1", Asks::Queries(queries));
    let opening = world.opened(&ana()).await;
    let expired = refusal("ACC_SES_EXPIRED");
    // What is opened again is kept only once the rows passed too.
    world.sessions.ends_awaited.store(2, Ordering::SeqCst);
    let failure = ("query:p_kpi_01/comparison", 0, &*expired);
    world.laboratory.fails(&[failure]).await;
    let browser = answered(&world, &opening.open, &["l_1"]).await;
    assert_eq!(browser.kinds(0).first(), Some(&FrameKind::Head));
    assert_eq!(browser.states()[&0], "failed");
    let tail = browser.document(FrameKind::Tail, 0).unwrap();
    assert_eq!(code(&tail), "ACC_SES_EXPIRED");
}
