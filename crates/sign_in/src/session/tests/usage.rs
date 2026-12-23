//! "Use", for the idle time: only an act of the person moves "last used" (SGN-4.8, STO-7.1).

use std::time::Duration;

use ceyx_index::session::whole_milliseconds;
use ceyx_storage::session::{HeldSessions, SessionUse};

use super::super::session_use;
use super::{Setup, after_now, cookie_of, request, with_cookie};

#[test]
fn sgn_4_8_only_the_mark_act_is_an_act_of_the_person() {
    let act = with_cookie(&"ab".repeat(32), "act");
    let auto = with_cookie(&"ab".repeat(32), "auto");
    assert_eq!(session_use(&act), SessionUse::ActOfPerson);
    assert_eq!(session_use(&auto), SessionUse::NotAUse);
    let mut none = request("/api/v1/sessions", &[]);
    none.headers
        .retain(|(name, _)| !name.eq_ignore_ascii_case("Ceyx-Request"));
    assert_eq!(session_use(&none), SessionUse::NotAUse);
    let mut twice = act.clone();
    twice
        .headers
        .push(("Ceyx-Request".to_owned(), b"act".to_vec()));
    assert_eq!(session_use(&twice), SessionUse::NotAUse);
    assert_eq!(session_use(&with_cookie("x", "Act")), SessionUse::NotAUse);
}

#[tokio::test]
async fn sgn_4_8_an_act_moves_last_used_and_automatic_requests_never_do() {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let mut memory = HeldSessions::new();
    let created = setup.create(&mut feed, &mut memory).await;
    let cookie = cookie_of(&created);
    let sessions = setup.sessions();
    setup.clock.advance(Duration::from_mins(10));
    let automatic = sessions
        .of_request(&mut feed, &mut memory, &with_cookie(&cookie, "auto"))
        .await
        .unwrap();
    assert_eq!(
        automatic.record().last_used,
        whole_milliseconds(after_now(0))
    );
    let act = sessions
        .of_request(&mut feed, &mut memory, &with_cookie(&cookie, "act"))
        .await
        .unwrap();
    assert_eq!(act.record().last_used, whole_milliseconds(after_now(600)));
    let mut fresh = HeldSessions::new();
    let read = sessions
        .of_request(&mut feed, &mut fresh, &with_cookie(&cookie, "auto"))
        .await
        .unwrap();
    assert_eq!(read.record().last_used, whole_milliseconds(after_now(600)));
}

#[tokio::test]
async fn sgn_4_8_last_used_is_written_at_most_every_5_minutes() {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let mut memory = HeldSessions::new();
    let created = setup.create(&mut feed, &mut memory).await;
    let head = with_cookie(&cookie_of(&created), "act");
    let sessions = setup.sessions();
    setup.clock.advance(Duration::from_secs(299));
    setup.store.take_requests();
    let early = sessions
        .of_request(&mut feed, &mut memory, &head)
        .await
        .unwrap();
    assert_eq!(early.record().last_used, whole_milliseconds(after_now(0)));
    assert_eq!(setup.store.take_requests(), 0);
    setup.clock.advance(Duration::from_secs(1));
    let due = sessions
        .of_request(&mut feed, &mut memory, &head)
        .await
        .unwrap();
    assert_eq!(due.record().last_used, whole_milliseconds(after_now(300)));
}

#[tokio::test]
async fn adm_6_6_sgn_4_8_sto_7_7_a_use_in_read_only_mode_is_kept_then_written_by_the_first_act() {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let mut memory = HeldSessions::new();
    let created = setup.create(&mut feed, &mut memory).await;
    let cookie = cookie_of(&created);
    let (act, auto) = (with_cookie(&cookie, "act"), with_cookie(&cookie, "auto"));
    let sessions = setup.sessions();
    let minute = Duration::from_mins(1);
    let step = sessions.limits.idle.checked_sub(minute).unwrap();
    let seconds = i64::try_from(step.as_secs()).unwrap();
    setup.store.read_only(true);
    let objects = setup.store.objects();
    setup.clock.advance(step);
    let used = sessions.of_request(&mut feed, &mut memory, &act).await;
    let at_act = whole_milliseconds(after_now(seconds));
    assert_eq!(used.unwrap().record().last_used, at_act);
    setup.clock.advance(step);
    let later = sessions.of_request(&mut feed, &mut memory, &auto).await;
    assert_eq!(later.unwrap().record().last_used, at_act, "past the end");
    assert_eq!(setup.store.objects(), objects, "nothing is written");
    setup.store.read_only(false);
    let first = sessions.of_request(&mut feed, &mut memory, &act).await;
    let written = whole_milliseconds(after_now(2 * seconds));
    assert_eq!(first.unwrap().record().last_used, written);
    let mut fresh = HeldSessions::new();
    let read = sessions.of_request(&mut feed, &mut fresh, &auto).await;
    assert_eq!(read.unwrap().record().last_used, written);
}

#[tokio::test]
async fn sgn_4_3_adm_6_6_a_session_not_used_in_read_only_mode_ends_at_its_idle_end() {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let mut memory = HeldSessions::new();
    let created = setup.create(&mut feed, &mut memory).await;
    let act = with_cookie(&cookie_of(&created), "act");
    let sessions = setup.sessions();
    setup.store.read_only(true);
    setup.clock.advance(sessions.limits.idle);
    let ended = sessions.of_request(&mut feed, &mut memory, &act).await;
    assert_eq!(ended.unwrap_err().code_text(), "CYX_SIGN_SESSION_ENDED");
}
