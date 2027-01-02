//! Opening and closing a dashboard (CON-9.10 to CON-9.12, CON-19.7, RCT-4.4).

use std::sync::atomic::Ordering;
use std::time::Duration;

use ceyx_contracts::document::Identifier;
use ceyx_contracts::generated::{Instant, OpeningSessionKind, ViewStateAsOf, write_opening};

use super::sink::Browser;
use super::world::{VERSION, World, ana, asks, sales};
use crate::view::node::{member, text};
use crate::{Viewing, ViewingFailure};

/// The code of a refusal.
fn code_of(failure: &ViewingFailure) -> &str {
    match failure {
        ViewingFailure::Ceyx(failure) => failure.code_text(),
        ViewingFailure::Neighbor { error, .. } => &error.upstream.code,
        ViewingFailure::NotYet(_) => "not yet",
    }
}

#[tokio::test]
async fn con_9_12_prf_6_18_an_opening_says_what_was_opened_on_a_whole_minute() {
    let world = World::new();
    let opening = world.opened(&ana()).await;
    assert_eq!(opening.open.len(), 22);
    assert_eq!(opening.version.as_str(), VERSION);
    let session = &opening.session;
    assert_eq!(session.reference_time.as_str(), "2026-06-30T12:00:00.000Z");
    assert_eq!(session.time_zone, "America/La_Paz");
    assert_eq!(session.kind, OpeningSessionKind::Current);
    let written = write_opening(&opening);
    assert!(member(&written, "dropped").is_none());
    let view = member(&written, "view").unwrap();
    assert_eq!(text(view, "form"), Some("complete"));
    // The longest life the capabilities allow.
    assert!(!session.expiry_shortened);
    let another = world.opened(&ana()).await;
    assert_ne!(another.open, opening.open);
    assert_eq!(another.session.reference_time, session.reference_time);
}

#[tokio::test]
async fn con_19_7_an_opening_records_the_visit_and_says_the_one_before() {
    let world = World::new();
    assert_eq!(world.opened(&ana()).await.previous_visit, None);
    let opening = world.opened(&ana()).await;
    assert!(opening.previous_visit.is_some());
    let visits = world.visits.0.lock().unwrap();
    let (dashboard, publication) = &visits[1];
    assert_eq!(dashboard, "d_sales");
    assert_eq!(*publication, opening.session.publication);
}

#[tokio::test]
async fn con_9_10_a_past_moment_is_opened_at_its_instant() {
    let world = World::new();
    let mut request = sales();
    request.as_of = Some(ViewStateAsOf {
        instant: Instant::parse("2026-05-01T09:30:15Z").unwrap(),
        reference_time: None,
    });
    let opening = world.viewing.open(&ana(), request).await.unwrap();
    assert_eq!(opening.session.kind, OpeningSessionKind::Past);
    assert_eq!(
        opening.session.reference_time.as_str(),
        "2026-05-01T09:30:15Z"
    );
    assert!(opening.view.as_of.is_some());
}

#[tokio::test]
async fn con_9_10_an_opening_lives_30_minutes_after_its_last_use() {
    let world = World::new();
    let opening = world.opened(&ana()).await;
    let open = opening.open.as_str();
    let kept = || world.sessions.kept.load(Ordering::SeqCst);
    assert_eq!(kept(), 1);
    let asked = asks(&["p_1"]);
    // CON-9.11: a use is written once in 5 minutes.
    for (minutes, writes) in [(4, 1), (1, 2), (4, 2), (25, 3), (29, 4)] {
        world.clock.advance(Duration::from_mins(minutes));
        assert!(world.call("c", open, &asked).await.is_ok(), "{minutes}");
        assert_eq!(kept(), writes, "{minutes}");
    }
    world.clock.advance(Duration::from_mins(30));
    let refused = world.call("c", open, &asked).await.err().unwrap();
    assert_eq!(code_of(&refused), "CYX_VIEW_OPEN_NOT_FOUND");
}

#[tokio::test]
async fn con_9_10_a_closed_opening_is_not_found() {
    let world = World::new();
    let opening = world.opened(&ana()).await;
    world.viewing.close(&ana(), &opening.open).await.unwrap();
    let again = world.viewing.close(&ana(), &opening.open).await;
    assert_eq!(code_of(&again.unwrap_err()), "CYX_VIEW_OPEN_NOT_FOUND");
}

#[tokio::test]
async fn con_9_11_case_16_criterion_5_another_server_goes_on_with_an_opening() {
    let world = World::new();
    let opening = world.opened(&ana()).await;
    let asked = super::world::request(&opening.open, "computer", &asks(&["p_1"]), "");
    let name = crate::CallName::new("c").unwrap();
    let elsewhere = world.another_server();
    let call = elsewhere.call(&ana(), name, asked).await.unwrap();
    let browser = Browser::default();
    call.run(&browser).await;
    assert_eq!(browser.states()[&0], "ready");
}

#[tokio::test]
async fn con_9_6_rol_9_2_who_may_no_longer_view_the_dashboard_is_refused_at_the_next_call() {
    let world = World::new();
    let opening = world.opened(&ana()).await;
    *world.is_withdrawn.lock().unwrap() = true;
    let refused = world.call("c", &opening.open, &asks(&["p_1"])).await;
    assert_eq!(code_of(&refused.err().unwrap()), "CYX_LIB_NOT_FOUND");
    assert_eq!(world.viewing.sessions_in_course(), []);
}

#[tokio::test]
async fn con_9_10_a_call_of_another_version_or_dashboard_does_not_find_the_opening() {
    let world = World::new();
    let opening = world.opened(&ana()).await;
    let asked = || super::world::request(&opening.open, "computer", &asks(&["p_1"]), "");
    let mut of_draft = asked();
    (of_draft.version, of_draft.draft) = (None, Some(true));
    let mut of_another = asked();
    of_another.dashboard = Identifier::parse("d_other").unwrap();
    for asked in [of_draft, of_another] {
        let name = crate::CallName::new("c").unwrap();
        let refused = world.viewing.call(&ana(), name, asked).await;
        let refused = refused.err().unwrap();
        assert_eq!(code_of(&refused), "CYX_VIEW_OPEN_NOT_FOUND");
    }
}

#[tokio::test]
async fn con_13_5_accipiter_down_refuses_the_opening_and_its_own_error_keeps_its_code() {
    let world = World::new();
    let refusal = r#"{"refusal":{"code":"ACC_SES_PUBLICATION_WITHDRAWN"}}"#;
    world.laboratory.fails(&[("openSession", 0, refusal)]).await;
    let refused = world.viewing.open(&ana(), sales()).await.unwrap_err();
    assert_eq!(code_of(&refused), "ACC_SES_PUBLICATION_WITHDRAWN");
    world.laboratory.case(r#"{"stopped":true}"#).await;
    let refused = world.viewing.open(&ana(), sales()).await.unwrap_err();
    assert_eq!(code_of(&refused), "CYX_ADM_NEIGHBOR_UNAVAILABLE");
}
